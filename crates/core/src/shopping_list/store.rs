//! The shopping list someone is keeping: `.shopping-list` and
//! `.shopping-checked`.
//!
//! [`ShoppingListStore`] owns the pair of dotfiles that live beside a recipe
//! collection. `.shopping-list` holds recipe references — which recipe, at what
//! multiplier, and which of its sub-recipe references to expand — and
//! `.shopping-checked` is an append-only log of what has been ticked off while
//! shopping.
//!
//! Neither file holds ingredients. Turning the stored references into a list of
//! things to buy is [`generate`](super::generate) and
//! [`extract_ingredients`](super::extract_ingredients); this module only
//! persists what was asked for. That split is why [`ShoppingListStore::compact`]
//! takes the ingredient names from its caller rather than working them out
//! itself.
//!
//! The two files are the same ones the Cooklang apps read and write, so
//! anything here has to keep their format exactly.

use crate::fs_atomic::write_atomically;
use crate::CoreError;
use camino::{Utf8Path, Utf8PathBuf};
use cooklang::quantity::{Quantity, Value};
use cooklang::shopping_list::{
    self, CheckEntry, IngredientItem, RecipeItem, ShoppingList, ShoppingListItem,
};
use cooklang_ingredient_parser::add_quantities;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use unicode_normalization::UnicodeNormalization;

/// One entry of a saved shopping list: a recipe, or a menu with recipes
/// nested inside it.
///
/// A flattened view of what `.shopping-list` stores, so that a caller does not
/// have to walk [`cooklang::shopping_list::ShoppingListItem`] trees itself.
///
/// `included_references`:
///   - `None` → include ALL of the recipe's sub-recipe references (the default,
///     and what a menu entry carries)
///   - `Some([..])` → include only the listed reference paths
///
/// `recipes`:
///   - `None` → this is a regular recipe entry
///   - `Some([..])` → this is a menu entry, and these are the recipes in it
///
/// Not `#[non_exhaustive]`: callers construct one to hand to
/// [`ShoppingListStore::add`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredEntry {
    /// Path to the recipe or menu, relative to the collection root — e.g.
    /// `Breakfast/Easy Pancakes.cook`.
    pub path: String,
    /// The display name. On load it is what [`recipe_display_name`] derives
    /// from `path`; the server swaps in the title the recipe declares before
    /// showing it. Ignored when adding: it is never stored.
    pub name: String,
    /// How much of it to make. `1.0` is stored as no multiplier at all.
    pub scale: f64,
    /// Which of the entry's sub-recipe references to expand, or `None` for all
    /// of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub included_references: Option<Vec<String>>,
    /// A display name for each of `included_references`, in the same order.
    /// Never stored: `None` on load, filled in by the server before showing
    /// the list, and ignored when adding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub included_reference_names: Option<Vec<String>>,
    /// How many times its own size each of `included_references` is made, in
    /// the same order — `null` where that cannot be worked out — so a link can
    /// open it at that size. Never stored, like `included_reference_names`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub included_reference_scales: Option<Vec<Option<f64>>>,
    /// The recipes in a menu entry, or `None` for a plain recipe entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipes: Option<Vec<StoredEntry>>,
    /// The recipe's optional ingredients someone chose to buy, each with the
    /// amount to buy. Stored as `? name{quantity}` selection lines under the
    /// recipe. See [`OptionalSelection`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional_ingredients: Vec<OptionalSelection>,
    /// Optional sub-recipe references someone chose to buy, stored as
    /// `? ./path{n}` selection lines under the recipe. See [`OptionalReference`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional_references: Vec<OptionalReference>,
}

/// An optional sub-recipe reference someone chose to buy: a `? ./path{scale}`
/// line under a recipe in `.shopping-list`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionalReference {
    /// Path to the referenced recipe, relative to the collection root — e.g.
    /// `Sauces/Aioli`.
    pub path: String,
    /// Multiplier from `{n}` on the selection line (defaults to `1.0`).
    #[serde(default = "default_optional_reference_scale")]
    pub scale: f64,
}

fn default_optional_reference_scale() -> f64 {
    1.0
}

/// An optional ingredient someone chose to buy: a `? name{quantity}` selection
/// line under a recipe in `.shopping-list`.
///
/// The quantity is the **final amount to buy**, with the recipe's scaling
/// already applied, so it is used as written rather than multiplied by the
/// entry's scale. [`optional_selections`](super::optional_selections) works it
/// out from the recipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionalSelection {
    /// The ingredient's name, as the recipe spells it.
    pub name: String,
    /// The amount in Cooklang quantity syntax — `2%pinch`, `50%g`, `3` — or
    /// `None` when the recipe gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
}

/// Something on the shopping list that no recipe on it calls for: a
/// free-hand line of `.shopping-list`, such as `almonds{50%g}` or
/// `paper towels`.
///
/// The format has always allowed them at the top level of the list; the
/// Cooklang apps write them for items typed in by hand, and a menu's days
/// added one by one leave the ingredients written straight into the menu here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeHandItem {
    /// The ingredient's name, e.g. `almonds`.
    pub name: String,
    /// The amount as the format writes it, `50%g` or `2`, or `None` for no
    /// amount at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
}

impl FreeHandItem {
    /// The item as a shopping list line: `almonds{50%g}`, or `paper towels{}`
    /// when it has no amount. For messages and logs; the list itself is
    /// built from the item with [`add_free_hand_item`](super::add_free_hand_item).
    pub fn spec(&self) -> String {
        format!(
            "{}{{{}}}",
            self.name,
            self.quantity.as_deref().unwrap_or("")
        )
    }

    /// The line the store writes for this item, at the top level of the list.
    pub(crate) fn to_ingredient_item(&self) -> IngredientItem {
        IngredientItem {
            name: self.name.clone(),
            quantity: self.quantity.as_deref().and_then(quantity_from_text),
            optional: false,
        }
    }

    /// The item a line of the list holds, its quantity in the stored form.
    pub(crate) fn from_ingredient_item(item: &IngredientItem) -> Self {
        Self {
            name: item.name.clone(),
            quantity: item.quantity.as_ref().map(Quantity::to_cooklang),
        }
    }
}

/// A quantity in the stored form (`2%l`, `1/2%cup`, `a pinch`), read as the
/// shopping list format reads the text between an item's braces. `None` for
/// blank text.
///
/// Text the format cannot hold between braces — an unclosed `[-`, a `--`
/// that would start a comment — is kept as a text quantity rather than
/// dropped, so it never compares equal to "no quantity".
pub(crate) fn quantity_from_text(text: &str) -> Option<Quantity> {
    if text.trim().is_empty() {
        return None;
    }
    // A one-item list with a placeholder name: only the quantity is read,
    // so no real name ever goes through this.
    let parsed = shopping_list::parse(&format!("x{{{text}}}\n"))
        .ok()
        .and_then(|list| match list.items.as_slice() {
            [ShoppingListItem::Ingredient(item)] if item.name == "x" => item.quantity.clone(),
            _ => None,
        });
    parsed.or_else(|| Some(Quantity::new(Value::Text(text.trim().to_string()), None)))
}

/// Whether a line's quantity is the one a client holds in the stored form.
fn same_quantity(line: Option<&Quantity>, stored: Option<&str>) -> bool {
    line == stored.and_then(quantity_from_text).as_ref()
}

/// Reads and writes the `.shopping-list` / `.shopping-checked` pair beside a
/// recipe collection.
///
/// Cheap to construct and holds no state of its own — every method reads the
/// files afresh — so it is fine to build one per request rather than keep one
/// around.
///
/// Nothing here locks. Two callers changing the same list at once can lose one
/// of the two changes (last write wins), and the checked log in particular
/// needs mutual exclusion its callers provide: see
/// [`check`](ShoppingListStore::check) and
/// [`compact`](ShoppingListStore::compact).
pub struct ShoppingListStore {
    /// Path to `.shopping-list`
    list_path: Utf8PathBuf,
    /// Path to `.shopping-checked`
    checked_path: Utf8PathBuf,
    /// Path to the legacy `.shopping_list.txt` (for migration detection)
    legacy_path: Utf8PathBuf,
}

/// Convert a caller-supplied scale factor to the format's `multiplier` field.
/// 1.0 (or anything indistinguishable from 1.0 in f64) serializes as no
/// multiplier at all — the `.shopping-list` format treats a bare path as
/// `×1` implicitly.
fn to_multiplier(scale: f64) -> Option<f64> {
    if (scale - 1.0).abs() < f64::EPSILON {
        None
    } else {
        Some(scale)
    }
}

impl ShoppingListStore {
    /// Open the store for the collection rooted at `base_path`.
    ///
    /// Touches nothing: the files are read and created as they are needed.
    pub fn new(base_path: &Utf8Path) -> Self {
        Self {
            list_path: base_path.join(".shopping-list"),
            checked_path: base_path.join(".shopping-checked"),
            legacy_path: base_path.join(".shopping_list.txt"),
        }
    }

    /// Migrate from the old tab-delimited `.shopping_list.txt` if it exists
    /// and the new `.shopping-list` does not.
    ///
    /// Runs before anything that reads or changes the list, so a collection
    /// written by an older CookCLI is picked up rather than silently starting
    /// empty. The legacy file is renamed to `.shopping_list.txt.bak` once its
    /// contents are safely in the new file.
    fn migrate_if_needed(&self) -> Result<bool, CoreError> {
        if !self.legacy_path.exists() || self.list_path.exists() {
            return Ok(false);
        }

        tracing::info!(
            "Migrating shopping list from legacy format: {}",
            self.legacy_path
        );

        let content = fs::read_to_string(&self.legacy_path).map_err(|source| CoreError::Io {
            path: self.legacy_path.clone(),
            source,
        })?;

        let mut items = Vec::new();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 3 {
                let path = parts[0];
                let scale: f64 = parts[2].parse().unwrap_or(1.0);
                items.push(ShoppingListItem::Recipe(RecipeItem {
                    path: path.to_string(),
                    multiplier: to_multiplier(scale),
                    children: Vec::new(),
                    optional: false,
                }));
            }
        }

        let list = ShoppingList { items };
        self.save_list(&list)?;

        // Rename the old file so it's not picked up again
        let backup = self.legacy_path.with_extension("txt.bak");
        crate::fs_atomic::rename_replace(&self.legacy_path, &backup).map_err(|source| {
            CoreError::Io {
                path: self.legacy_path.clone(),
                source,
            }
        })?;

        tracing::info!("Migration complete. Legacy file renamed to {}", backup);
        Ok(true)
    }

    // -- Low-level I/O --

    fn read_list_raw(&self) -> Result<String, CoreError> {
        if !self.list_path.exists() {
            return Ok(String::new());
        }
        fs::read_to_string(&self.list_path).map_err(|source| CoreError::Io {
            path: self.list_path.clone(),
            source,
        })
    }

    fn read_checked_raw(&self) -> Result<String, CoreError> {
        if !self.checked_path.exists() {
            return Ok(String::new());
        }
        fs::read_to_string(&self.checked_path).map_err(|source| CoreError::Io {
            path: self.checked_path.clone(),
            source,
        })
    }

    // -- Shopping list operations --

    fn load_list(&self) -> Result<ShoppingList, CoreError> {
        let content = self.read_list_raw()?;
        if content.is_empty() {
            return Ok(ShoppingList::default());
        }
        shopping_list::parse(&content).map_err(|e| CoreError::InvalidShoppingList {
            path: self.list_path.clone(),
            message: e.to_string(),
        })
    }

    /// Serialise `list` over `.shopping-list`, atomically.
    ///
    /// Every change rewrites the whole file, so a write that failed half way
    /// would leave the user with a truncated shopping list — hence
    /// [`write_atomically`] rather than [`std::fs::write`].
    fn save_list(&self, list: &ShoppingList) -> Result<(), CoreError> {
        let mut buf = Vec::new();
        shopping_list::write(list, &mut buf).map_err(|source| CoreError::Io {
            path: self.list_path.clone(),
            source,
        })?;
        write_atomically(&self.list_path, &buf)
    }

    /// Everything currently on the shopping list, in the order it was added.
    ///
    /// Migrates a legacy list first, and answers with an empty `Vec` when there
    /// is no list rather than failing.
    pub fn load(&self) -> Result<Vec<StoredEntry>, CoreError> {
        self.migrate_if_needed()?;
        let list = self.load_list()?;
        Ok(entries_from_list(&list))
    }

    /// Add a recipe to the shopping list.
    ///
    /// Appends: adding the same recipe twice stores it twice, which is how
    /// someone asks for two batches of it.
    ///
    /// If `included_references` is `Some`, the listed reference paths are stored
    /// as child recipe entries so the shopping list generator knows which
    /// sub-recipes to expand. `StoredEntry::name` is ignored — it is derived
    /// from the path on load.
    pub fn add(&self, item: StoredEntry) -> Result<(), CoreError> {
        // Ensure we migrate before the first mutation — otherwise a write
        // here would create an empty `.shopping-list` and make the legacy
        // file invisible to future migration.
        self.migrate_if_needed()?;
        let mut list = self.load_list()?;

        list.items.push(recipe_item(item));
        self.save_list(&list)
    }

    /// The free-hand items on the list, in the order they were added.
    ///
    /// Only the top level: an ingredient nested under a recipe belongs to that
    /// recipe's entry, not to the list.
    pub fn load_free_hand(&self) -> Result<Vec<FreeHandItem>, CoreError> {
        self.migrate_if_needed()?;
        let list = self.load_list()?;
        Ok(list
            .items
            .iter()
            .filter_map(|item| match item {
                ShoppingListItem::Ingredient(ingredient) => {
                    Some(FreeHandItem::from_ingredient_item(ingredient))
                }
                ShoppingListItem::Recipe(_) => None,
            })
            .collect())
    }

    /// Add recipes and free-hand items in one go: each recipe as
    /// [`add`](Self::add) would, then each item as a free-hand line, all in a
    /// single write so the list is never seen with half of them.
    pub fn add_all(
        &self,
        recipes: Vec<StoredEntry>,
        items: Vec<FreeHandItem>,
    ) -> Result<(), CoreError> {
        self.migrate_if_needed()?;
        let mut list = self.load_list()?;
        list.items.extend(recipes.into_iter().map(recipe_item));
        list.items.extend(
            items
                .iter()
                .map(|item| ShoppingListItem::Ingredient(item.to_ingredient_item())),
        );
        self.save_list(&list)
    }

    /// Add typed items: each joins a top-level free-hand line with the same
    /// name (ignoring case) whose quantity it can be added to — the same
    /// unit, or both without one — and otherwise becomes a new line at the
    /// end. One read and one write for the batch. Returns each item as the
    /// line it ended up in, in the order given.
    ///
    /// The merging is what the iOS app does, so the two agree on the file.
    ///
    /// Items whose name is empty are skipped (and so are missing from the
    /// result); the callers read typed lines, which never have one. Nothing
    /// is written when no item is left.
    pub fn add_typed(&self, items: Vec<FreeHandItem>) -> Result<Vec<FreeHandItem>, CoreError> {
        let items: Vec<FreeHandItem> = items
            .into_iter()
            .filter(|item| !item.name.trim().is_empty())
            .collect();
        if items.is_empty() {
            return Ok(Vec::new());
        }
        self.migrate_if_needed()?;
        let mut list = self.load_list()?;
        let mut written = Vec::with_capacity(items.len());
        for item in items {
            let item = item.to_ingredient_item();
            let merged = list.items.iter_mut().find_map(|line| match line {
                ShoppingListItem::Ingredient(line) if same_name(&line.name, &item.name) => {
                    add_quantities(line.quantity.as_ref(), item.quantity.as_ref())
                        .ok()
                        .map(|sum| {
                            line.quantity = sum;
                            FreeHandItem::from_ingredient_item(line)
                        })
                }
                _ => None,
            });
            match merged {
                Some(line) => written.push(line),
                None => {
                    written.push(FreeHandItem::from_ingredient_item(&item));
                    list.items.push(ShoppingListItem::Ingredient(item));
                }
            }
        }
        self.save_list(&list)?;
        Ok(written)
    }

    /// Remove the first free-hand item with this name and amount, and do
    /// nothing if there is none. Compaction is the caller's, as for
    /// [`remove`](Self::remove).
    pub fn remove_free_hand(&self, item: &FreeHandItem) -> Result<(), CoreError> {
        self.migrate_if_needed()?;
        let mut list = self.load_list()?;
        if let Some(pos) = list.items.iter().position(|i| match i {
            ShoppingListItem::Ingredient(ingredient) => {
                ingredient.name == item.name
                    && same_quantity(ingredient.quantity.as_ref(), item.quantity.as_deref())
            }
            ShoppingListItem::Recipe(_) => false,
        }) {
            list.items.remove(pos);
        }
        self.save_list(&list)
    }

    /// Replace the first free-hand line equal to `old` with `new`, in place.
    /// With `fold`, `new` instead joins another top-level free-hand line with
    /// the same name whose quantity it can be added to (the first such line),
    /// and the old line goes; an edit that kept a quantity the field could
    /// not show passes `fold = false`, as the iOS app never folds it.
    ///
    /// Returns the line as it now stands: `None` when `old` is no longer on
    /// the list (changed elsewhere); `old` itself, with nothing written, when
    /// `new` equals it; after a fold, the target line with the sum.
    ///
    /// `new.name` must not be empty: that is [`CoreError::EmptyItemName`].
    pub fn replace_free_hand(
        &self,
        old: &FreeHandItem,
        new: FreeHandItem,
        fold: bool,
    ) -> Result<Option<FreeHandItem>, CoreError> {
        if new.name.trim().is_empty() {
            return Err(CoreError::EmptyItemName);
        }
        self.migrate_if_needed()?;
        let mut list = self.load_list()?;
        let Some(pos) = list.items.iter().position(|line| {
            matches!(line, ShoppingListItem::Ingredient(line)
                if line.name == old.name
                    && same_quantity(line.quantity.as_ref(), old.quantity.as_deref()))
        }) else {
            return Ok(None);
        };
        if &new == old {
            return Ok(Some(old.clone()));
        }
        let new = new.to_ingredient_item();
        let target = if fold {
            list.items
                .iter()
                .enumerate()
                .find_map(|(i, line)| match line {
                    ShoppingListItem::Ingredient(line)
                        if i != pos && same_name(&line.name, &new.name) =>
                    {
                        add_quantities(line.quantity.as_ref(), new.quantity.as_ref())
                            .ok()
                            .map(|sum| (i, sum))
                    }
                    _ => None,
                })
        } else {
            None
        };
        let written = match target {
            Some((target, sum)) => {
                let ShoppingListItem::Ingredient(line) = &mut list.items[target] else {
                    unreachable!("the target was found as an ingredient");
                };
                line.quantity = sum;
                let written = FreeHandItem::from_ingredient_item(line);
                list.items.remove(pos);
                written
            }
            None => {
                let written = FreeHandItem::from_ingredient_item(&new);
                list.items[pos] = ShoppingListItem::Ingredient(new);
                written
            }
        };
        self.save_list(&list)?;
        Ok(Some(written))
    }

    /// Add a menu to the shopping list as a single entry with nested recipes.
    ///
    /// Each recipe in `recipes` becomes a child of the menu entry. Each recipe's
    /// `included_references` become grandchildren (sub-recipe references).
    /// Removing the menu later removes everything under it in one go, which is
    /// the point of storing it this way rather than as loose recipes.
    pub fn add_menu(
        &self,
        menu_path: String,
        menu_scale: f64,
        recipes: Vec<StoredEntry>,
    ) -> Result<(), CoreError> {
        self.migrate_if_needed()?;
        let mut list = self.load_list()?;

        let children: Vec<ShoppingListItem> = recipes.into_iter().map(recipe_item).collect();

        list.items.push(ShoppingListItem::Recipe(RecipeItem {
            path: menu_path,
            multiplier: to_multiplier(menu_scale),
            children,
            optional: false,
        }));
        self.save_list(&list)
    }

    /// Remove the first entry whose path is `path`, and do nothing if there is
    /// none.
    ///
    /// With the same recipe on the list twice — at another scale, or with other
    /// sub-recipes — this cannot tell the two apart; use
    /// [`remove_at`](Self::remove_at) to take a particular one.
    ///
    /// Compaction of the checked log (which drops entries for ingredients
    /// no longer in any remaining recipe) is the caller's responsibility.
    /// The store has no parser context to expand recipe references into
    /// ingredient names, so if we invoked [`compact`](Self::compact) here with
    /// an empty ingredient list it would wipe every check.
    pub fn remove(&self, path: &str) -> Result<(), CoreError> {
        self.migrate_if_needed()?;
        let mut list = self.load_list()?;
        if let Some(pos) = list.items.iter().position(|i| match i {
            ShoppingListItem::Recipe(r) => r.path == path,
            _ => false,
        }) {
            list.items.remove(pos);
        }
        self.save_list(&list)
    }

    /// Remove the entry at `index` in what [`load`](Self::load) returns, as
    /// long as its path is still `path`.
    ///
    /// Answers `false` and changes nothing when it is not — the list changed
    /// since the caller read it, so the entry it meant may be elsewhere or
    /// gone, and taking another one with the same path would remove the wrong
    /// one. The same compaction note as [`remove`](Self::remove) applies.
    pub fn remove_at(&self, index: usize, path: &str) -> Result<bool, CoreError> {
        self.migrate_if_needed()?;
        let mut list = self.load_list()?;
        // `load` lists recipe items only, so count those to find the item.
        let pos = list
            .items
            .iter()
            .enumerate()
            .filter_map(|(pos, item)| match item {
                ShoppingListItem::Recipe(r) => Some((pos, r)),
                _ => None,
            })
            .nth(index)
            .filter(|(_, r)| r.path == path)
            .map(|(pos, _)| pos);
        let Some(pos) = pos else {
            return Ok(false);
        };
        list.items.remove(pos);
        self.save_list(&list)?;
        Ok(true)
    }

    /// Empty the shopping list and forget everything that was ticked off.
    pub fn clear(&self) -> Result<(), CoreError> {
        self.save_list(&ShoppingList::default())?;
        // Emptied rather than removed: a file recreated by the next tick would
        // belong to whoever `cook` runs as, not to the file's owner (#814).
        if self.checked_path.exists() {
            write_atomically(&self.checked_path, b"")?;
        }
        Ok(())
    }

    // -- Checked state operations --

    /// The ingredients currently ticked off, **lowercased** — the checked log
    /// is matched case-insensitively, so compare against `name.to_lowercase()`.
    pub fn checked_set(&self) -> Result<HashSet<String>, CoreError> {
        let content = self.read_checked_raw()?;
        let entries = shopping_list::parse_checked(&content);
        Ok(shopping_list::checked_set(&entries))
    }

    /// Tick an ingredient off (appends `+ name` to the checked log).
    ///
    /// Mutual exclusion against a concurrent [`compact`](Self::compact) is the
    /// caller's responsibility — in CookCLI's web server this is the
    /// process-wide `AppState::checked_log_lock`. File-level `flock` would not
    /// help: it doesn't serialize callers in the same process (the kernel
    /// treats them as one lock owner), which is the case that actually matters
    /// here.
    pub fn check(&self, name: &str) -> Result<(), CoreError> {
        self.append_check_entry(&CheckEntry::Checked(name.to_string()))
    }

    /// Un-tick an ingredient (appends `- name` to the checked log). Same
    /// locking note as [`check`](Self::check).
    pub fn uncheck(&self, name: &str) -> Result<(), CoreError> {
        self.append_check_entry(&CheckEntry::Unchecked(name.to_string()))
    }

    /// Append a `+ name` / `- name` entry to the checked log.
    ///
    /// An append rather than a rewrite, so this one write does not need
    /// staging: it either lands whole or is the last, partial line of a log
    /// whose parser skips lines it cannot read.
    fn append_check_entry(&self, entry: &CheckEntry) -> Result<(), CoreError> {
        let failed = |source: std::io::Error| CoreError::Io {
            path: self.checked_path.clone(),
            source,
        };
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.checked_path)
            .map_err(failed)?;
        shopping_list::write_check_entry(entry, &mut file).map_err(failed)
    }

    /// Compact the checked log against the user-visible ingredient names.
    ///
    /// The on-disk `.shopping-list` persists only recipe references, not
    /// expanded ingredients. Callers must first aggregate the actual
    /// ingredient names (by parsing the referenced recipes) and pass them
    /// here — otherwise every checked entry would be treated as stale and the
    /// user would lose every tick.
    ///
    /// Mutual exclusion against concurrent `check`/`uncheck`/`compact` is the
    /// caller's responsibility (see [`check`](Self::check)).
    ///
    /// The rewrite is atomic, so a crash part way through cannot leave a
    /// zero-length `.shopping-checked`.
    pub fn compact<I, S>(&self, current_ingredients: I) -> Result<(), CoreError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let names: Vec<String> = current_ingredients
            .into_iter()
            .map(|s| s.as_ref().to_string())
            .collect();

        let content = self.read_checked_raw()?;
        let entries = shopping_list::parse_checked(&content);
        let compacted = shopping_list::compact_checked(&entries, names.iter().map(String::as_str));

        let mut buf = Vec::new();
        for entry in &compacted {
            shopping_list::write_check_entry(entry, &mut buf).map_err(|source| CoreError::Io {
                path: self.checked_path.clone(),
                source,
            })?;
        }

        write_atomically(&self.checked_path, &buf)
    }
}

// -- Conversion helpers --

/// A recipe entry as `.shopping-list` stores it: its included references
/// become child entries, followed by its optional ingredients' selection lines.
fn recipe_item(item: StoredEntry) -> ShoppingListItem {
    // Strip leading "./" from reference paths — the format writer adds it back.
    let mut children: Vec<ShoppingListItem> = match item.included_references {
        Some(refs) => refs.into_iter().map(child_reference).collect(),
        None => Vec::new(),
    };
    children.extend(item.optional_ingredients.into_iter().map(selection_line));
    children.extend(
        item.optional_references
            .into_iter()
            .map(optional_reference_line),
    );
    ShoppingListItem::Recipe(RecipeItem {
        path: item.path,
        multiplier: to_multiplier(item.scale),
        children,
        optional: false,
    })
}

/// A sub-recipe reference as it is stored under its parent. The `./` a
/// reference is written with is stripped, because the format writer adds it
/// back.
fn child_reference(path: String) -> ShoppingListItem {
    let path = path.strip_prefix("./").unwrap_or(&path).to_string();
    ShoppingListItem::Recipe(RecipeItem {
        path,
        multiplier: None,
        children: Vec::new(),
        optional: false,
    })
}

/// A `? name{quantity}` selection line.
fn selection_line(selection: OptionalSelection) -> ShoppingListItem {
    ShoppingListItem::Ingredient(IngredientItem {
        quantity: selection.quantity.as_deref().and_then(quantity_from_text),
        name: selection.name,
        optional: true,
    })
}

/// A `? ./path{n}` selection line for an accepted optional recipe reference.
fn optional_reference_line(reference: OptionalReference) -> ShoppingListItem {
    let path = reference
        .path
        .strip_prefix("./")
        .unwrap_or(&reference.path)
        .to_string();
    ShoppingListItem::Recipe(RecipeItem {
        path,
        multiplier: to_multiplier(reference.scale),
        children: Vec::new(),
        optional: true,
    })
}

/// The paths of an item's direct recipe children, ignoring any free-hand
/// ingredients among them and any optional recipe selected with a `? ./path`
/// line, which is stored in `optional_references`.
fn child_paths(item: &RecipeItem) -> Vec<String> {
    item.children
        .iter()
        .filter_map(|child| match child {
            ShoppingListItem::Recipe(recipe) if !recipe.optional => Some(recipe.path.clone()),
            _ => None,
        })
        .collect()
}

/// The `? ./path{n}` optional recipe selections among an item's direct children.
fn child_optional_references(item: &RecipeItem) -> Vec<OptionalReference> {
    item.children
        .iter()
        .filter_map(|child| match child {
            ShoppingListItem::Recipe(recipe) if recipe.optional => Some(OptionalReference {
                path: recipe.path.clone(),
                scale: recipe.multiplier.unwrap_or(1.0),
            }),
            _ => None,
        })
        .collect()
}

/// The `? name{quantity}` selection lines among an item's direct children.
fn child_selections(item: &RecipeItem) -> Vec<OptionalSelection> {
    item.children
        .iter()
        .filter_map(|child| match child {
            ShoppingListItem::Ingredient(i) if i.optional => Some(OptionalSelection {
                name: i.name.clone(),
                quantity: i.quantity.as_ref().map(Quantity::to_cooklang),
            }),
            _ => None,
        })
        .collect()
}

fn entries_from_list(list: &ShoppingList) -> Vec<StoredEntry> {
    let mut items = Vec::new();
    for item in &list.items {
        if let ShoppingListItem::Recipe(r) = item {
            if r.path.ends_with(".menu") {
                // Menu entry — children are recipes, grandchildren are sub-references.
                let recipes: Vec<StoredEntry> = r
                    .children
                    .iter()
                    .filter_map(|c| match c {
                        ShoppingListItem::Recipe(cr) => Some(StoredEntry {
                            path: cr.path.clone(),
                            name: recipe_display_name(&cr.path),
                            scale: cr.multiplier.unwrap_or(1.0),
                            included_references: Some(child_paths(cr)),
                            included_reference_names: None,
                            included_reference_scales: None,
                            recipes: None,
                            optional_ingredients: child_selections(cr),
                            optional_references: child_optional_references(cr),
                        }),
                        _ => None,
                    })
                    .collect();
                items.push(StoredEntry {
                    path: r.path.clone(),
                    name: recipe_display_name(&r.path),
                    scale: r.multiplier.unwrap_or(1.0),
                    included_references: None,
                    included_reference_names: None,
                    included_reference_scales: None,
                    recipes: Some(recipes),
                    optional_ingredients: Vec::new(),
                    optional_references: Vec::new(),
                });
            } else {
                // Regular recipe entry — children are sub-references.
                items.push(StoredEntry {
                    path: r.path.clone(),
                    name: recipe_display_name(&r.path),
                    scale: r.multiplier.unwrap_or(1.0),
                    included_references: Some(child_paths(r)),
                    included_reference_names: None,
                    included_reference_scales: None,
                    recipes: None,
                    optional_ingredients: child_selections(r),
                    optional_references: child_optional_references(r),
                });
            }
        }
    }
    items
}

/// Derive a human-readable display name from a recipe or menu path.
///
/// The fallback for a recipe that declares no `title` of its own, or that
/// cannot be read.
///
/// E.g. `Breakfast/Easy Pancakes.cook` → `Easy Pancakes`, and
/// `Meal Plans/Week 1.menu` → `Week 1`.
pub fn recipe_display_name(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    let name = name.strip_suffix(".cook").unwrap_or(name);
    name.strip_suffix(".menu").unwrap_or(name).to_string()
}

#[cfg(test)]
mod tests;

/// Whether two item names are the same one: ignoring case and Unicode
/// composition, as Swift's `==` does for the iOS app.
fn same_name(a: &str, b: &str) -> bool {
    let key = |s: &str| s.nfc().collect::<String>().to_lowercase();
    key(a) == key(b)
}
