//! Editing a pantry file **in place**, as text rather than as a model.
//!
//! # Why this exists
//!
//! [`add`](super::add), [`remove`](super::remove) and [`update`](super::update)
//! used to parse the whole file into `cooklang`'s [`PantryConf`], change that,
//! and serialise it back over the file. Everything the model does not carry was
//! therefore lost the first time anything was added, removed or updated —
//! silently, on a file people hand-write and hand-comment. Worse, the parse and
//! the serialiser disagreed about one shape: a top-level item written with
//! attributes,
//!
//! ```toml
//! salt = { quantity = "1%kg", expire = "2027-01-01" }
//! ```
//!
//! reads back as a *section* named `salt` holding items called `quantity` and
//! `expire`, and was rewritten as one — destroying the item and inventing two
//! (<https://github.com/cooklang/cookcli/issues/429>).
//!
//! Editing the document instead means the only thing a write touches is the
//! entry asked for. Comments, blank lines, key order, the short `name = "1%kg"`
//! form, attributes `cooklang` does not model, non-string values, and items
//! this crate never looked at all survive, because nothing re-emits them.
//!
//! [`PantryConf`]: cooklang::pantry::PantryConf
//!
//! # Sections
//!
//! A pantry file's sections are TOML tables, with one exception: items written
//! above the first `[header]` belong to a section the parser calls
//! [`GENERAL`]. Here that is the document root, so `general` addresses the
//! top-level entries and every other name addresses `[that_table]`.

use crate::CoreError;
use toml_edit::{DocumentMut, InlineTable, Item, Table, TableLike, Value};

/// The section name that addresses the entries above the first `[header]`.
///
/// `cooklang`'s parser collects them under this name, so it is the name a user
/// sees in `cook pantry list` and the one they would pass back to `add`.
pub(super) const GENERAL: &str = "general";

/// Parse `text` as a TOML document, keeping its formatting.
pub(super) fn parse(text: &str, path: &camino::Utf8Path) -> Result<DocumentMut, CoreError> {
    text.parse::<DocumentMut>()
        .map_err(|source| CoreError::Config {
            path: Some(path.to_owned()),
            message: source.to_string(),
        })
}

/// Whether `section` exists in `doc`.
///
/// The root always exists, so `general` always does — an empty file has a
/// `general` section with nothing in it, which is the same thing the parser
/// reports.
pub(super) fn section_exists(doc: &DocumentMut, section: &str) -> bool {
    section == GENERAL || doc.get(section).is_some_and(Item::is_table_like)
}

/// A top-level item can only be written `name = "quantity"`, so refuse an edit
/// that would need somewhere else to put an attribute.
///
/// The alternative is what the old rewrite did: drop the attribute silently.
/// The one thing that must *not* happen is writing the inline table the
/// attribute would need, because the parser reads a top-level inline table as a
/// section header — turning the item into a section and inventing one item per
/// attribute, which is the corruption this module exists to stop.
pub(super) fn check_general_attributes(
    section: &str,
    name: &str,
    attributes: &Attributes,
) -> Result<(), CoreError> {
    if section != GENERAL {
        return Ok(());
    }
    let unwritable: Vec<&str> = [
        ("bought", &attributes.bought),
        ("expire", &attributes.expire),
        ("low", &attributes.low),
    ]
    .into_iter()
    .filter(|(_, value)| value.is_some())
    .map(|(key, _)| key)
    .collect();

    if unwritable.is_empty() {
        return Ok(());
    }
    Err(CoreError::PantryEdit {
        message: format!(
            "item '{name}' is above the first section header, where only a quantity can be \
             written; move it into a section to give it {}",
            unwritable.join(", ")
        ),
    })
}

/// Rewrite a section written as an array of names — `fridge = ["milk"]` — into
/// the equivalent table, so an edit has somewhere to put a key.
///
/// Returns the names that were converted, empty when there was nothing to do.
///
/// The array is a shape the parser accepts and the writer cannot extend: there
/// is no way to give `milk` a quantity inside it. Converting keeps every item
/// rather than overwriting the array with a fresh table, which is what would
/// otherwise happen the moment anything was added to such a section.
pub(super) fn normalise_array_section(doc: &mut DocumentMut, section: &str) -> Vec<String> {
    if section == GENERAL {
        return Vec::new();
    }
    let Some(array) = doc.get(section).and_then(Item::as_array) else {
        return Vec::new();
    };

    let names: Vec<String> = array
        .iter()
        .filter_map(|value| value.as_str().map(str::to_string))
        .collect();
    // Anything that is not a list of names is left alone rather than guessed
    // at; the edit will fail to find its section, which is the honest answer.
    if names.len() != array.len() {
        return Vec::new();
    }

    let mut table = Table::new();
    table.set_implicit(false);
    for name in &names {
        table.insert(name, toml_edit::value(""));
    }
    doc.insert(section, Item::Table(table));
    names
}

/// Whether `section` holds an item called `name`.
pub(super) fn item_exists(doc: &DocumentMut, section: &str, name: &str) -> bool {
    match section_entries(doc, section) {
        // A root key that is a table is a *section*, not an item, so `[fridge]`
        // does not answer to `pantry remove general fridge`.
        Some(entries) if section == GENERAL => {
            entries.get(name).is_some_and(|item| !item.is_table_like())
        }
        Some(entries) => entries.get(name).is_some(),
        None => false,
    }
}

/// What kind of entry holds the root key `add` wants, when it is not a free
/// item slot.
///
/// [`item_exists`] only sees items, but `general` names share the document
/// root with sections and section names share it with top-level items, so a
/// free *item* slot can still be a taken *name*: inserting `milk` into
/// `general` writes over `[milk]`, and opening `[fridge]` writes over
/// `fridge = "2%l"`. `remove` and `update` refuse the same collisions by not
/// finding what they look for; `add` must refuse too rather than `insert`
/// over it.
pub(super) fn name_taken_differently(
    doc: &DocumentMut,
    section: &str,
    name: &str,
) -> Option<&'static str> {
    if section == GENERAL {
        return doc
            .get(name)
            .is_some_and(|item| item.is_table_like() || item.as_array_of_tables().is_some())
            .then_some("a section");
    }
    match doc.get(section) {
        // A section already holds the slot, and an array of names is turned
        // into one by [`normalise_array_section`] rather than overwritten.
        Some(item)
            if item.is_table_like()
                || item
                    .as_array()
                    .is_some_and(|a| a.iter().all(|v| v.as_str().is_some())) =>
        {
            None
        }
        Some(item) if item.as_array_of_tables().is_some() => Some("a section"),
        Some(_) => Some("a top-level item"),
        None => None,
    }
}

/// The table holding `section`'s items, if it is there, whether it is written
/// as `[fridge]` or inline as `fridge = { … }`.
fn section_entries<'a>(doc: &'a DocumentMut, section: &str) -> Option<&'a dyn TableLike> {
    if section == GENERAL {
        Some(doc.as_table())
    } else {
        doc.get(section).and_then(Item::as_table_like)
    }
}

/// Insert `name` into `section`, creating the section if it is not there.
///
/// The caller has already established that the item does not exist; this does
/// not check again.
pub(super) fn insert(doc: &mut DocumentMut, section: &str, name: &str, attributes: &Attributes) {
    let value = attributes.to_item(section);

    if section == GENERAL {
        doc.insert(name, value);
        return;
    }

    if !doc.get(section).is_some_and(Item::is_table_like) {
        let mut table = Table::new();
        // Implicit tables are not written out at all when empty, and this one
        // is about to be given an item, so it must be explicit to appear.
        table.set_implicit(false);
        doc.insert(section, Item::Table(table));
    }
    if let Some(table) = doc.get_mut(section).and_then(Item::as_table_like_mut) {
        table.insert(name, value);
    }
}

/// Take `name` out of `section`, and the section too if that empties it.
///
/// Removing an emptied section matches what the file would say after a
/// round-trip through the parser anyway — `cooklang` drops empty sections when
/// it reads — so leaving one behind would be a difference that does not
/// survive being read back.
pub(super) fn remove(doc: &mut DocumentMut, section: &str, name: &str) {
    if section == GENERAL {
        doc.remove(name);
        return;
    }

    let emptied = match doc.get_mut(section).and_then(Item::as_table_like_mut) {
        Some(table) => {
            table.remove(name);
            table.is_empty()
        }
        None => false,
    };
    if emptied {
        doc.remove(section);
    }
}

/// The root key other than `except` that `name` would collide with, compared
/// ignoring case: a section, or an item above the first `[header]`.
///
/// Ignoring case because `Dairy` next to `dairy` reads as one section to anyone
/// looking at the page, while the parser would keep them apart.
pub(super) fn root_key_like(doc: &DocumentMut, name: &str, except: &str) -> Option<String> {
    doc.as_table()
        .iter()
        .map(|(key, _)| key)
        .find(|key| *key != except && key.to_lowercase() == name.to_lowercase())
        .map(str::to_string)
}

/// Rename `section` to `new_name`, keeping where it is in the file.
///
/// The root is rebuilt in its own order with only that key changed, so a
/// section written inline (`fridge = { … }`) keeps its place among the
/// top-level entries; a `[header]` table carries its own position, and its
/// decor — the comment above the header — moves with it. The caller has
/// checked that `section` exists and that `new_name` is free.
pub(super) fn rename_section(doc: &mut DocumentMut, section: &str, new_name: &str) {
    let root = doc.as_table_mut();
    let keys: Vec<String> = root.iter().map(|(key, _)| key.to_string()).collect();
    let entries: Vec<(toml_edit::Key, Item)> = keys
        .iter()
        .filter_map(|key| root.remove_entry(key))
        .collect();

    for (key, item) in entries {
        let key = if key.get() == section {
            toml_edit::Key::new(new_name)
                .with_leaf_decor(key.leaf_decor().clone())
                .with_dotted_decor(key.dotted_decor().clone())
        } else {
            key
        };
        root.insert_formatted(&key, item);
    }
}

/// Apply `attributes` to the item already at `section`/`name`.
///
/// Only the attributes that are set are written. Everything else the entry
/// carries — including keys this crate does not model — is kept, which is the
/// whole difference from rebuilding the item from a parsed model.
pub(super) fn apply(
    doc: &mut DocumentMut,
    section: &str,
    name: &str,
    attributes: &Attributes,
) -> Result<(), CoreError> {
    let existing = if section == GENERAL {
        doc.as_table_mut().get_mut(name)
    } else {
        doc.get_mut(section)
            .and_then(Item::as_table_like_mut)
            .and_then(|table| table.get_mut(name))
    };
    let Some(existing) = existing else {
        return Ok(());
    };

    // `quantity` alone against a short-form item stays short form, so
    // `salt = "1%kg"` does not sprout braces just because the amount changed.
    let stays_short = existing.as_str().is_some()
        && attributes.bought.is_none()
        && attributes.expire.is_none()
        && attributes.low.is_none();
    // The spacing and comment around the value — `milk = "1%l" # semi-skimmed`
    // — belong to the line, not to the amount, so they stay.
    let decor = existing.as_value().map(|value| value.decor().clone());

    if stays_short {
        if let Some(quantity) = &attributes.quantity {
            *existing = toml_edit::value(quantity.as_str());
        }
    } else {
        let mut table = as_inline_table(existing, section, name)?;
        attributes.write_into(&mut table);
        *existing = toml_edit::value(table);
    }

    if let (Some(decor), Some(value)) = (decor, existing.as_value_mut()) {
        *value.decor_mut() = decor;
    }
    Ok(())
}

/// The entry as an inline table, converting the short `name = "1%kg"` form and
/// keeping every key an existing table already has.
///
/// # Errors
///
/// [`CoreError::PantryEdit`] if the entry is neither a string nor a table — a
/// hand-written `salt = 3` or `salt = ["a"]`. Refusing is deliberate: guessing
/// which attribute such a value meant, and overwriting it, is how the old
/// rewrite lost data in the first place.
fn as_inline_table(item: &Item, section: &str, name: &str) -> Result<InlineTable, CoreError> {
    if let Some(quantity) = item.as_str() {
        let mut table = InlineTable::new();
        table.insert("quantity", quantity.into());
        return Ok(table);
    }
    if let Some(table) = item.as_inline_table() {
        return Ok(table.clone());
    }
    if let Some(table) = item.as_table() {
        return Ok(table.clone().into_inline_table());
    }
    Err(CoreError::PantryEdit {
        message: format!(
            "item '{name}' in section '{section}' is written as {}, which is not a quantity or a \
             set of attributes — edit it by hand rather than have this overwrite it",
            describe(item)
        ),
    })
}

/// What kind of TOML value an item is, for an error message.
fn describe(item: &Item) -> &'static str {
    match item.as_value() {
        Some(Value::Integer(_)) | Some(Value::Float(_)) => "a bare number",
        Some(Value::Boolean(_)) => "a boolean",
        Some(Value::Array(_)) => "an array",
        Some(Value::Datetime(_)) => "a date",
        _ => "an unsupported value",
    }
}

/// The attributes to write onto an item.
///
/// `None` means "leave alone" on an update and "do not write" on an insert, so
/// the same struct serves both.
#[derive(Debug, Clone, Default)]
pub(super) struct Attributes {
    pub quantity: Option<String>,
    pub bought: Option<String>,
    pub expire: Option<String>,
    pub low: Option<String>,
}

impl Attributes {
    /// Whether nothing at all is set.
    pub(super) fn is_empty(&self) -> bool {
        self.quantity.is_none()
            && self.bought.is_none()
            && self.expire.is_none()
            && self.low.is_none()
    }

    /// The value a fresh item takes.
    ///
    /// Quantity alone is written in the short `name = "1%kg"` form, which is
    /// what a hand-written pantry mostly looks like, and what the parser
    /// normalises to. A `general` item is *always* written short — see
    /// [`check_general_attributes`], which is what stops one reaching here with
    /// an attribute that would need a table.
    fn to_item(&self, section: &str) -> Item {
        let short = section == GENERAL
            || (self.bought.is_none() && self.expire.is_none() && self.low.is_none());
        if short {
            return toml_edit::value(self.quantity.clone().unwrap_or_default());
        }
        let mut table = InlineTable::new();
        self.write_into(&mut table);
        toml_edit::value(table)
    }

    /// Set each attribute that is `Some`, leaving the rest of `table` alone.
    fn write_into(&self, table: &mut InlineTable) {
        for (key, value) in [
            ("quantity", &self.quantity),
            ("bought", &self.bought),
            ("expire", &self.expire),
            ("low", &self.low),
        ] {
            let Some(value) = value else { continue };
            if table.contains_key(key) {
                table.insert(key, value.as_str().into());
                continue;
            }
            // A key added after the last one takes over the space that
            // closed the table, `{ quantity = "1%l" }` becoming
            // `{ quantity = "1%l", expire = "…" }` and not `"1%l" , expire`.
            let closing = table.iter_mut().last().and_then(|(_, last)| {
                let suffix = last.decor().suffix()?.as_str()?.to_string();
                suffix.trim().is_empty().then(|| {
                    last.decor_mut().set_suffix("");
                    suffix
                })
            });
            table.insert(key, value.as_str().into());
            if let (Some(closing), Some(added)) = (closing, table.get_mut(key)) {
                added.decor_mut().set_suffix(closing);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> DocumentMut {
        parse(text, camino::Utf8Path::new("pantry.conf")).expect("parses")
    }

    fn quantity(value: &str) -> Attributes {
        Attributes {
            quantity: Some(value.to_string()),
            ..Default::default()
        }
    }

    /// The defect that started this: a top-level item with attributes is a
    /// *section* to the parser, and rebuilding the file from the parse turned
    /// it into one. Editing in place never looks at it.
    #[test]
    fn a_top_level_item_with_attributes_is_untouched_by_an_unrelated_edit() {
        let mut d = doc("# my pantry notes\n\
             salt = { quantity = \"1%kg\", expire = \"2027-01-01\" }\n\
             \n\
             [fridge]\n\
             milk = { quantity = \"1%l\", shelf = \"top\" }\n");
        insert(&mut d, "fridge", "butter", &quantity("200%g"));

        let out = d.to_string();
        assert!(
            out.contains("salt = { quantity = \"1%kg\", expire = \"2027-01-01\" }"),
            "the top-level item must survive verbatim: {out}"
        );
        assert!(out.contains("# my pantry notes"), "comment lost: {out}");
        assert!(
            out.contains("shelf = \"top\""),
            "unmodelled attribute lost: {out}"
        );
        assert!(out.contains("butter"), "the edit did not happen: {out}");
        assert!(!out.contains("[salt]"), "salt became a section: {out}");
    }

    #[test]
    fn comments_and_blank_lines_survive_a_removal() {
        let mut d = doc("# top\n\
             \n\
             [fridge]\n\
             # keep me\n\
             milk = \"1%l\"\n\
             butter = \"200%g\"\n");
        remove(&mut d, "fridge", "butter");

        let out = d.to_string();
        assert!(out.contains("# top"), "{out}");
        assert!(out.contains("# keep me"), "{out}");
        assert!(out.contains("milk = \"1%l\""), "{out}");
        assert!(!out.contains("butter"), "{out}");
    }

    #[test]
    fn removing_the_last_item_removes_the_section() {
        let mut d = doc("[fridge]\nmilk = \"1%l\"\n\n[larder]\nrice = \"1%kg\"\n");
        remove(&mut d, "fridge", "milk");

        let out = d.to_string();
        assert!(!out.contains("[fridge]"), "{out}");
        assert!(out.contains("[larder]"), "{out}");
    }

    /// An update writes the attribute asked for and leaves every other key
    /// alone, including one this crate has no idea about.
    #[test]
    fn an_update_keeps_attributes_it_does_not_know() {
        let mut d = doc("[fridge]\nmilk = { quantity = \"1%l\", shelf = \"top\" }\n");
        apply(&mut d, "fridge", "milk", &quantity("2%l")).expect("applies");

        let out = d.to_string();
        assert!(out.contains("quantity = \"2%l\""), "{out}");
        assert!(out.contains("shelf = \"top\""), "{out}");
    }

    /// An attribute added to an item written inline is spaced like the ones
    /// already there, whichever way the file spaces them.
    #[test]
    fn an_added_attribute_is_spaced_like_its_neighbours() {
        let expire = Attributes {
            expire: Some("2026-11-02".to_string()),
            ..Default::default()
        };
        let mut d = doc("[fridge]\nmilk = { quantity = \"2%l\" }\ncream = {quantity=\"1\"}\n");
        apply(&mut d, "fridge", "milk", &expire).expect("applies");
        apply(&mut d, "fridge", "cream", &expire).expect("applies");

        let out = d.to_string();
        assert!(
            out.contains("milk = { quantity = \"2%l\", expire = \"2026-11-02\" }"),
            "{out}"
        );
        assert!(
            out.contains("cream = {quantity=\"1\", expire = \"2026-11-02\"}"),
            "{out}"
        );
    }

    /// Changing only the quantity of a short-form item leaves it short form,
    /// rather than expanding it to `{ quantity = "..." }`.
    #[test]
    fn a_comment_after_an_item_survives_an_update() {
        let mut d = doc("[fridge]\nmilk = \"1%l\" # semi-skimmed\neggs = \"6\"   # free range\n");
        apply(&mut d, "fridge", "milk", &quantity("2%l")).unwrap();
        apply(
            &mut d,
            "fridge",
            "eggs",
            &Attributes {
                expire: Some("2027-01-01".to_string()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            d.to_string(),
            "[fridge]\nmilk = \"2%l\" # semi-skimmed\neggs = { quantity = \"6\", expire = \"2027-01-01\" }   # free range\n"
        );
    }

    #[test]
    fn a_short_form_item_stays_short_when_only_the_quantity_changes() {
        let mut d = doc("[fridge]\nmilk = \"1%l\"\n");
        apply(&mut d, "fridge", "milk", &quantity("2%l")).expect("applies");
        assert!(d.to_string().contains("milk = \"2%l\""), "{d}");
    }

    /// ...and grows into one only when an attribute needs somewhere to live.
    #[test]
    fn a_short_form_item_grows_attributes_when_one_is_set() {
        let mut d = doc("[fridge]\nmilk = \"1%l\"\n");
        apply(
            &mut d,
            "fridge",
            "milk",
            &Attributes {
                expire: Some("2027-01-01".to_string()),
                ..Default::default()
            },
        )
        .expect("applies");

        let out = d.to_string();
        assert!(out.contains("quantity = \"1%l\""), "quantity kept: {out}");
        assert!(out.contains("expire = \"2027-01-01\""), "{out}");
    }

    /// A value that is neither a quantity nor a set of attributes is refused
    /// rather than guessed at. Overwriting it is what lost data before.
    #[test]
    fn an_update_refuses_a_value_it_cannot_interpret() {
        let mut d = doc("[fridge]\nmilk = 3\n");
        let error = apply(&mut d, "fridge", "milk", &quantity("2%l")).expect_err("refuses");
        assert!(
            error.to_string().contains("bare number"),
            "the message should say what it found: {error}"
        );
        assert!(d.to_string().contains("milk = 3"), "unchanged: {d}");
    }

    /// A new item in `general` goes above the first section header, and always
    /// in short form — the parser reads a top-level inline table as a section.
    #[test]
    fn a_general_item_is_written_short_form_at_the_top() {
        let mut d = doc("[fridge]\nmilk = \"1%l\"\n");
        insert(
            &mut d,
            GENERAL,
            "salt",
            &Attributes {
                quantity: Some("1%kg".to_string()),
                expire: Some("2027-01-01".to_string()),
                ..Default::default()
            },
        );

        let out = d.to_string();
        assert!(out.contains("salt = \"1%kg\""), "{out}");
        assert!(
            out.find("salt").unwrap() < out.find("[fridge]").unwrap(),
            "a top-level item must come before the first header: {out}"
        );
        // Re-reading must see an item, not a section.
        let reparsed = cooklang::pantry::parse_lenient(&out);
        let conf = reparsed.output().expect("parses");
        assert!(conf.sections.contains_key(GENERAL), "{out}");
        assert!(!conf.sections.contains_key("salt"), "{out}");
    }

    #[test]
    fn a_new_section_is_created_for_a_new_item() {
        let mut d = doc("[fridge]\nmilk = \"1%l\"\n");
        insert(&mut d, "larder", "rice", &quantity("1%kg"));

        let out = d.to_string();
        assert!(out.contains("[larder]"), "{out}");
        assert!(out.contains("rice = \"1%kg\""), "{out}");
    }

    #[test]
    fn a_section_header_is_not_an_item_of_general() {
        let d = doc("salt = \"1%kg\"\n\n[fridge]\nmilk = \"1%l\"\n");
        assert!(item_exists(&d, GENERAL, "salt"));
        assert!(
            !item_exists(&d, GENERAL, "fridge"),
            "a table is a section, not a top-level item"
        );
        assert!(item_exists(&d, "fridge", "milk"));
    }

    /// An item with attributes and no quantity is written with attributes; one
    /// with nothing at all is written short with an empty quantity, which is
    /// what the parser normalises to.
    #[test]
    fn an_item_with_no_attributes_is_written_with_an_empty_quantity() {
        let mut d = doc("[fridge]\n");
        insert(&mut d, "fridge", "milk", &Attributes::default());
        assert!(d.to_string().contains("milk = \"\""), "{d}");
    }

    /// A rename touches the header and nothing else: the section stays where
    /// it was, its comment stays above it, and its items keep their forms.
    #[test]
    fn a_renamed_section_keeps_its_place_comments_and_items() {
        let mut d = doc("salt = \"1%kg\"\n\
             \n\
             # cold things\n\
             [fridge]\n\
             milk = \"1%l\" # semi-skimmed\n\
             eggs = { quantity = \"6\", expire = \"2027-01-01\" }\n\
             \n\
             [freezer]\n\
             peas = \"500%g\"\n");
        rename_section(&mut d, "fridge", "Fridge door");

        assert_eq!(
            d.to_string(),
            "salt = \"1%kg\"\n\
             \n\
             # cold things\n\
             [\"Fridge door\"]\n\
             milk = \"1%l\" # semi-skimmed\n\
             eggs = { quantity = \"6\", expire = \"2027-01-01\" }\n\
             \n\
             [freezer]\n\
             peas = \"500%g\"\n"
        );
    }

    /// A section written inline among the top-level entries keeps its place
    /// among them rather than moving to the end.
    #[test]
    fn an_inline_section_keeps_its_place_among_top_level_entries() {
        let mut d = doc("fridge = { milk = \"1%l\" }\nshelf = { rice = \"1%kg\" }\n");
        rename_section(&mut d, "fridge", "cold");
        assert_eq!(
            d.to_string(),
            "cold = { milk = \"1%l\" }\nshelf = { rice = \"1%kg\" }\n"
        );
    }

    #[test]
    fn a_name_in_use_is_found_ignoring_case_but_not_the_section_itself() {
        let d = doc("salt = \"1%kg\"\n[fridge]\nmilk = \"1%l\"\n[freezer]\npeas = \"1\"\n");
        assert_eq!(
            root_key_like(&d, "FREEZER", "fridge").as_deref(),
            Some("freezer")
        );
        assert_eq!(root_key_like(&d, "Salt", "fridge").as_deref(), Some("salt"));
        assert_eq!(root_key_like(&d, "Fridge", "fridge"), None);
        assert_eq!(root_key_like(&d, "pantry", "fridge"), None);
    }
}
