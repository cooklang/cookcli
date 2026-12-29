// This file includes a substantial portion of code from
// https://github.com/Zheoni/cooklang-chef
//
// The original code is licensed under the MIT License, a copy of which
// is provided below in addition to our project's license.
//
//

// MIT License

// Copyright (c) 2023 Francisco J. Sanchez

// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:

// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.

// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

//! Aggregating several recipes into one shopping list.
//!
//! [`generate`] is the whole command: it loads the aisle and pantry
//! configuration from the [`Context`], expands each recipe's references,
//! merges duplicate ingredients, subtracts what the pantry already holds, and
//! returns an [`AggregatedList`].
//!
//! [`extract_ingredients`] is the accumulation step on its own, for callers
//! that build a list incrementally — the web server adds one recipe at a time
//! and picks which references to follow per recipe.
//!
//! [`ShoppingListStore`] is the other half: the `.shopping-list` and
//! `.shopping-checked` files that remember which recipes someone put on their
//! list and what they have already ticked off while shopping.

mod days;
mod store;
mod typed;

pub use days::{section_date, DayRange};
pub use store::{
    recipe_display_name, FreeHandItem, OptionalReference, OptionalSelection, ShoppingListStore,
    StoredEntry,
};
pub use typed::{edited_item, read_typed_line, read_typed_text, TypedItem};

use crate::{
    find,
    format::{quantity::ordered_components, shopping_list::quantity_fmt},
    parser::{parse_recipe_at, parse_unscaled, PARSER},
    ConfigSource, Context, CoreError, Diagnostic, DiagnosticKind, Outcome, RecipeSource,
    UnscalableCause,
};
use camino::{Utf8Path, Utf8PathBuf};
use cooklang::{
    aisle::AisleConf,
    convert::Converter,
    ingredient_list::IngredientList,
    metadata::StdKey,
    pantry::PantryConf,
    quantity::{GroupedQuantity, Number, Quantity, Value},
    Recipe,
};
use cooklang_find::RecipeEntry;
use serde::{Deserialize, Serialize};

/// Where to find the aisle configuration format, quoted when there is none.
const AISLE_DOCS: &str = "https://cooklang.org/docs/spec/#shopping-lists";

/// One recipe to include in a shopping list, with its scaling factor.
///
/// The recipe is a [`RecipeSource`], matching
/// [`recipe::read`](crate::recipe::read): a [`RecipeSource::Path`] is looked up
/// under [`Context::base_path`], and a [`RecipeSource::Content`] is used as it
/// stands, so an editor can put an unsaved buffer on a shopping list.
///
/// CookCLI's `name:factor` argument spelling is a *command-line* convention
/// rather than a property of a recipe name, so it is not parsed here — callers
/// that accept arguments in that form split them with
/// [`split_name_and_scale`](crate::recipe::split_name_and_scale) first.
///
/// # In-memory recipes and their references
///
/// Only the recipe *itself* comes from memory. A [`RecipeSource::Content`]
/// recipe that references another recipe (`@./sauce{}`) still has that
/// reference resolved from disk under [`Context::base_path`], because a
/// reference names a file and nothing in this API carries a second buffer to
/// resolve it against. So a buffer whose references all exist on disk works;
/// a wholly in-memory recipe *graph* does not, and a reference that names an
/// unsaved file fails with [`CoreError::RecipeNotFound`] exactly as a path
/// recipe would.
#[derive(Debug, Clone, PartialEq)]
pub struct ScaledRecipe {
    /// Where the recipe comes from.
    pub source: RecipeSource,
    /// Scaling factor applied to the recipe's quantities. Pass `1.0` to leave
    /// them alone.
    pub scale: f64,
    /// Only the days of a menu to shop for: its sections dated (a
    /// `YYYY-MM-DD` in the name, see [`section_date`]) within the range, and
    /// what they reference. `None`
    /// takes the whole recipe. A recipe with no dated section has no days to
    /// choose from and is taken whole either way.
    pub days: Option<DayRange>,
}

impl ScaledRecipe {
    /// A recipe at its authored scale.
    pub fn new(source: RecipeSource) -> Self {
        Self {
            source,
            scale: 1.0,
            days: None,
        }
    }

    /// A recipe scaled by `scale`.
    pub fn scaled(source: RecipeSource, scale: f64) -> Self {
        Self {
            source,
            scale,
            days: None,
        }
    }

    /// The same recipe narrowed to the sections dated within `days`.
    pub fn on_days(self, days: DayRange) -> Self {
        Self {
            days: Some(days),
            ..self
        }
    }
}

/// What to put on the shopping list.
#[derive(Debug, Clone, Default)]
pub struct GenerateRequest {
    /// The recipes to include, each with its own scaling factor.
    pub recipes: Vec<ScaledRecipe>,
    /// Leave recipes referenced from within a recipe unexpanded.
    ///
    /// This does not drop the reference: it stays on the list as an item named
    /// after the referenced recipe, with no quantity.
    pub ignore_references: bool,
    /// Extra items to add to the list that no recipe calls for — the paper
    /// towels and bin bags that belong on the same shopping trip.
    ///
    /// Each entry is a shopping list line: a bare name (`paper towels`) for
    /// something with no amount, or the brace form (`flour{200%g}`,
    /// `eggs{12}`) to give one. The name is taken as written (`#1 flour`
    /// stays `#1 flour`), except that one leading `@` is dropped. They are aggregated with
    /// the recipe ingredients rather than kept apart, so an extra item sharing
    /// a name with one a recipe already asks for merges into it, lands in its
    /// aisle category, and is subtracted from by the pantry — exactly as that
    /// ingredient would be.
    pub extra_items: Vec<String>,
    /// Put the recipes' optional ingredients (`@?chives`) on the list too,
    /// marked as optional.
    ///
    /// Off by default: a recipe contributes only what it needs, so an optional
    /// garnish is bought only when someone asks for it. An optional recipe
    /// reference (`@?./sauce{}`) is left out with everything it would add.
    pub include_optional: bool,
}

/// How [`extract_ingredients`] should treat recipe references.
#[derive(Debug, Clone, Default)]
pub struct ExtractOptions<'a> {
    /// Leave referenced recipes unexpanded. See
    /// [`GenerateRequest::ignore_references`].
    pub ignore_references: bool,
    /// Which references to follow, by their display path (`sauces/tomato`).
    /// `None` follows all of them. Ignored when `ignore_references` is set.
    ///
    /// Both sides of the comparison are put through
    /// [`find::resolve_reference`] first, so a reference written `@./sauce{}`
    /// is named by `./sauce` and by `sauce` alike, and one written
    /// `@../shared/sauce{}` by the `shared/sauce` it resolves to.
    pub included_references: Option<&'a [String]>,
    /// Collect optional ingredients into [`ShoppingIngredients::optional`]
    /// instead of leaving them out. See [`GenerateRequest::include_optional`].
    pub include_optional: bool,
    /// Resolve recipes only inside `base_path`: a name or a reference that
    /// lands outside once links are followed answers as not found. For lists
    /// built on someone else's behalf — the server sets it; the CLI reads
    /// under the user's own permissions and leaves it off (#698).
    pub confined: bool,
    /// The menu this recipe is listed under, by path, when it comes from one
    /// on a stored shopping list. It heads the chain of ancestors (see
    /// "Cycles" on [`extract_ingredients`]), so a nested menu whose
    /// references lead back to it — `A` → `B` → `C` → `A` — does not count
    /// `A` a second time. `None` for a recipe added on its own.
    pub within: Option<&'a str>,
    /// How many recipes may still be read, shared by every call that makes up
    /// one list. `None` reads as many as the list needs.
    pub reads: Option<&'a ReadBudget>,
}

/// How many recipes one shopping list may read.
///
/// The work a list takes is not in its length: one menu can stand for hundreds
/// of recipes. Each recipe or menu read counts once, however it was reached.
#[derive(Debug)]
pub struct ReadBudget {
    limit: usize,
    spent: std::cell::Cell<usize>,
}

impl ReadBudget {
    /// A budget of `limit` recipes, none of them read yet.
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            spent: std::cell::Cell::new(0),
        }
    }

    /// Fails with [`CoreError::TooManyRecipes`] once more than the limit was
    /// asked for.
    pub fn check(&self) -> Result<(), CoreError> {
        if self.spent.get() > self.limit {
            return Err(CoreError::TooManyRecipes { limit: self.limit });
        }
        Ok(())
    }

    fn spend(&self) -> Result<(), CoreError> {
        self.spent.set(self.spent.get().saturating_add(1));
        self.check()
    }
}

/// What [`extract_ingredients`] accumulates into: the ingredients the recipes
/// need, and apart from them the optional ones.
///
/// Optional amounts are never merged into required ones, so the required
/// total is what the recipes cannot do without, and the same ingredient can
/// appear in both lists — 100 g of parmesan in the sauce, and 50 g more on
/// top if you like.
#[derive(Debug, Default)]
pub struct ShoppingIngredients {
    /// Ingredients the recipes need.
    pub required: IngredientList,
    /// Optional ingredients, and everything an optional recipe reference adds.
    /// Stays empty unless [`ExtractOptions::include_optional`] is set.
    pub optional: IngredientList,
}

/// One ingredient on a shopping list.
///
/// `#[non_exhaustive]` because this is an output type that consumers read
/// rather than construct.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListItem {
    /// The ingredient's name, after aisle synonyms have been folded onto the
    /// configuration's preferred spelling.
    pub name: String,
    /// How much to buy, rendered the way the human and markdown output show it
    /// — `"200 g"`, or just `"3"` for an ingredient with no unit.
    ///
    /// More than one entry when the recipes asked for units that do not
    /// convert into each other (`200 g` of flour plus `1 cup` of flour), and
    /// empty when no recipe gave a quantity at all. Several entries are ordered
    /// by unit name with the unitless one first, as
    /// [`ordered_components`](crate::format::quantity::ordered_components)
    /// describes.
    pub quantities: Vec<String>,
    /// The recipes can do without it: an optional ingredient, or one an
    /// optional recipe reference adds. The same name can appear twice, once
    /// required and once optional, because the two amounts are kept apart.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
}

/// One ingredient on the list with `cooklang`'s own quantity model, for the
/// formatters. See [`AggregatedList::raw_items`].
#[derive(Debug, Clone)]
pub(crate) struct RawItem {
    pub(crate) name: String,
    pub(crate) quantity: GroupedQuantity,
    pub(crate) optional: bool,
}

/// A group of ingredients sharing an aisle category.
///
/// `#[non_exhaustive]` because this is an output type that consumers read
/// rather than construct.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListCategory {
    /// The category's name, as spelled in the aisle configuration. Ingredients
    /// the configuration does not mention land in a trailing `"other"`.
    pub name: String,
    /// The ingredients in this category.
    pub items: Vec<ListItem>,
}

/// A finished shopping list.
///
/// Both views describe the same ingredients: [`items`](Self::items) in the
/// order the recipes introduced them, and [`categories`](Self::categories)
/// grouped and ordered by the aisle configuration. Which one to show is the
/// caller's choice — CookCLI's `--plain` picks the former.
///
/// `#[non_exhaustive]` because this is an output type that consumers read
/// rather than construct.
#[non_exhaustive]
#[derive(Debug, Clone, Serialize)]
pub struct AggregatedList {
    /// Every ingredient, uncategorised, in the order the recipes introduced
    /// them.
    pub items: Vec<ListItem>,
    /// The same ingredients grouped by aisle category. Empty categories are
    /// dropped, so this is empty when the list is.
    pub categories: Vec<ListCategory>,

    /// The same as [`items`](Self::items), keeping `cooklang`'s own quantity
    /// model. The formatters in [`crate::format::shopping_list`] need the
    /// structured values; consumers outside this crate get the rendered
    /// strings above.
    #[serde(skip)]
    pub(crate) raw_items: Vec<RawItem>,
    /// The same as [`categories`](Self::categories), likewise unrendered.
    #[serde(skip)]
    pub(crate) raw_categories: Vec<(String, Vec<RawItem>)>,
}

impl AggregatedList {
    /// True when nothing needs buying.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Build both views from the aggregated required and optional lists.
    ///
    /// The uncategorised pairs are taken first because
    /// [`IngredientList::categorize`] consumes the list and reorders what it
    /// keeps, so the insertion order cannot be recovered afterwards. Optional
    /// items follow the required ones, both uncategorised and within each
    /// category.
    fn build(required: IngredientList, optional: IngredientList, aisle: &AisleConf) -> Self {
        let raw = |list: &IngredientList, optional: bool| {
            list.iter()
                .map(|(name, quantity)| RawItem {
                    name: name.clone(),
                    quantity: quantity.clone(),
                    optional,
                })
                .collect::<Vec<_>>()
        };
        let mut raw_items = raw(&required, false);
        raw_items.extend(raw(&optional, true));
        let items = raw_items.iter().map(ListItem::render).collect();

        // Categories keep the aisle configuration's order, with "other" last,
        // whichever of the two lists a category first turns up in.
        let rank = |category: &str| {
            aisle
                .categories
                .iter()
                .position(|c| c.name == category)
                .unwrap_or(usize::MAX)
        };
        let mut raw_categories: Vec<(String, Vec<RawItem>)> = Vec::new();
        for (list, optional) in [(required, false), (optional, true)] {
            for (category, items) in list.categorize(aisle) {
                let items = raw(&items, optional);
                match raw_categories.iter_mut().find(|(c, _)| *c == category) {
                    Some((_, existing)) => existing.extend(items),
                    None => raw_categories.push((category, items)),
                }
            }
        }
        raw_categories.sort_by_key(|(category, _)| rank(category));

        let categories = raw_categories
            .iter()
            .map(|(name, items)| ListCategory {
                name: name.clone(),
                items: items.iter().map(ListItem::render).collect(),
            })
            .collect();

        Self {
            items,
            categories,
            raw_items,
            raw_categories,
        }
    }
}

/// Fold case variants of an ingredient's name into a single entry.
///
/// [`IngredientList`] keys on the name as spelled, so `sugar` and `Sugar`
/// travel the pipeline as two items — yet the pantry lookup, the server's
/// checked set and the aisle all match case-insensitively, which subtracted
/// stock from, and ticked, *each* variant separately (#694). The first
/// spelling seen keeps the name; the quantities are summed by
/// [`IngredientList::add_ingredient`], converting units as usual.
pub fn merge_case_variants(list: IngredientList) -> IngredientList {
    let mut spellings: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut merged = IngredientList::new();
    for (name, quantity) in list.iter() {
        let name = spellings
            .entry(name.to_lowercase())
            .or_insert_with(|| name.clone());
        merged.add_ingredient(name.clone(), quantity, PARSER.converter());
    }
    merged
}

impl ListItem {
    fn render(item: &RawItem) -> Self {
        Self {
            name: item.name.clone(),
            quantities: ordered_components(&item.quantity)
                .into_iter()
                .map(quantity_fmt)
                .collect(),
            optional: item.optional,
        }
    }
}

/// Build a shopping list from several recipes.
///
/// Ingredients with the same name are merged — letter case ignored, the
/// first spelling kept — converting units where they convert; the aisle
/// configuration from [`Context::aisle`] folds synonyms onto
/// one spelling and supplies the categories; the pantry configuration from
/// [`Context::pantry`] is subtracted from what is left. Pass
/// [`ConfigSource::None`] for either to skip that step — that is how CookCLI's
/// `--ignore-pantry` works.
///
/// Warnings — a recipe with suspect syntax, a configuration file that could not
/// be parsed, no aisle configuration at all — come back as
/// [`Outcome::diagnostics`] rather than being logged, each attributed to the
/// file it came from.
///
/// # Errors
///
/// - [`CoreError::Io`] if a configuration file or recipe is named but cannot be
///   read. A configuration file that is simply absent is not an error: pass
///   [`ConfigSource::None`].
/// - [`CoreError::RecipeNotFound`] if a recipe, or a recipe it references,
///   does not exist.
/// - [`CoreError::Parse`] if any recipe reached has parse errors.
///
/// A recipe that reaches itself is *not* an error, and neither is a reference
/// that cannot be scaled to the amount it asks for: both are warnings. See
/// [`extract_ingredients`].
pub fn generate(ctx: &Context, req: GenerateRequest) -> Result<Outcome<AggregatedList>, CoreError> {
    let mut diagnostics = Vec::new();

    // Both configurations are read up front and held for the whole call:
    // `AisleConf` borrows its category and ingredient names straight out of
    // the text it was parsed from.
    let aisle_text = ctx.aisle().read()?;
    let aisle = load_aisle(aisle_text.as_deref(), ctx.aisle(), &mut diagnostics);
    let pantry_text = ctx.pantry().read()?;
    let pantry = load_pantry(pantry_text.as_deref(), ctx.pantry(), &mut diagnostics);

    let options = ExtractOptions {
        ignore_references: req.ignore_references,
        included_references: None,
        include_optional: req.include_optional,
        confined: false,
        within: None,
        reads: None,
    };

    let mut list = ShoppingIngredients::default();
    for recipe in &req.recipes {
        diagnostics.extend(extract_ingredients(ctx, recipe, &options, &mut list)?);
    }

    // Extra items join the list after the recipes, so they keep the order the
    // user wrote them in and fall below the ingredients on the uncategorised
    // view. From here on they are indistinguishable from a recipe ingredient:
    // `use_common_names`, categorisation and the pantry all treat them the
    // same, which is what lets an extra "milk" merge with a recipe's.
    for spec in &req.extra_items {
        diagnostics.extend(add_extra_item(spec, &mut list.required)?);
    }

    // Case variants merge before anything else reads the list, so `sugar`
    // and `Sugar` buy, categorise and deplete the pantry as one ingredient
    // under the first spelling (#694).
    let mut required =
        merge_case_variants(list.required).use_common_names(&aisle, PARSER.converter());
    let mut optional =
        merge_case_variants(list.optional).use_common_names(&aisle, PARSER.converter());
    if let Some(pantry) = &pantry {
        optional = subtract_pantry_from_optional(optional, &required, pantry);
        required = required.subtract_pantry(pantry, PARSER.converter());
    }

    Ok(Outcome::with_diagnostics(
        AggregatedList::build(required, optional, &aisle),
        diagnostics,
    ))
}

/// Subtract the pantry from the optional list, except for ingredients the
/// required list also has.
///
/// Pantry stock counts against the required amount first, and
/// [`IngredientList::subtract_pantry`] does not say what is left over. Taking
/// the same stock off the optional amount as well would count it twice, so an
/// ingredient needed both ways keeps its whole optional amount: at worst the
/// shopper is offered a little more garnish than they need.
pub fn subtract_pantry_from_optional(
    optional: IngredientList,
    required: &IngredientList,
    pantry: &PantryConf,
) -> IngredientList {
    let required_names: std::collections::HashSet<String> = required
        .iter()
        .map(|(name, _)| name.to_lowercase())
        .collect();
    let converter = PARSER.converter();

    let mut only_optional = IngredientList::new();
    for (name, quantity) in optional.iter() {
        if !required_names.contains(&name.to_lowercase()) {
            only_optional.add_ingredient(name.clone(), quantity, converter);
        }
    }
    let remaining: std::collections::HashMap<String, GroupedQuantity> = only_optional
        .subtract_pantry(pantry, converter)
        .iter()
        .map(|(name, quantity)| (name.clone(), quantity.clone()))
        .collect();

    let mut result = IngredientList::new();
    for (name, quantity) in optional.iter() {
        if required_names.contains(&name.to_lowercase()) {
            result.add_ingredient(name.clone(), quantity, converter);
        } else if let Some(left) = remaining.get(name) {
            result.add_ingredient(name.clone(), left, converter);
        }
    }
    result
}

/// Add one extra item — a shopping list line, as in
/// [`GenerateRequest::extra_items`] — to `list`, merging it with any
/// ingredient of the same name already there.
///
/// Errors as [`CoreError::Parse`] when the entry is not a single item.
pub fn add_extra_item(spec: &str, list: &mut IngredientList) -> Result<Vec<Diagnostic>, CoreError> {
    let item = parse_extra_item(spec)?;
    list.add_shopping_item(&item, PARSER.converter());
    Ok(Vec::new())
}

/// Add a free-hand item of the stored list to `list` under its own name,
/// merging it with any ingredient of the same name already there.
///
/// The name is taken as it is: `#1 flour`, `~ramen` and `@milk` stay what
/// they say, as no Cooklang markup is read from it.
pub fn add_free_hand_item(item: &FreeHandItem, list: &mut IngredientList) {
    list.add_shopping_item(&item.to_ingredient_item(), PARSER.converter());
}

/// Read one [`GenerateRequest::extra_items`] entry as a one-line shopping
/// list: `paper towels`, `milk{2%l}`.
///
/// One leading `@` — the sigil a Cooklang user reaches for out of habit — is
/// tolerated rather than kept in the name. Nothing else in the name is read
/// as markup.
///
/// Errors as [`CoreError::Parse`], naming the entry as the user wrote it, when
/// the entry is not one item with a name: an empty entry, braces that do not
/// close, a recipe line (`./Soup`), or more than one line.
fn parse_extra_item(spec: &str) -> Result<cooklang::shopping_list::IngredientItem, CoreError> {
    use cooklang::shopping_list::{self, ShoppingListItem};

    let rest = spec.trim_start();
    let rest = rest.strip_prefix('@').unwrap_or(rest).trim_start();
    // Where the parsed text starts in the entry, so a span points at it.
    let offset = spec.len() - rest.len();
    let body = rest.trim_end();

    let invalid = |message: String, span: Option<std::ops::Range<usize>>, rendered: String| {
        let mut diagnostic = Diagnostic::error(message);
        if let Some(span) = span {
            diagnostic.location = Some(crate::diagnostic::Location {
                file: None,
                span: Some((span.start + offset..span.end + offset).into()),
            });
        }
        CoreError::Parse {
            name: spec.to_string(),
            diagnostics: vec![diagnostic],
            rendered,
        }
    };
    let plain = |message: &str| invalid(message.to_string(), None, format!("Error: {message}\n"));

    if body.contains('\n') || body.contains('\r') {
        return Err(plain("an extra item is a single line"));
    }
    let list = shopping_list::parse(body).map_err(|e| {
        let mut rendered = Vec::new();
        cooklang::error::write_rich_error(&e, spec, body, false, &mut rendered).ok();
        let span = cooklang::error::RichError::labels(&e)
            .first()
            .map(|(span, _)| span.range());
        invalid(
            e.to_string(),
            span,
            String::from_utf8_lossy(&rendered).into_owned(),
        )
    })?;
    let mut items = list.items.into_iter();
    match (items.next(), items.next()) {
        (None, _) => Err(plain("an extra item needs a name")),
        (Some(ShoppingListItem::Ingredient(item)), None) => {
            if item.name.contains(['{', '}']) {
                Err(plain("the braces of an extra item's amount do not close"))
            } else {
                Ok(item)
            }
        }
        (Some(ShoppingListItem::Recipe(_)), None) => {
            Err(plain("an extra item is an ingredient, not a recipe"))
        }
        (Some(_), Some(_)) => Err(plain("an extra item is a single item")),
    }
}

/// Parse an aisle configuration, degrading to an empty one rather than failing.
///
/// An unparseable aisle file is reported as a warning and the list comes out
/// uncategorised. That is deliberately the behaviour CookCLI has today; see
/// <https://github.com/cooklang/cookcli/issues/416>.
fn load_aisle<'a>(
    text: Option<&'a str>,
    source: &ConfigSource,
    diagnostics: &mut Vec<Diagnostic>,
) -> AisleConf<'a> {
    let Some(text) = text else {
        let mut diagnostic = Diagnostic::warning(
            "no aisle configuration found, so the list will not be categorised",
        );
        diagnostic.hints = vec![format!(
            "the aisle file format is documented at {AISLE_DOCS}"
        )];
        diagnostics.push(diagnostic);
        return AisleConf::default();
    };

    let parsed = cooklang::aisle::parse_lenient(text);
    for warning in parsed.report().warnings() {
        diagnostics.push(at_source(
            Diagnostic::warning(format!("aisle configuration: {warning}")),
            source,
        ));
    }
    parsed.output().cloned().unwrap_or_else(|| {
        diagnostics.push(at_source(
            Diagnostic::warning(
                "aisle configuration could not be parsed, so the list will not be categorised",
            ),
            source,
        ));
        AisleConf::default()
    })
}

/// Parse a pantry configuration, degrading to none rather than failing.
fn load_pantry(
    text: Option<&str>,
    source: &ConfigSource,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<PantryConf> {
    let text = text?;

    let parsed = cooklang::pantry::parse_lenient(text);
    for warning in parsed.report().warnings() {
        diagnostics.push(at_source(
            Diagnostic::warning(format!("pantry configuration: {warning}")),
            source,
        ));
    }

    match parsed.output().cloned() {
        Some(mut pantry) => {
            // Redundant today: `parse_lenient` already builds the name index
            // that `subtract_pantry` looks ingredients up through, so removing
            // this call breaks no test. Kept because the CLI has always made it
            // and `rebuild_index` is documented as the way to resync the index
            // with `sections` — cheap insurance if that ever stops holding.
            pantry.rebuild_index();
            Some(pantry)
        }
        None => {
            diagnostics.push(at_source(
                Diagnostic::warning(
                    "pantry configuration could not be parsed, so nothing will be subtracted",
                ),
                source,
            ));
            None
        }
    }
}

/// Attribute a configuration diagnostic to its file, when it came from one.
fn at_source(diagnostic: Diagnostic, source: &ConfigSource) -> Diagnostic {
    match source.path() {
        Some(path) => diagnostic.at_file(path),
        None => diagnostic,
    }
}

/// Add one recipe's ingredients to `list`, expanding the recipes it references.
///
/// Quantities are merged into whatever `list` already holds, so several calls
/// accumulate one combined list. Returns the parse warnings raised on the way,
/// each attributed to the file it came from — with several recipes going into
/// one list, an unattributed warning says nothing useful.
///
/// # Reference expansion
///
/// A recipe reference (`@./sauce{}`) is replaced by the referenced recipe's
/// ingredients. A quantity on the reference (`@./sauce{500%ml}`) scales the
/// referenced recipe to that target rather than multiplying it.
///
/// Expansion is recursive: every reference is followed, and so is every
/// reference inside what it leads to, however deep the chain runs. It used to
/// stop three files in, and anything below that fell off the list with no
/// warning (<https://github.com/cooklang/cookcli/issues/509>). Two things bound
/// the descent: the cycle check below, and a hard depth limit for a chain long
/// enough to exhaust the stack without ever repeating itself — a hundred
/// levels, which no collection written by hand comes near.
///
/// A reference with no quantity of its own inherits the factor the recipe that
/// named it was scaled by, so scaling a menu scales everything under it. One
/// with a quantity names an absolute target instead, and the factor *that*
/// reaches is what carries on down from there.
///
/// A target the referenced recipe cannot be scaled to — a weight when it has
/// no `yield`, servings when it declares none — puts the reference itself on
/// the list, as `--ignore-references` would, with a warning saying what to
/// change. Nothing below it is expanded.
///
/// **Every reference is resolved from disk**, under [`Context::base_path`],
/// including the references of a [`RecipeSource::Content`] recipe. Only the
/// starting recipe can come from memory; see [`ScaledRecipe`].
///
/// # Cycles
///
/// A reference back to a recipe already being expanded — the starting recipe,
/// or anything between it and here — is **not followed**. It raises a
/// [`Severity::Warning`] diagnostic naming the cycle instead.
///
/// Without that, two recipes referencing each other did not loop — expansion is
/// bounded, not recursive — but they silently double-counted: the starting
/// recipe's ingredients went in once directly and once more when the cycle led
/// back to it, and the deeper the mutual references the further the quantities
/// drifted (<https://github.com/cooklang/cookcli/issues/424>). A shopping list
/// with quietly wrong quantities is worse than one that says something is
/// wrong, so this warns rather than failing: the list is still produced, and it
/// is now correct.
///
/// What is tracked is the **chain of ancestors**, not everything seen. A recipe
/// two dishes both reference — one sauce for the pasta and the salad — is still
/// expanded for each of them, because neither is inside the other. Only a
/// reference that leads back up its own chain is refused.
///
/// Identity is the resolved file path, so a [`RecipeSource::Content`] starting
/// recipe has none: a reference cycle leading back to an unsaved buffer cannot
/// be recognised, since nothing on disk is that buffer.
///
/// # Errors
///
/// See [`generate`], which reports the same failures.
pub fn extract_ingredients(
    ctx: &Context,
    recipe: &ScaledRecipe,
    options: &ExtractOptions<'_>,
    list: &mut ShoppingIngredients,
) -> Result<Vec<Diagnostic>, CoreError> {
    let base_path = ctx.base_path();
    let converter = PARSER.converter();

    if let Some(reads) = options.reads {
        reads.spend()?;
    }
    let (parsed, mut diagnostics) =
        parse_source(base_path, &recipe.source, recipe.scale, options.confined)?;

    let starting_entry = match &recipe.source {
        RecipeSource::Path(path) => {
            if options.confined {
                find::get_recipe_inside(base_path, path.as_str()).ok()
            } else {
                find::get_recipe(base_path, path.as_str()).ok()
            }
        }
        // An unsaved buffer is no file, so nothing can reference it.
        RecipeSource::Content { .. } => None,
    };

    let kept = recipe
        .days
        .as_ref()
        .map(|days| (days, days::kept_ingredients(&parsed, days)));
    let ref_indices = add_ingredients(
        list,
        &parsed,
        converter,
        options.ignore_references,
        options.include_optional,
        false,
        match &kept {
            Some((_, days::Kept::Ingredients(kept))) => Some(kept),
            _ => None,
        },
    );
    if let Some((range, kept)) = &kept {
        let is_menu = starting_entry.as_ref().is_some_and(RecipeEntry::is_menu);
        let warning = match kept {
            // A recipe has no days, and nobody expects it to: only a menu
            // that turns out to have none is worth a word.
            days::Kept::Undated if is_menu => Some(
                "No section of this menu is dated (YYYY-MM-DD in its name), so it has no days to \
                 choose from: all of it is on the list"
                    .to_string(),
            ),
            days::Kept::Ingredients(kept) if kept.is_empty() => Some(format!(
                "None of this menu's days is in the range asked for ({range}), so nothing \
                 from it is on the list"
            )),
            _ => None,
        };
        if let Some(message) = warning {
            let mut warning = Diagnostic::warning(message);
            if let Some(path) = starting_entry.as_ref().and_then(|entry| entry.path()) {
                warning = warning.at_file(path.clone());
            }
            diagnostics.push(warning);
        }
    }

    // The chain of recipes currently being expanded, innermost last, by
    // resolved file path. A reference resolving to something already on it
    // would lead back up its own chain, so it is refused rather than followed.
    // See "Cycles" above for why this is the ancestor chain and not every
    // recipe seen.
    //
    // A recipe listed under a menu is expanded as part of it, so the menu
    // heads the chain. Without it, a menu `B` used as a meal of `A` was
    // expanded on its own: `B` → `C` → `A` went on into `A`, whose recipes
    // were already on the list, and counted them twice.
    let within_entry = options.within.and_then(|menu| {
        if options.confined {
            find::get_recipe_inside(base_path, menu).ok()
        } else {
            find::get_recipe(base_path, menu).ok()
        }
    });
    let ancestors: Vec<Utf8PathBuf> = within_entry
        .iter()
        .chain(starting_entry.iter())
        .filter_map(|entry| entry.path().cloned())
        .collect();

    tracing::debug!(
        "ignore_references = {}, ref_indices.len() = {}",
        options.ignore_references,
        ref_indices.len()
    );

    if !options.ignore_references {
        Expansion {
            base_path,
            converter,
            list,
            diagnostics: &mut diagnostics,
            include_optional: options.include_optional,
            confined: options.confined,
            reads: options.reads,
        }
        .expand(
            &parsed,
            &ref_indices,
            recipe.scale,
            options.included_references,
            &ancestors,
        )?;
    }

    Ok(diagnostics)
}

/// The selection lines for the optional ingredients of `recipe` named in
/// `names`, with the amounts to buy at the recipe's scale.
///
/// This is what a shopping list records when someone accepts optional
/// ingredients while adding a recipe: each named ingredient's optional
/// occurrences are added up, scaled, and written as the final amount, so a
/// reader never has to look the recipe up again. Amounts that do not add up
/// into one quantity (`1 pinch` and `5 g`) become one selection each.
///
/// Names are compared case-insensitively with surrounding whitespace trimmed,
/// against the ingredient's display name. A name that is not an optional
/// ingredient of the recipe is ignored, and so are optional recipe
/// references, which a selection line of this kind cannot hold.
///
/// # Errors
///
/// As [`extract_ingredients`] for reading and parsing the recipe.
pub fn optional_selections(
    ctx: &Context,
    recipe: &ScaledRecipe,
    names: &[String],
    confined: bool,
) -> Result<Outcome<Vec<OptionalSelection>>, CoreError> {
    let converter = PARSER.converter();
    let wanted: Vec<String> = names.iter().map(|n| n.trim().to_lowercase()).collect();
    let (parsed, diagnostics) =
        parse_source(ctx.base_path(), &recipe.source, recipe.scale, confined)?;

    let mut accepted = IngredientList::new();
    for entry in parsed.group_ingredients(converter) {
        let ingredient = entry.ingredient;
        let name = ingredient.display_name();
        if ingredient.modifiers().is_optional()
            && ingredient.reference.is_none()
            && ingredient.modifiers().should_be_listed()
            && wanted.contains(&name.trim().to_lowercase())
        {
            accepted.add_ingredient(name.into_owned(), &entry.quantity, converter);
        }
    }

    let mut selections = Vec::new();
    for (name, quantity) in accepted.iter() {
        let components = ordered_components(quantity);
        if components.is_empty() {
            selections.push(OptionalSelection {
                name: name.clone(),
                quantity: None,
            });
        }
        for component in components {
            selections.push(OptionalSelection {
                name: name.clone(),
                quantity: Some(selection_amount(component)),
            });
        }
    }
    Ok(Outcome::with_diagnostics(selections, diagnostics))
}

/// A selection line's amount in Cooklang syntax, written as the iOS and
/// Android apps write one, so a list reads the same whichever wrote it:
/// `1/3-0.5%tsp`, `2%pinch`, `0.3%cup`.
///
/// A number is exact, never rounded for display: see [`stored_number`]. Text
/// is written as the recipe has it.
fn selection_amount(quantity: &Quantity) -> String {
    let value = match quantity.value() {
        Value::Number(n) => Value::Number(stored_number(n.value())),
        Value::Range { start, end } => Value::Range {
            start: stored_number(start.value()),
            end: stored_number(end.value()),
        },
        Value::Text(_) => {
            return match quantity.unit() {
                Some(unit) => format!("{}%{unit}", quantity.value()),
                None => quantity.value().to_string(),
            };
        }
    };
    Quantity::new(value, quantity.unit().map(str::to_string)).to_cooklang()
}

/// A scaled or added-up number as a shopping list stores it, the same as the
/// apps: first without the noise of the arithmetic (rounded to 12 decimals,
/// so `0.1` three times over is `0.3`), then a fraction when its decimal
/// would be long and it is a fraction with a denominator up to 16 (`1/3`,
/// `1 1/3`), else the shortest decimal (`0.5`, and `0.142857142857` for a
/// seventh).
///
/// The apps round in `storedValue` (iOS) and `withoutNoise` (Android), and
/// write through cooklang-rs's bindings, whose `number_from_f64` makes the
/// fraction. This is a copy of both: keep them in step.
fn stored_number(value: f64) -> Number {
    let scaled = value * 1e12;
    let value = if scaled.is_finite() {
        scaled.round() / 1e12
    } else {
        value
    };
    let shortest = format!("{value}");
    let decimals = shortest.split_once('.').map_or(0, |(_, d)| d.len());
    if decimals > 6 {
        if let Some(Number::Fraction {
            whole,
            num,
            den,
            err,
        }) = Number::new_approx(value, 1e-9, 16, u32::MAX - 1)
        {
            if num != 0 && err.abs() <= 1e-9 * value {
                let mut odd = den;
                while odd % 2 == 0 {
                    odd /= 2;
                }
                while odd % 5 == 0 {
                    odd /= 5;
                }
                // A denominator of only 2s and 5s has a short decimal.
                if odd == 1 {
                    return Number::Regular(f64::from(whole) + f64::from(num) / f64::from(den));
                }
                return Number::Fraction {
                    whole,
                    num,
                    den,
                    err: 0.0,
                };
            }
        }
    }
    Number::Regular(value)
}

/// Longest amount of a stored selection line that is read, in bytes.
const MAX_SELECTION_QUANTITY: usize = 200;

/// Add stored selection lines to the optional ingredients of `list`.
///
/// Each amount is used as written — it is already the amount to buy — and
/// several lines for one name add up. A quantity that does not parse is
/// reported and the ingredient is added without one, so the shopper still
/// sees it.
pub fn add_optional_selections(
    list: &mut ShoppingIngredients,
    selections: &[OptionalSelection],
) -> Vec<Diagnostic> {
    let converter = PARSER.converter();
    let mut diagnostics = Vec::new();
    for selection in selections {
        let quantity = match &selection.quantity {
            None => GroupedQuantity::default(),
            Some(quantity) if quantity.len() > MAX_SELECTION_QUANTITY => {
                diagnostics.push(Diagnostic::warning(format!(
                    "Optional ingredient '{}' has an amount that is too long to be one. It is \
                     listed without one",
                    selection.name
                )));
                GroupedQuantity::default()
            }
            Some(quantity) => {
                let line = format!("@x{{{quantity}}}");
                match parse_unscaled(&line, &selection.name, None) {
                    Ok(outcome) => outcome
                        .value
                        .group_ingredients(converter)
                        .into_iter()
                        .next()
                        .map(|entry| entry.quantity)
                        .unwrap_or_default(),
                    Err(_) => {
                        diagnostics.push(Diagnostic::warning(format!(
                            "Optional ingredient '{}' has an amount that is not a Cooklang \
                             quantity: '{quantity}'. It is listed without one",
                            selection.name
                        )));
                        GroupedQuantity::default()
                    }
                }
            }
        };
        list.optional
            .add_ingredient(selection.name.clone(), &quantity, converter);
    }
    diagnostics
}

/// Expand stored `? ./path{n}` optional recipe references at `entry_scale * reference.scale`
/// and add their required ingredients into `list.optional`.
///
/// Each accepted reference is expanded on its own with `include_optional: false`
/// and added into [`ShoppingIngredients::optional`], keeping optional amounts
/// separate from any required amounts of the same ingredient. A missing, unsafe,
/// or unreadable recipe produces a warning [`Diagnostic`] rather than failing
/// the whole shopping list. Once `reads` runs out the rest is left alone; the
/// caller tells with [`ReadBudget::check`].
pub fn add_optional_references(
    ctx: &Context,
    references: &[OptionalReference],
    entry_scale: f64,
    within: Option<&str>,
    confined: bool,
    reads: Option<&ReadBudget>,
    list: &mut ShoppingIngredients,
) -> Vec<Diagnostic> {
    let converter = PARSER.converter();
    let mut diagnostics = Vec::new();
    for reference in references {
        if reads.is_some_and(|reads| reads.check().is_err()) {
            break;
        }
        let rel_path = reference.path.strip_prefix("./").unwrap_or(&reference.path);
        // Reject traversal, rooted, or UNC paths before `cooklang_find` touches the filesystem.
        // Symlink confinement of the resolved `.cook`/`.menu` file is enforced below via `confined`.
        // Hidden names are not part of the collection a request may name either.
        if confined
            && (!find::is_safe_relative_path(rel_path)
                || Utf8Path::new(rel_path)
                    .components()
                    .any(|name| name.as_str().starts_with('.')))
        {
            diagnostics.push(Diagnostic::warning(format!(
                "Optional recipe reference '{}' could not be loaded: outside recipe directory",
                reference.path
            )));
            continue;
        }
        let mut extracted = ShoppingIngredients::default();
        match extract_ingredients(
            ctx,
            &ScaledRecipe::scaled(
                RecipeSource::Path(rel_path.into()),
                entry_scale * reference.scale,
            ),
            &ExtractOptions {
                ignore_references: false,
                included_references: None,
                include_optional: false,
                confined,
                within,
                reads,
            },
            &mut extracted,
        ) {
            Ok(diags) => {
                diagnostics.extend(diags);
                for (name, quantity) in extracted.required.iter() {
                    list.optional
                        .add_ingredient(name.clone(), quantity, converter);
                }
            }
            Err(err) => {
                diagnostics.push(Diagnostic::warning(format!(
                    "Optional recipe reference '{}' could not be loaded: {err}",
                    reference.path
                )));
            }
        }
    }
    diagnostics
}

/// A recipe reference [`add_ingredients`] left to follow: its index in
/// [`Recipe::ingredients`], and whether what it adds is optional.
type PendingReference = (usize, bool);

/// Add `recipe`'s own ingredients to `list`, and return the recipe references
/// it holds for the caller to expand.
///
/// The counterpart of [`IngredientList::add_recipe`] that keeps optional
/// ingredients apart. An optional ingredient is left out unless
/// `include_optional` is set, and then goes to [`ShoppingIngredients::optional`];
/// so does every ingredient when `all_optional` says the whole recipe was
/// reached through an optional reference. An optional reference that is left
/// out is not returned either, so nothing below it is expanded.
///
/// `list_references` puts the references on the list as items named after the
/// recipe, for `--ignore-references`.
///
/// `kept`, when given, narrows the recipe to the ingredients some days of a
/// menu use (see [`ScaledRecipe::days`]): the rest is neither listed nor
/// returned, and a group adds only what its kept members amount to.
fn add_ingredients(
    list: &mut ShoppingIngredients,
    recipe: &Recipe,
    converter: &Converter,
    list_references: bool,
    include_optional: bool,
    all_optional: bool,
    kept: Option<&std::collections::HashSet<usize>>,
) -> Vec<PendingReference> {
    let mut references = Vec::new();
    for entry in recipe.group_ingredients(converter) {
        let (index, ingredient) = (entry.index, entry.ingredient);
        let quantity = match kept {
            None => entry.quantity,
            Some(kept) => match days::kept_quantity(recipe, entry, kept, converter) {
                Some(quantity) => quantity,
                None => continue,
            },
        };
        let optional = all_optional || ingredient.modifiers().is_optional();
        if optional && !include_optional {
            continue;
        }

        if ingredient.reference.is_some() {
            references.push((index, optional));
            if !list_references {
                continue;
            }
        }

        if !ingredient.modifiers().should_be_listed() {
            continue;
        }

        let target = if optional {
            &mut list.optional
        } else {
            &mut list.required
        };
        target.add_ingredient(ingredient.display_name().into_owned(), &quantity, converter);
    }
    references
}

/// How deep a chain of recipe references is followed before the expansion gives
/// up and says so.
///
/// The ancestor chain refuses a reference that leads back on itself, so the
/// recursion is already bounded — but it is bounded at one level per recipe in
/// the collection, and expanding a few thousand of them as native recursion
/// overflows the stack and aborts the process. This is the second bound, and
/// the one that keeps a pathological collection a diagnostic rather than a
/// crash.
///
/// A menu of dinners of sauces of preparations is four. A hundred is not a
/// number of levels anyone reaches by writing recipes, and it leaves an order
/// of magnitude of headroom below where an unoptimised build runs out of stack.
const MAX_REFERENCE_DEPTH: usize = 100;

/// What stays the same for the whole of one expansion — where to look recipes
/// up, and what to accumulate into — so the recursion carries only what
/// actually changes as it goes down.
struct Expansion<'a> {
    base_path: &'a Utf8Path,
    converter: &'a Converter,
    list: &'a mut ShoppingIngredients,
    diagnostics: &'a mut Vec<Diagnostic>,
    /// See [`ExtractOptions::include_optional`].
    include_optional: bool,
    /// See [`ExtractOptions::confined`].
    confined: bool,
    /// See [`ExtractOptions::reads`].
    reads: Option<&'a ReadBudget>,
}

impl Expansion<'_> {
    /// [`find::get_recipe`], or [`find::get_recipe_inside`] when the list is
    /// confined to the recipe directory.
    fn get_recipe(&self, name: &str) -> Result<RecipeEntry, CoreError> {
        if let Some(reads) = self.reads {
            reads.spend()?;
        }
        if self.confined {
            find::get_recipe_inside(self.base_path, name)
        } else {
            find::get_recipe(self.base_path, name)
        }
    }
}

impl Expansion<'_> {
    /// The directory holding the recipe currently being expanded, relative to
    /// the recipe directory — what a `..` in one of its references steps up
    /// from.
    ///
    /// Empty for a recipe sitting at the recipe directory itself. Empty too
    /// when there is no such file to speak of — an unsaved buffer passed as
    /// [`RecipeSource::Content`] — or when its path does not sit under
    /// `base_path` after all, which leaves a `..` nothing to spend and so
    /// refuses it rather than guessing where it meant to land.
    fn reference_dir(&self, ancestors: &[Utf8PathBuf]) -> Utf8PathBuf {
        ancestors
            .last()
            .and_then(|path| path.strip_prefix(self.base_path).ok())
            .and_then(|relative| relative.parent())
            .map(Utf8Path::to_owned)
            .unwrap_or_default()
    }

    /// Expand the recipes `recipe` references into `list`, and the recipes *those*
    /// reference, all the way down.
    ///
    /// `ref_indices` is what [`add_ingredients`] returned for `recipe`: its own
    /// ingredients are already on the list, and the references it skipped are
    /// what is left to follow, each with whether what it adds is optional.
    ///
    /// `scale` is the factor `recipe` was scaled by. A reference that carries no
    /// quantity of its own inherits it, so scaling a menu scales every recipe
    /// underneath it.
    ///
    /// `included` selects which references to follow, and applies to **this level
    /// only** — the web UI's checkboxes name the references of the recipe a shopper
    /// is looking at, and nothing deeper is theirs to name. The recursion passes
    /// `None`.
    ///
    /// `ancestors` is the chain of recipes currently being expanded, innermost
    /// last; see "Cycles" on [`extract_ingredients`] for why it is the chain rather
    /// than everything seen. It is the first of the two things that bound this
    /// recursion: a reference leading back into its own chain is refused, so a
    /// finite collection of recipes is a finite descent however the references
    /// are wired. Its length is also the depth, which is how
    /// [`MAX_REFERENCE_DEPTH`] — the second — is checked.
    fn expand(
        &mut self,
        recipe: &Recipe,
        ref_indices: &[PendingReference],
        scale: f64,
        included: Option<&[String]>,
        ancestors: &[Utf8PathBuf],
    ) -> Result<(), CoreError> {
        // Resolved from the directory of the recipe writing the references, as
        // they are themselves.
        let from = self.reference_dir(ancestors);
        let included: Option<std::collections::HashSet<Utf8PathBuf>> = included.map(|included| {
            included
                .iter()
                .filter_map(|path| find::resolve_reference(&from, path))
                .collect()
        });

        for &(ref_index, optional) in ref_indices {
            let ingredient = &recipe.ingredients[ref_index];
            let Some(reference) = ingredient.reference.as_ref() else {
                continue;
            };

            // The display-style path, matching what the web UI shows.
            let ref_display_path = if reference.components.is_empty() {
                reference.name.clone()
            } else {
                format!("{}/{}", reference.components.join("/"), reference.name)
            };

            // Where the reference points, as a path relative to the recipe
            // directory. `..` is resolved against the directory of the recipe
            // writing it, and a reference that climbs out of the collection —
            // or names a drive on Windows — resolves to nothing. See
            // [`find::resolve_reference`].
            let Some(ref_path) = find::resolve_reference(&from, &ref_display_path) else {
                let mut outside = Diagnostic::warning(format!(
                    "Skipped recipe reference '{ref_display_path}': it points outside the \
                     recipe directory, so it is not a recipe in this collection. Anything \
                     it would have added is not on the list"
                ));
                if let Some(path) = ancestors.last() {
                    outside = outside.at_file(path.clone());
                }
                self.diagnostics.push(outside);
                continue;
            };

            // If the caller specified which references to include, skip others.
            // Both sides are resolved first, so a stored `./sauce`, a stored
            // `sauce` and a reference written `@./sauce{}` are one thing —
            // which is what the old `./`-stripping did, and it goes on holding
            // for the `../sauces/tomato` a stored path now spells resolved.
            if included
                .as_ref()
                .is_some_and(|set| !set.contains(&ref_path))
            {
                tracing::debug!(
                    "Skipping reference '{}' — not in included_references",
                    ref_display_path
                );
                continue;
            }
            let ref_path = ref_path.to_string();

            // `ancestors` holds one recipe per level, so its length is how deep
            // this reference sits. Stop well above anything a real collection
            // reaches but well below where the recursion runs out of stack —
            // see `MAX_REFERENCE_DEPTH`.
            if ancestors.len() >= MAX_REFERENCE_DEPTH {
                let mut stopped = Diagnostic::warning(format!(
                    "Stopped at recipe reference '{ref_path}': references are nested more \
                     than {MAX_REFERENCE_DEPTH} deep here. Anything below it is not on the \
                     list"
                ));
                // Attributed to the recipe holding the reference, so a caller
                // can group or open it rather than reading the file name back
                // out of the message. Not the same choice `cycle_warning`
                // makes — that one names the recipe being referenced, which in
                // a cycle is the interesting end of it. Here the reference is
                // one of many that stop at the same place, and what a reader
                // wants is where the list stopped.
                //
                // `ancestors` cannot be empty here — it is long enough to have
                // hit the limit — but an unattributed warning is a better
                // answer to being wrong about that than a panic.
                if let Some(path) = ancestors.last() {
                    stopped = stopped.at_file(path.clone());
                }
                self.diagnostics.push(stopped);
                continue;
            }

            let ref_entry = self.get_recipe(&ref_path)?;

            if let Some(cycle) = cycle_warning(ancestors, &ref_entry, &ref_path) {
                self.diagnostics.push(cycle);
                continue;
            }
            // The recipe writing this reference, before the chain grows past it.
            let holder = ancestors.last().cloned();
            // Expanding this one, so it is an ancestor of anything inside it.
            let mut ancestors = ancestors.to_vec();
            ancestors.extend(ref_entry.path().cloned());

            // Parse and scale the recipe based on the quantity specification.
            let (ref_recipe, ref_scale) = match ingredient.quantity.as_ref() {
                Some(quantity) => {
                    let target_value = match quantity.value() {
                        Value::Number(num) => num.to_string().parse::<f64>().ok(),
                        _ => None,
                    };
                    let Some(target_value) = target_value else {
                        self.list_unexpanded(
                            ingredient,
                            optional,
                            holder.as_ref(),
                            format!(
                                "Could not scale recipe reference '{ref_path}' to {quantity}: \
                                 the amount is not a number"
                            ),
                            DiagnosticKind::UnscalableReference {
                                reference: ref_path.clone(),
                                amount: quantity.to_string(),
                                cause: UnscalableCause::NotANumber,
                            },
                        );
                        continue;
                    };

                    let (mut ref_recipe, ref_diagnostics) =
                        parse_entry(&ref_entry, &ref_path, None)?;
                    self.diagnostics.extend(ref_diagnostics);

                    tracing::debug!(
                        "Scaling recipe '{}' to target {} {}",
                        ref_path,
                        target_value,
                        quantity.unit().unwrap_or("(no unit)")
                    );
                    // Read before scaling: the servings and yield this is worked
                    // out from are what scaling rewrites.
                    let reached = target_factor(&ref_recipe, target_value, quantity.unit());
                    // `scale_to_target` divides by the same base and does not
                    // check it either: `servings: 0` or `yield: -500%g` is a
                    // `None` here, then an `Ok` scaled by infinity or flipped
                    // into negative amounts there (#699). Refuse it before
                    // that, as unscalable.
                    if let Some(base) = non_positive_base(&ref_recipe, quantity.unit()) {
                        self.list_unexpanded(
                            ingredient,
                            optional,
                            holder.as_ref(),
                            format!(
                                "Could not scale recipe reference '{ref_path}' to {quantity}: \
                                 it declares `{base}`, so there is nothing to scale from"
                            ),
                            DiagnosticKind::UnscalableReference {
                                reference: ref_path.clone(),
                                amount: quantity.to_string(),
                                cause: UnscalableCause::NonPositiveBase { declared: base },
                            },
                        );
                        continue;
                    }
                    let scaled = match (is_servings(quantity.unit()), reached) {
                        // `scale_to_target` would round the servings to a
                        // whole number first (cooklang-rs#133): 2.5 servings
                        // would come out as 3.
                        (true, Some(factor)) => {
                            scale_to_servings(
                                &mut ref_recipe,
                                target_value,
                                factor,
                                self.converter,
                            );
                            Ok(())
                        }
                        _ => ref_recipe.scale_to_target(
                            target_value,
                            quantity.unit(),
                            self.converter,
                        ),
                    };
                    if let Err(e) = scaled {
                        let unit = quantity.unit().unwrap_or_default();
                        self.list_unexpanded(
                            ingredient,
                            optional,
                            holder.as_ref(),
                            format!(
                                "Could not scale recipe reference '{ref_path}' to {quantity}: {}",
                                scale_failure(&e, unit)
                            ),
                            DiagnosticKind::UnscalableReference {
                                reference: ref_path.clone(),
                                amount: quantity.to_string(),
                                cause: unscalable_cause(&e, unit),
                            },
                        );
                        continue;
                    }

                    // The target is absolute, so the caller's factor does not
                    // multiply into it — but the factor it *reached* carries on
                    // down to whatever this recipe references in turn.
                    (ref_recipe, reached.unwrap_or(1.0))
                }
                None => {
                    // No quantity specified, so the caller's scaling applies.
                    let (ref_recipe, ref_diagnostics) =
                        parse_entry(&ref_entry, &ref_path, Some(scale))?;
                    self.diagnostics.extend(ref_diagnostics);
                    (ref_recipe, scale)
                }
            };

            // The referenced recipe's own ingredients, and then the recipes it
            // references in turn — `add_ingredients` hands back the ones it
            // skipped, which is exactly what is left to follow. Everything an
            // optional reference adds is optional too.
            let nested = add_ingredients(
                self.list,
                &ref_recipe,
                self.converter,
                false,
                self.include_optional,
                optional,
                None,
            );
            tracing::debug!("Found {} nested references to process", nested.len());
            self.expand(&ref_recipe, &nested, ref_scale, None, &ancestors)?;
        }

        Ok(())
    }

    /// Put a reference that cannot be scaled on the list as it is written —
    /// `Pâtes fraîches: 300 g`, the item `--ignore-references` would make of it
    /// — and say why its recipe's ingredients are not there instead.
    ///
    /// The spec calls such a reference an error, and it is one: but of the
    /// reference, not of the list. Failing the whole list over it dropped every
    /// other recipe on it (<https://github.com/cooklang/cookcli/issues/682>).
    /// Listing it, rather than skipping it like a cycle, keeps it in front of
    /// whoever reads only the list — the web list does not show warnings — and
    /// what it names is still something to buy or make.
    ///
    /// Nothing below the reference is expanded, so the factor
    /// [`target_factor`] could not work out never reaches anything.
    ///
    /// The warning is attributed to `holder`, the recipe that wrote the
    /// reference, as the depth warning is: whichever side gets fixed, that is
    /// where the reference and its amount are.
    fn list_unexpanded(
        &mut self,
        ingredient: &cooklang::Ingredient,
        optional: bool,
        holder: Option<&Utf8PathBuf>,
        message: String,
        kind: DiagnosticKind,
    ) {
        if ingredient.modifiers().should_be_listed() {
            let mut quantity = GroupedQuantity::empty();
            if let Some(q) = &ingredient.quantity {
                quantity.add(q, self.converter);
            }
            let target = if optional {
                &mut self.list.optional
            } else {
                &mut self.list.required
            };
            target.add_ingredient(
                ingredient.display_name().into_owned(),
                &quantity,
                self.converter,
            );
        }

        let mut warning = Diagnostic::warning(format!(
            "{message}. It is on the list as written, not as the recipe's ingredients"
        ))
        .with_kind(kind);
        if let Some(path) = holder {
            warning = warning.at_file(path.clone());
        }
        self.diagnostics.push(warning);
    }
}

/// Why `cooklang` refused a scaling target, said as what to change.
///
/// `cooklang` reads `yield` only as `number%unit` with no space, and matches
/// its unit to the reference's exactly, so a recipe can look like it declares
/// one and still not. The message says what form it takes rather than leaving
/// the reader with "missing or invalid".
fn scale_failure(error: &cooklang::scale::ScaleError, unit: &str) -> String {
    use cooklang::scale::ScaleError;
    match error {
        ScaleError::InvalidServings => {
            "it has no whole number of servings, such as `servings: 4`".to_string()
        }
        ScaleError::InvalidYield => format!(
            "it has no yield to scale from. Add how much it makes, written number%unit, \
             such as `yield: 500%{unit}`"
        ),
        ScaleError::UnitMismatch { got, .. } => {
            format!("its yield is in {got}, so ask for it in {got}")
        }
    }
}

/// The base a `unit` target scales the recipe from, when the recipe declares
/// it and it is not a positive number: `servings: 0` for a servings target,
/// `yield: 0%unit`, a negative one, or a non-finite spelling Rust's float
/// parse accepts (`nan`, `inf`) for a target in `unit`. A yield in another
/// unit is a unit mismatch, not a base problem. Returned as its written
/// spelling, `servings: 0` / `yield: -500%g`, for the warning.
///
/// `scale_to_target` divides by it and answers `Ok` having scaled by
/// infinity or flipped every amount negative, so the caller lists the
/// reference unexpanded instead.
fn non_positive_base(recipe: &Recipe, unit: Option<&str>) -> Option<String> {
    match unit {
        Some(unit) if is_servings(Some(unit)) => recipe
            .metadata
            .servings()
            .and_then(|servings| servings.as_number())
            .filter(|servings| *servings == 0)
            .map(|servings| format!("servings: {servings}")),
        Some(unit) => recipe
            .metadata
            .get("yield")
            .and_then(|yield_| yield_.as_str())
            .and_then(|yield_| yield_.split_once('%'))
            .filter(|(value, yield_unit)| {
                *yield_unit == unit
                    && value
                        .parse::<f64>()
                        .is_ok_and(|value| !(value.is_finite() && value > 0.0))
            })
            .map(|(value, yield_unit)| format!("yield: {value}%{yield_unit}")),
        None => None,
    }
}

/// [`scale_failure`] as data, for a caller wording the warning itself.
fn unscalable_cause(error: &cooklang::scale::ScaleError, unit: &str) -> UnscalableCause {
    use cooklang::scale::ScaleError;
    match error {
        ScaleError::InvalidServings => UnscalableCause::NoServings,
        ScaleError::InvalidYield => UnscalableCause::NoYield {
            unit: unit.to_string(),
        },
        ScaleError::UnitMismatch { got, .. } => {
            UnscalableCause::YieldInOtherUnit { unit: got.clone() }
        }
    }
}

/// Whether a reference's unit asks for a number of servings, spelled the way
/// [`Recipe::scale_to_target`] recognises it.
fn is_servings(unit: Option<&str>) -> bool {
    matches!(unit, Some("servings") | Some("serving"))
}

/// Scales `recipe` by `factor` to `target` servings, as
/// [`Recipe::scale_to_servings`] does but without first rounding `target` to
/// whole servings, which `cooklang` holds as a `u32` (cooklang-rs#133).
///
/// `factor` is [`target_factor`]'s, so the recipe's own servings are known and
/// not zero. The servings metadata is rewritten to `target`, as
/// `scale_to_servings` rewrites it, keeping a string a string.
fn scale_to_servings(recipe: &mut Recipe, target: f64, factor: f64, converter: &Converter) {
    recipe.scale(factor, converter);
    if let Some(servings) = recipe.metadata.get_mut(StdKey::Servings) {
        *servings = match servings {
            serde_yaml::Value::String(_) => serde_yaml::Value::String(target.to_string()),
            _ if target.fract() == 0.0 && target >= 0.0 => {
                serde_yaml::Value::Number((target as u64).into())
            }
            _ => serde_yaml::Value::Number(target.into()),
        };
    }
}

/// The factor a reference's target scales its recipe by, so that references
/// *inside* the scaled recipe that carry no quantity of their own can inherit
/// it.
///
/// For a servings target, [`scale_to_servings`] applies this factor. For the
/// others [`Recipe::scale_to_target`] applies it without reporting it, so this
/// derives it the same way. Either way it must run first, while the recipe
/// still holds the servings and yield that scaling rewrites.
///
/// `None` when the recipe cannot answer: servings that are not a whole number
/// — `cooklang` holds them as a `u32`, so `1.5` is as unreadable to it as none
/// at all — no yield, or a yield measured in another unit. `scale_to_target`
/// refuses each of those, and the caller then lists the reference as written
/// and expands nothing below it, so nothing here has to, and the caller's
/// `unwrap_or(1.0)` is unreachable.
///
/// With one exception, which is why that fallback is a `1` and not an
/// `expect`: a **non-positive** base, `servings: 0` or `yield: -500%g`.
/// `cooklang` divides by it and scales the recipe by infinity — an `Ok`,
/// not a refusal — so the caller refuses such recipes itself through
/// [`non_positive_base`], and this `None` only reaches the
/// nested-reference factor, where `1` leaves what the recipe references
/// alone.
///
/// Unit names are matched exactly, including case, because that is how
/// `cooklang` matches them — mirroring it is the whole point, and matching
/// more loosely here would answer where `scale_to_target` refuses, which is
/// the one way the fallback could be reached in earnest. The menu feature's
/// `reference_scale_factor`, over in the `cookcli` crate's
/// `util::menu_scale`, does the same conversion case-insensitively and falls
/// back to the raw target rather than to one. The two cannot share an
/// implementation while they disagree about that: this one is a shadow of
/// `cooklang`'s arithmetic and has to match it exactly, and that one is a
/// policy about what a menu author probably meant.
fn target_factor(recipe: &Recipe, target: f64, unit: Option<&str>) -> Option<f64> {
    let base = match unit {
        // No unit at all is already a factor rather than an amount.
        None => return Some(target),
        // The target as asked, half servings included: the factor applied
        // and the factor passed down are both this one.
        Some("servings") | Some("serving") => {
            return match f64::from(recipe.metadata.servings()?.as_number()?) {
                base if base <= 0.0 => None,
                base => Some(target / base),
            }
        }
        Some(unit) => {
            // The one yield spelling `scale_to_yield` accepts: `1000%g`.
            let (value, yield_unit) = recipe.metadata.get("yield")?.as_str()?.split_once('%')?;
            if yield_unit != unit {
                return None;
            }
            value.parse::<f64>().ok()?
        }
    };

    (base.is_finite() && base > 0.0).then_some(target / base)
}

/// The warning to raise if expanding `entry` would lead back up its own chain,
/// or `None` when it is safe to expand.
///
/// `ancestors` is the chain of recipes currently being expanded, innermost
/// last, by resolved file path; `lookup` is how the reference was written, so
/// the message names what the author typed rather than an absolute path they
/// never wrote.
///
/// An entry with no resolved path cannot be compared to anything and is treated
/// as safe. That is not a hole in practice: every entry here came from
/// [`find::get_recipe`], which only finds files.
fn cycle_warning(
    ancestors: &[Utf8PathBuf],
    entry: &RecipeEntry,
    lookup: &str,
) -> Option<Diagnostic> {
    let path = entry.path()?;
    if !ancestors.iter().any(|ancestor| ancestor == path) {
        return None;
    }

    // Name the whole chain: with mutual references the pair is what is wrong,
    // and naming only the end of it leaves the reader to work out the rest.
    let chain = ancestors
        .iter()
        .map(|p| p.file_name().unwrap_or(p.as_str()).to_string())
        .collect::<Vec<_>>()
        .join(" → ");
    let repeated = path.file_name().unwrap_or(path.as_str());

    Some(
        Diagnostic::warning(format!(
            "Skipped circular recipe reference '{lookup}': {chain} → {repeated} leads back to a \
             recipe already being expanded. Its ingredients are counted once"
        ))
        .at_file(path.clone()),
    )
}

/// Parse the recipe a [`ScaledRecipe`] names, from disk or from memory.
///
/// The two arms differ only in where the text comes from. In-memory text is
/// attributed to its caller-supplied `name` — the same rule
/// [`recipe::read`](crate::recipe::read) follows — and carries no file, so
/// [`Diagnostic::location`] has a span but no path for callers to open.
/// Deliberately never touches the filesystem for a [`RecipeSource::Content`]:
/// the whole point is a buffer that has no file yet.
fn parse_source(
    base_path: &Utf8Path,
    source: &RecipeSource,
    scale: f64,
    confined: bool,
) -> Result<(Recipe, Vec<Diagnostic>), CoreError> {
    match source {
        RecipeSource::Path(path) => {
            let entry = if confined {
                find::get_recipe_inside(base_path, path.as_str())?
            } else {
                find::get_recipe(base_path, path.as_str())?
            };
            parse_entry(&entry, path.as_str(), Some(scale))
        }
        RecipeSource::Content { text, name } => {
            let outcome = parse_recipe_at(text, name, scale, None)?;
            Ok((outcome.value, outcome.diagnostics))
        }
    }
}

/// Read and parse a resolved recipe file.
///
/// `scale` of `None` means "leave the quantities alone", which is not the same
/// as `Some(1.0)` — see [`parse_unscaled`].
fn parse_entry(
    entry: &RecipeEntry,
    lookup: &str,
    scale: Option<f64>,
) -> Result<(Recipe, Vec<Diagnostic>), CoreError> {
    let path = entry.path().cloned();
    // Name the file when it is known, so diagnostics point at something the
    // caller can open, and fall back to what was looked up otherwise.
    let display = path
        .clone()
        .unwrap_or_else(|| Utf8PathBuf::from(lookup))
        .to_string();

    let content = entry.content().map_err(|source| CoreError::Io {
        path: Utf8PathBuf::from(&display),
        source: find::entry_error(source),
    })?;

    let outcome = match scale {
        Some(scale) => parse_recipe_at(&content, &display, scale, path.as_deref())?,
        None => parse_unscaled(&content, &display, path.as_deref())?,
    };
    Ok((outcome.value, outcome.diagnostics))
}

#[cfg(test)]
mod tests;
