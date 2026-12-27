//! Template builders shared between the dynamic web server and the static-site
//! renderer. Each function takes plain inputs and produces an Askama template
//! struct ready to render (or be turned into an `axum::Response` by a handler).
//!
//! The builders intentionally avoid any axum / tokio-async types so they can be
//! reused from a non-async context (e.g. `cook build web`).

use crate::util::recipe_info::{
    combined_quantity, ref_info_or_default_inside, reference_factor, RecipeInfo,
};
use crate::web::language::FeatureFlags;
use crate::web::templates::*;
use crate::web::viewer::Viewer;
use anyhow::Result;
use camino::{Utf8Path, Utf8PathBuf};
use cooklang::metadata::CooklangValueExt;
use cooklang_find::MenuItem;
use fluent_templates::Loader;
use unic_langid::LanguageIdentifier;

/// A request a builder refuses, which the server answers with `400` or `404`
/// rather than the `500` of any other failure.
#[derive(Debug)]
pub enum PathError {
    Invalid(String),
    NotFound(String),
}

impl std::fmt::Display for PathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(path) => write!(f, "Invalid path: {path}"),
            Self::NotFound(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for PathError {}

/// Read the canonical source value and its flat dotted-key form consistently
/// for recipes and menus. Keep the name separate so templates can link it.
fn source_metadata<'a>(
    get: impl Fn(&str) -> Option<&'a serde_yaml::Value>,
) -> (Option<String>, Option<String>) {
    let source = get("source").and_then(CooklangValueExt::as_name_and_url);
    let name = source
        .as_ref()
        .and_then(|value| value.name())
        .or_else(|| get("source.name").and_then(|value| value.as_str()))
        .map(str::to_owned);
    let url = source
        .as_ref()
        .and_then(|value| value.url())
        .or_else(|| get("source.url").and_then(|value| value.as_str()))
        .map(str::to_owned);
    (name, url)
}

/// #838: one text rendering for metadata values on both the recipe and the
/// menu page. Numbers are shown plainly (`4.5`), not as the `4 1/2` fraction
/// `format_number` gives for servings: custom pills such as `rating: 4.5`
/// read oddly as fractions, and both pages' standard fields agree with them.
pub(crate) fn value_to_text(value: &serde_yaml::Value) -> Option<String> {
    if let Some(s) = value.as_str() {
        Some(s.to_string())
    } else if let Some(n) = value.as_i64() {
        Some(n.to_string())
    } else if let Some(b) = value.as_bool() {
        Some(b.to_string())
    } else {
        value.as_f64().map(|n| n.to_string())
    }
}

/// Inputs for [`build_recipes_template`].
pub struct RecipesBuildInput<'a> {
    pub base_path: &'a Utf8Path,
    pub url_prefix: &'a str,
    pub sub_path: Option<&'a str>,
    pub lang: LanguageIdentifier,
    pub static_mode: bool,
    pub repo_url: Option<String>,
    pub features: FeatureFlags,
    pub viewer: Viewer,
    /// A directory under `base_path` to leave out of the listing: the output
    /// of `cook build web`, which holds copies of the recipes it renders.
    pub exclude: Option<&'a Utf8Path>,
}

/// Drop every subtree of `tree` that lives inside `dir`.
pub fn prune_subtree(tree: &mut cooklang_find::RecipeTree, dir: &Utf8Path) {
    tree.children
        .retain(|_, child| !child.path.starts_with(dir));
    for child in tree.children.values_mut() {
        prune_subtree(child, dir);
    }
}

/// Drop every node of `tree` that resolves outside `base` once links are
/// followed. The glob walk follows linked folders, so unfiltered listings,
/// feeds and stats would publish the names of files outside the collection
/// — and a linked folder would keep its whole outside subtree (#698).
pub fn prune_outside(tree: &mut cooklang_find::RecipeTree, base: &Utf8Path) {
    tree.children
        .retain(|_, child| crate::util::inside_collection(base, &child.path));
    for child in tree.children.values_mut() {
        prune_outside(child, base);
    }
}

/// The recipe tree of `dir`, a folder a visitor asked for, without anything
/// that resolves outside `base`.
///
/// A folder that is itself outside, through a `Link -> /outside` symlink, is
/// reported as missing rather than listed empty: telling the two apart would
/// let a visitor find out which folders and files exist beyond the link.
pub(crate) fn build_tree_inside(
    base: &Utf8Path,
    dir: &Utf8Path,
) -> Result<cooklang_find::RecipeTree, cooklang_find::tree::TreeError> {
    if !crate::util::inside_collection(base, dir) {
        return Err(cooklang_find::tree::TreeError::DirectoryNotFound(
            dir.to_string(),
        ));
    }
    let mut tree = cooklang_find::build_tree(dir)?;
    prune_outside(&mut tree, base);
    Ok(tree)
}

/// The card of one recipe or menu in a listing: its tags, title image, kind
/// and file timestamps. `path` is the URL path, without the extension.
pub(crate) fn recipe_item(
    base_path: &Utf8Path,
    url_prefix: &str,
    name: &str,
    path: String,
    recipe: &cooklang_find::RecipeEntry,
) -> RecipeItem {
    let image_path = recipe
        .title_image()
        .clone()
        .and_then(|img| get_image_path(base_path, url_prefix, img));

    let (modified_at, created_at) = recipe
        .path()
        .map(|p| {
            let meta = std::fs::metadata(p).ok();
            let modified = meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            let created = meta
                .as_ref()
                .and_then(|m| m.created().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            (modified, created)
        })
        .unwrap_or((None, None));

    let facts = CardFacts::of(recipe.metadata());
    RecipeItem {
        name: name.to_string(),
        path,
        is_directory: false,
        count: None,
        description: None,
        tags: recipe.tags(),
        nutrition_kcal: None,
        nutrition_ring: None,
        image_path,
        is_menu: recipe.is_menu(),
        modified_at,
        created_at,
        folder: None,
        time: facts.time,
        servings: facts.servings,
        difficulty: facts.difficulty,
    }
}

/// `item` with the nutrition its card shows: the donut of a recipe that gives all three macros,
/// otherwise the kcal badge.
pub(crate) fn with_nutrition(
    mut item: RecipeItem,
    recipe: &cooklang_find::RecipeEntry,
    lang: &LanguageIdentifier,
    standard: &crate::util::format::reference::Standard,
) -> RecipeItem {
    item.nutrition_kcal = crate::web::family_renderers::extract_nutrition_kcal(recipe.metadata());
    item.nutrition_ring =
        crate::web::family_renderers::build_list_nutrition(recipe.metadata(), lang, standard);
    item
}

/// What a recipe card says about the recipe besides its name: how long it
/// takes, for how many and how hard it is, as its front matter writes them.
#[derive(Default)]
pub(crate) struct CardFacts {
    pub time: Option<String>,
    pub servings: Option<String>,
    pub difficulty: Option<String>,
}

impl CardFacts {
    pub(crate) fn of(metadata: &cooklang_find::Metadata) -> Self {
        // Keys match whatever their case, as on the recipe page. A `time`
        // split into `prep` and `cook` is not one duration, so it is left out.
        let field = |keys: &[&str]| {
            keys.iter().find_map(|key| {
                metadata
                    .get_path(key)
                    .filter(|v| !v.is_bool())
                    .and_then(value_to_text)
                    .map(|text| text.trim().to_string())
                    .filter(|text| !text.is_empty())
            })
        };
        CardFacts {
            time: field(&["time", "duration", "time required"]),
            servings: field(&["servings", "serves"]),
            difficulty: field(&["difficulty"]),
        }
    }
}

/// Build a [`RecipesTemplate`] for either the root or a subdirectory.
pub fn build_recipes_template(input: RecipesBuildInput<'_>) -> Result<RecipesTemplate> {
    let RecipesBuildInput {
        base_path,
        url_prefix,
        sub_path,
        lang,
        static_mode,
        repo_url,
        features,
        viewer,
        exclude,
    } = input;

    let search_path = if let Some(p) = sub_path {
        // On the server `p` comes straight from the `/directory/{*path}` URL.
        if !crate::util::is_safe_relative_path(p) {
            return Err(PathError::Invalid(p.to_string()).into());
        }
        base_path.join(p)
    } else {
        base_path.to_path_buf()
    };

    // A static site is built by its owner from their own collection and
    // links; the server publishes, so it lists nothing that resolves out.
    let mut tree = if static_mode {
        cooklang_find::build_tree(&search_path)
    } else {
        build_tree_inside(base_path, &search_path)
    }
    .map_err(|e| match e {
        cooklang_find::tree::TreeError::DirectoryNotFound(_)
        | cooklang_find::tree::TreeError::NotADirectory(_) => {
            PathError::NotFound(format!("Failed to build recipe tree: {e}")).into()
        }
        _ => anyhow::anyhow!("Failed to build recipe tree: {e}"),
    })?;
    if let Some(dir) = exclude {
        prune_subtree(&mut tree, dir);
    }

    let mut items = Vec::new();

    for (name, child) in &tree.children {
        let is_dir = !child.children.is_empty();
        let item_path = {
            let url_path = child
                .recipe
                .as_ref()
                .and_then(|recipe| recipe.file_name())
                .map(|f| {
                    f.trim_end_matches(".cook")
                        .trim_end_matches(".menu")
                        .to_string()
                })
                .unwrap_or_else(|| name.to_string());

            match sub_path {
                Some(p) => format!("{p}/{url_path}"),
                None => url_path.to_string(),
            }
        };

        let mut item = match child.recipe {
            Some(ref recipe) => with_nutrition(
                recipe_item(base_path, url_prefix, name, item_path, recipe),
                recipe,
                &lang,
                features.standard(),
            ),
            None => {
                let image_path = if is_dir {
                    folder_picture(&child.path)
                        // A linked picture pointing out of the collection is
                        // not served (#698), so do not show a broken card for it.
                        .filter(|pic| static_mode || crate::util::inside_collection(base_path, pic))
                        .and_then(|pic| get_image_path(base_path, url_prefix, pic.into_string()))
                } else {
                    None
                };
                RecipeItem {
                    name: name.to_string(),
                    path: item_path,
                    is_directory: false,
                    count: None,
                    description: None,
                    tags: Vec::new(),
                    nutrition_kcal: None,
                    nutrition_ring: None,
                    image_path,
                    is_menu: false,
                    modified_at: None,
                    created_at: None,
                    folder: None,
                    time: None,
                    servings: None,
                    difficulty: None,
                }
            }
        };
        if is_dir {
            item.is_directory = true;
            item.count = count_recipes_tree(child);
        }
        items.push(item);
    }

    items.sort_by(|a, b| match (a.is_directory, b.is_directory) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => natural_cmp(&a.name, &b.name),
    });

    let todays_menu = if sub_path.is_none() {
        // The date search follows links; on the server a menu it finds
        // outside the collection must not be linked from the front page.
        crate::web::menus::find_todays_menu(base_path, exclude).filter(|menu| {
            static_mode
                || crate::util::inside_collection(base_path, &base_path.join(&menu.menu_path))
        })
    } else {
        None
    };

    let breadcrumbs = if let Some(p) = sub_path {
        p.split('/')
            .scan(String::new(), |acc, segment| {
                if !acc.is_empty() {
                    acc.push('/');
                }
                acc.push_str(segment);
                Some(Breadcrumb {
                    name: segment.to_string(),
                    path: acc.clone(),
                })
            })
            .collect()
    } else {
        vec![]
    };

    let current_name = if let Some(p) = sub_path {
        p.split('/').next_back().unwrap_or("Recipes").to_string()
    } else {
        crate::web::i18n::LOCALES.lookup(&lang, "recipes-title")
    };

    let new_recipe_url = match sub_path {
        Some(p) => format!("{url_prefix}/new?filename={}%2F", urlencoding::encode(p)),
        None => format!("{url_prefix}/new"),
    };
    let new_menu_url = match sub_path {
        Some(p) => format!(
            "{url_prefix}/new?kind=menu&filename={}%2F",
            urlencoding::encode(p)
        ),
        None => format!("{url_prefix}/new?kind=menu"),
    };
    let new_plan_url = match sub_path {
        Some(p) => format!(
            "{url_prefix}/new?kind=plan&filename={}%2F",
            urlencoding::encode(p)
        ),
        None => format!("{url_prefix}/new?kind=plan"),
    };

    // The pick happens on the server (`/random`), so a static site has no
    // button; neither does a folder with nothing but menus in it.
    let random_recipe_url =
        (!static_mode && !cook_recipe_paths(&tree).is_empty()).then(|| match sub_path {
            Some(p) => format!("{url_prefix}/random/{}", crate::util::encode_url_path(p)),
            None => format!("{url_prefix}/random"),
        });

    Ok(RecipesTemplate {
        active: "recipes".to_string(),
        current_name,
        breadcrumbs,
        items,
        todays_menu,
        new_recipe_url,
        new_menu_url,
        new_plan_url,
        random_recipe_url,
        tr: Tr::new(lang),
        prefix: url_prefix.to_string(),
        static_mode,
        repo_url,
        features,
        viewer,
    })
}

/// One chunk of a name for natural sorting: a run of digits compared by
/// value, or a run of anything else compared as lowercase text.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum NaturalChunk {
    Number(u128),
    Text(String),
}

/// Split a name into digit runs and non-digit runs, lowercased, so that
/// "Recipe 9" sorts before "Recipe 10" and case does not split otherwise
/// equal names. This folds case and digits like the client-side
/// `Intl.Collator` with `{ numeric: true, sensitivity: 'base' }` in
/// `templates/recipes.html`, but not accents: non-ASCII letters keep code
/// point order, so "Äpfel" sorts after "zucchini". The client therefore
/// leaves the served order alone on the default sort and only re-sorts
/// when the user picks another field or direction.
fn natural_key(name: &str) -> Vec<NaturalChunk> {
    let mut chunks = Vec::new();
    let mut text = String::new();
    let mut digits = String::new();

    let flush_text = |text: &mut String, chunks: &mut Vec<NaturalChunk>| {
        if !text.is_empty() {
            chunks.push(NaturalChunk::Text(std::mem::take(text)));
        }
    };
    let flush_digits = |digits: &mut String, chunks: &mut Vec<NaturalChunk>| {
        if !digits.is_empty() {
            // Cap absurdly long digit runs instead of panicking on overflow.
            let value = digits.parse::<u128>().unwrap_or(u128::MAX);
            digits.clear();
            chunks.push(NaturalChunk::Number(value));
        }
    };

    for c in name.chars() {
        if c.is_ascii_digit() {
            flush_text(&mut text, &mut chunks);
            digits.push(c);
        } else {
            flush_digits(&mut digits, &mut chunks);
            text.extend(c.to_lowercase());
        }
    }
    flush_text(&mut text, &mut chunks);
    flush_digits(&mut digits, &mut chunks);
    chunks
}

/// Case-insensitive natural ordering. Ties (names that differ only in case
/// or leading zeros) fall back to byte order so the sort stays deterministic.
pub(crate) fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    natural_key(a).cmp(&natural_key(b)).then_with(|| a.cmp(b))
}

/// Inputs for [`build_recipe_template`].
pub struct RecipeBuildInput<'a> {
    pub base_path: &'a Utf8Path,
    pub url_prefix: &'a str,
    pub recipe_path: &'a str,
    pub aisle_path: Option<&'a Utf8PathBuf>,
    pub scale: f64,
    /// `?servings=`: wins over `scale` on a recipe that declares servings,
    /// ignored everywhere else (menus, recipes without servings).
    pub servings: Option<f64>,
    pub lang: LanguageIdentifier,
    pub static_mode: bool,
    pub repo_url: Option<String>,
    pub features: FeatureFlags,
    pub viewer: Viewer,
}

/// Output of [`build_recipe_template`] — either a regular recipe or a menu.
pub enum RecipeBuildOutput {
    Recipe(Box<RecipeTemplate>),
    Menu(Box<MenuTemplate>),
}

/// Converts a timer's quantity to a whole number of seconds, if its unit is a
/// recognized time unit. Returns `None` for ranges, text values, or units this
/// simple lookup doesn't recognize.
fn timer_duration_seconds(quantity: &cooklang::quantity::Quantity) -> Option<i64> {
    let cooklang::Value::Number(n) = quantity.value() else {
        return None;
    };
    let multiplier = match quantity.unit()?.to_lowercase().as_str() {
        "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
        "m" | "min" | "mins" | "minute" | "minutes" => 60.0,
        "h" | "hr" | "hrs" | "hour" | "hours" => 3600.0,
        _ => return None,
    };
    Some((n.value() * multiplier).round() as i64)
}

/// A reference as the page links it: resolved against `recipe_dir`, the
/// directory of the recipe writing it — the rule `resolve_scales` and the
/// shopping list apply as well. `None` when it points out of the collection,
/// so a `@../outside/x{}` links nowhere and is never looked up: looking it up
/// is what would read outside the recipe directory.
fn reference_link_path(
    recipe_dir: &Utf8Path,
    reference: &cooklang::model::RecipeReference,
) -> Option<String> {
    // For web URLs - always use forward slash
    let authored = if reference.components.is_empty() {
        reference.name.clone()
    } else {
        format!("{}/{}", reference.components.join("/"), reference.name)
    };
    cookcli_core::resolve_reference(recipe_dir, &authored).map(|p| p.to_string())
}

/// The factor a recipe or menu page applies, and its servings stepper.
///
/// A recipe that declares a whole, non-zero number of `servings` gets the
/// stepper, which counts servings: `?servings=` sets them and wins over
/// `?scale=`; without it the multiplier from `?scale=` still applies, shown as
/// the servings it gives, so existing `?scale=` links keep their meaning.
/// Anything else — no `servings`, text such as `4-6`, a fraction (cooklang
/// only reads `u32`), or `0` — keeps the plain multiplier and returns no
/// stepper.
///
/// Any positive `?servings=` is taken as is, like `?scale=`: the stepper's
/// half-a-serving floor is for what people type, while a menu can link to 0.4
/// of a 4-serving recipe.
fn resolve_servings(
    base: Option<u32>,
    servings: Option<f64>,
    scale: f64,
) -> (f64, Option<ServingsScale>) {
    let Some(base) = base.filter(|&n| n > 0) else {
        return (scale, None);
    };
    let base_f = f64::from(base);
    let (scale, chosen) = match servings.filter(|s| s.is_finite() && *s > 0.0) {
        Some(s) => (s / base_f, s),
        None => (scale, base_f * scale),
    };
    // Rounded for display only (`0.1 * 6` is 0.6000000000000001); the factor
    // above is the exact one.
    let chosen = (chosen * 100.0).round() / 100.0;
    (scale, Some(ServingsScale { base, chosen }))
}

/// Build the page of one metadata family of a recipe (`nutrition`), laid out in full. `Ok(None)`
/// when the recipe has no such family, or is a menu, or the family has no page of its own.
pub fn build_family_page(
    input: RecipeBuildInput<'_>,
    family: &str,
) -> Result<Option<FamilyPageTemplate>> {
    let RecipeBuildInput {
        base_path,
        url_prefix,
        recipe_path,
        scale,
        servings,
        lang,
        static_mode,
        repo_url,
        features,
        viewer,
        ..
    } = input;

    if !crate::util::is_safe_relative_path(recipe_path) {
        return Err(PathError::Invalid(format!("Invalid path: {recipe_path}")).into());
    }
    let recipe_path_buf = Utf8PathBuf::from(recipe_path);
    let not_found = || {
        PathError::NotFound(format!(
            "Recipe not found: {recipe_path}: {}",
            cooklang_find::fetcher::FetchError::InvalidPath(recipe_path_buf.clone())
        ))
    };
    // The same rules as the recipe's own page: a folder, a missing file or a link out of the
    // collection answers as a missing file (#698, #915).
    let entry = match cooklang_find::get_recipe(vec![base_path], recipe_path_buf.as_path()) {
        Ok(entry) => entry,
        Err(cooklang_find::fetcher::FetchError::InvalidPath(_)) => return Err(not_found().into()),
        Err(_) if !static_mode && !names_own_file(base_path, &recipe_path_buf) => {
            return Err(not_found().into());
        }
        Err(e) => return Err(anyhow::anyhow!("Recipe not found: {recipe_path}: {e}")),
    };
    if !static_mode
        && entry
            .path()
            .is_some_and(|file| !crate::util::inside_collection(base_path, file))
    {
        return Err(not_found().into());
    }
    if entry.is_menu() {
        return Ok(None);
    }

    let recipe = crate::util::parse_unscaled_recipe_from_entry(&entry)
        .map_err(|e| anyhow::anyhow!("Failed to parse recipe: {e}"))?;
    let (scale, servings) = resolve_servings(
        recipe.metadata.servings().and_then(|s| s.as_number()),
        servings,
        scale,
    );
    let nutrition_servings = servings.as_ref().map(|s| (f64::from(s.base), s.chosen));
    let Some(panel) = crate::web::family_renderers::build_family_page(
        recipe.metadata.map_filtered(),
        family,
        &crate::web::family_renderers::PanelContext {
            lang: &lang,
            servings: nutrition_servings,
            weight: recipe.metadata.get("weight"),
            standard: features.standard(),
            essential: features.nutrition_essential,
        },
    ) else {
        return Ok(None);
    };

    let recipe_name = recipe
        .metadata
        .get("title")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            recipe_path
                .split('/')
                .next_back()
                .unwrap_or(recipe_path)
                .replace(".cook", "")
        });
    Ok(Some(FamilyPageTemplate {
        active: "recipes".to_string(),
        recipe_name,
        recipe_path: recipe_path.to_string(),
        breadcrumbs: recipe_path
            .split('/')
            .map(|s| s.trim_end_matches(".cook").to_string())
            .collect(),
        query: crate::web::templates::page_query(servings.as_ref(), scale),
        panel,
        tr: Tr::new(lang),
        prefix: url_prefix.to_string(),
        static_mode,
        repo_url,
        features,
        viewer,
    }))
}

/// Whether the file `get_recipe` picks for `name` is a regular file inside the
/// collection.
fn names_own_file(base: &Utf8Path, name: &Utf8Path) -> bool {
    let named = base.join(name);
    let file = if name.extension().is_some() {
        Some(named)
    } else {
        ["cook", "menu"]
            .map(|ext| Utf8PathBuf::from(format!("{named}.{ext}")))
            .into_iter()
            .find(|file| file.exists())
    };
    file.is_some_and(|file| file.is_file() && crate::util::inside_collection(base, &file))
}

/// Build a [`RecipeTemplate`] or [`MenuTemplate`] for the given recipe path.
pub fn build_recipe_template(input: RecipeBuildInput<'_>) -> Result<RecipeBuildOutput> {
    let RecipeBuildInput {
        base_path,
        url_prefix,
        recipe_path,
        aisle_path,
        scale,
        servings,
        lang,
        static_mode,
        repo_url,
        features,
        viewer,
    } = input;

    // On the server `recipe_path` comes straight from the `/recipe/{*path}` URL.
    if !crate::util::is_safe_relative_path(recipe_path) {
        return Err(PathError::Invalid(recipe_path.to_string()).into());
    }

    let recipe_path_buf = Utf8PathBuf::from(recipe_path);
    // Recipe references step up from the directory of the file writing them,
    // the rule `resolve_scales` and the shopping list apply as well.
    let recipe_dir = recipe_path_buf
        .parent()
        .map(Utf8Path::to_owned)
        .unwrap_or_default();
    tracing::info!(
        "Looking for recipe at path: {}, extension: {:?}",
        recipe_path,
        recipe_path_buf.extension()
    );

    let not_found = || {
        PathError::NotFound(format!(
            "Recipe not found: {recipe_path}: {}",
            cooklang_find::fetcher::FetchError::InvalidPath(recipe_path_buf.clone())
        ))
    };

    let entry = match cooklang_find::get_recipe(vec![base_path], recipe_path_buf.as_path()) {
        Ok(entry) => entry,
        Err(cooklang_find::fetcher::FetchError::InvalidPath(_)) => return Err(not_found().into()),
        // A folder, or a file outside the collection that cannot be read, fails
        // before the check below and has to answer like a missing recipe too.
        Err(_) if !static_mode && !names_own_file(base_path, &recipe_path_buf) => {
            return Err(not_found().into());
        }
        Err(e) => return Err(anyhow::anyhow!("Recipe not found: {recipe_path}: {e}")),
    };

    // `get_recipe` follows links, so `Link/Secret.cook` through a
    // `Link -> /outside` symlink is a hit and the page would serve the file
    // it points to (#698). `cook build` keeps following them: there the
    // collection and the links are the user's own. The page answers exactly
    // as it does for a missing file, so the link reveals nothing.
    if !static_mode
        && entry
            .path()
            .is_some_and(|file| !crate::util::inside_collection(base_path, file))
    {
        return Err(not_found().into());
    }

    let actual_path = entry.path();
    tracing::info!(
        "Recipe path: {}, actual_path: {:?}, is_menu: {}",
        recipe_path,
        actual_path,
        entry.is_menu()
    );

    if entry.is_menu() {
        let template = build_menu_template_inner(
            recipe_path.to_string(),
            scale,
            servings,
            entry,
            base_path,
            url_prefix,
            lang,
            static_mode,
            repo_url,
            features,
            viewer,
        )?;
        return Ok(RecipeBuildOutput::Menu(Box::new(template)));
    }

    let mut recipe = crate::util::parse_unscaled_recipe_from_entry(&entry)
        .map_err(|e| anyhow::anyhow!("Failed to parse recipe: {e}"))?;
    let (scale, servings) = resolve_servings(
        recipe.metadata.servings().and_then(|s| s.as_number()),
        servings,
        scale,
    );
    recipe.scale(scale, crate::util::PARSER.converter());

    // A referenced recipe opens at the size this one asks for, worked out from
    // the reference's quantity — scaled above along with everything else —
    // against its servings or yield, read from disk once per recipe. A static
    // site has no scaling, so its links stay plain, as a menu's do.
    let mut ref_info_cache: std::collections::HashMap<String, RecipeInfo> =
        std::collections::HashMap::new();
    let mut link_query = |path: &str, quantity: Option<&cooklang::quantity::Quantity>| {
        if static_mode {
            return String::new();
        }
        let info = ref_info_cache
            .entry(path.to_string())
            .or_insert_with(|| ref_info_or_default_inside(base_path, path, path));
        reference_query(
            reference_factor(quantity, scale, info),
            info.default_servings,
        )
    };

    // Load aisle config for cooking mode ingredient sorting
    let aisle_content = if let Some(path) = aisle_path {
        match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) => {
                tracing::warn!("Failed to read aisle file from {:?}: {}", path, e);
                String::new()
            }
        }
    } else {
        String::new()
    };
    let aisle = cooklang::aisle::parse_lenient(&aisle_content)
        .into_output()
        .unwrap_or_default();

    let tags = entry.tags();

    // Get the image path if available
    let image_path = entry
        .title_image()
        .clone()
        .and_then(|img_path| get_image_path(base_path, url_prefix, img_path));

    let mut ingredients = Vec::new();
    let mut cookware = Vec::new();
    let mut sections = Vec::new();

    // Group ingredients by display name and merge quantities. Optional and
    // required uses of one ingredient stay two entries, so the required amount
    // is what the recipe cannot do without.
    let mut grouped_ingredients: std::collections::HashMap<
        (String, bool),
        (
            cooklang::quantity::GroupedQuantity,
            Vec<&cooklang::model::Ingredient>,
        ),
    > = std::collections::HashMap::new();

    for entry in recipe.group_ingredients(crate::util::PARSER.converter()) {
        let ingredient = entry.ingredient;
        let display_name = ingredient.display_name().to_string();
        let optional = ingredient.modifiers().is_optional();

        grouped_ingredients
            .entry((display_name, optional))
            .and_modify(|(merged_qty, igrs)| {
                merged_qty.merge(&entry.quantity, crate::util::PARSER.converter());
                igrs.push(ingredient);
            })
            .or_insert_with(|| (entry.quantity.clone(), vec![ingredient]));
    }

    // Sort by name for consistent display
    let mut sorted_ingredients: Vec<_> = grouped_ingredients.into_iter().collect();
    sorted_ingredients.sort_by(|a, b| a.0.cmp(&b.0));

    for ((display_name, optional), (quantity, ingredient_list)) in sorted_ingredients {
        // Use the first ingredient's data for reference path and notes
        let first_ingredient = ingredient_list[0];
        let reference_path = first_ingredient
            .reference
            .as_ref()
            .and_then(|r| reference_link_path(&recipe_dir, r));

        let reference_query = reference_path
            .as_deref()
            .map(|path| link_query(path, combined_quantity(&ingredient_list).as_ref()))
            .unwrap_or_default();

        // Combine notes from all ingredients
        let combined_note = if ingredient_list.len() > 1 {
            let notes: Vec<_> = ingredient_list
                .iter()
                .filter_map(|i| i.note.as_ref())
                .collect();
            if notes.is_empty() {
                None
            } else {
                Some(
                    notes
                        .iter()
                        .map(|n| n.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                )
            }
        } else {
            first_ingredient.note.clone()
        };

        // Format the merged quantity - show all quantities comma-separated
        let (formatted_quantity, formatted_unit) = if quantity.is_empty() {
            (None, None)
        } else {
            let quantities: Vec<_> = crate::util::format::quantity::ordered_components(&quantity)
                .into_iter()
                .map(|q| {
                    let qty_str =
                        crate::util::format::number::format_quantity_value(q).unwrap_or_default();
                    let unit_str = q.unit().as_ref().map(|u| u.to_string()).unwrap_or_default();
                    if unit_str.is_empty() {
                        qty_str
                    } else {
                        format!("{} {}", qty_str, unit_str)
                    }
                })
                .collect();
            (Some(quantities.join(", ")), None)
        };

        ingredients.push(IngredientData {
            name: display_name,
            quantity: formatted_quantity,
            unit: formatted_unit,
            note: combined_note,
            reference_path,
            reference_query,
            optional,
        });
    }

    for item in &recipe.group_cookware(crate::util::PARSER.converter()) {
        cookware.push(CookwareData {
            name: item.cookware.name.to_string(),
            note: item.cookware.note.clone(),
            optional: item.cookware.modifiers().is_optional(),
        });
    }

    let mut total_steps = 0;
    for (section_index, section) in recipe.sections.iter().enumerate() {
        let mut section_items = Vec::new();
        let mut section_ingredient_indices = std::collections::HashSet::new();
        let mut cooking_mode_ingredient_indices: Vec<usize> = Vec::new();
        let mut step_count = 0;

        for content in &section.content {
            use cooklang::Content;
            match content {
                Content::Step(step) => {
                    let mut step_items = Vec::new();
                    let mut step_ingredients = Vec::new();

                    for item in &step.items {
                        use crate::web::templates::{StepIngredient, StepItem};
                        use cooklang::Item;

                        match item {
                            Item::Text { value } => {
                                let parts: Vec<&str> = value.split('\n').collect();
                                for (i, part) in parts.iter().enumerate() {
                                    if i > 0 {
                                        step_items.push(StepItem::LineBreak);
                                    }
                                    if !part.is_empty() {
                                        step_items.push(StepItem::Text(part.to_string()));
                                    }
                                }
                            }
                            Item::Ingredient { index } => {
                                section_ingredient_indices.insert(*index);
                                cooking_mode_ingredient_indices.push(*index);
                                if let Some(ing) = recipe.ingredients.get(*index) {
                                    let reference_path = ing
                                        .reference
                                        .as_ref()
                                        .and_then(|r| reference_link_path(&recipe_dir, r));

                                    let reference_query = reference_path
                                        .as_deref()
                                        .map(|path| link_query(path, ing.quantity.as_ref()))
                                        .unwrap_or_default();
                                    step_items.push(StepItem::Ingredient {
                                        name: ing.name.to_string(),
                                        reference_path,
                                        reference_query,
                                    });

                                    // Also add to step ingredients list
                                    step_ingredients.push(StepIngredient {
                                        name: ing.name.to_string(),
                                        quantity: ing.quantity.as_ref().and_then(|q| {
                                            crate::util::format::number::format_quantity_value(q)
                                        }),
                                        unit: ing
                                            .quantity
                                            .as_ref()
                                            .and_then(|q| q.unit().as_ref().map(|u| u.to_string())),
                                        note: ing.note.clone(),
                                        optional: ing.modifiers().is_optional(),
                                    });
                                }
                            }
                            Item::Cookware { index } => {
                                if let Some(cw) = recipe.cookware.get(*index) {
                                    step_items.push(StepItem::Cookware {
                                        name: cw.name.to_string(),
                                        note: cw.note.clone(),
                                    });
                                }
                            }
                            Item::Timer { index } => {
                                if let Some(timer) = recipe.timers.get(*index) {
                                    let mut timer_text = String::new();
                                    let mut seconds = None;

                                    // Add timer quantity and unit
                                    if let Some(quantity) = &timer.quantity {
                                        if let Some(formatted) =
                                            crate::util::format::number::format_quantity_value(
                                                quantity,
                                            )
                                        {
                                            timer_text.push_str(&formatted);
                                        }
                                        if let Some(unit) = quantity.unit() {
                                            if !timer_text.is_empty() {
                                                timer_text.push(' ');
                                            }
                                            timer_text.push_str(unit);
                                        }
                                        seconds = timer_duration_seconds(quantity);
                                    }

                                    // If no duration info, just show "timer"
                                    if timer_text.is_empty() {
                                        timer_text = "timer".to_string();
                                    }

                                    step_items.push(StepItem::Timer {
                                        display: timer_text,
                                        seconds,
                                    });
                                }
                            }
                            Item::InlineQuantity { index } => {
                                if let Some(q) = recipe.inline_quantities.get(*index) {
                                    let mut qty =
                                        crate::util::format::number::format_quantity_value(q)
                                            .unwrap_or_default();
                                    if let Some(unit) = q.unit() {
                                        if !qty.is_empty() {
                                            qty.push_str(&format!(" {unit}"));
                                        } else {
                                            qty = unit.to_string();
                                        }
                                    }
                                    step_items.push(StepItem::Quantity(qty));
                                }
                            }
                        }
                    }

                    let section_image_path =
                        step_image(&entry, section_index + 1, step_count + 1, total_steps)
                            .and_then(|img_path| {
                                get_image_path(base_path, url_prefix, img_path.to_string())
                            });

                    section_items.push(RecipeSectionItem::Step(StepData {
                        number: step_count + 1,
                        items: step_items,
                        ingredients: step_ingredients,
                        image_path: section_image_path,
                    }));
                    step_count += 1;
                }
                Content::Text(text) => {
                    // Skip list bullet items
                    if text.trim() != "-" {
                        section_items.push(RecipeSectionItem::Note(text.trim().to_string()));
                    }
                }
            }
        }

        // Only add sections that have items (steps or notes)
        if !section_items.is_empty() {
            use crate::web::templates::RecipeSection;

            // Collect and group ingredients used in this section
            let mut section_grouped_ingredients: std::collections::HashMap<
                (String, bool),
                (
                    cooklang::quantity::GroupedQuantity,
                    Vec<&cooklang::model::Ingredient>,
                ),
            > = std::collections::HashMap::new();

            for idx in section_ingredient_indices {
                if let Some(ingredient) = recipe.ingredients.get(idx) {
                    let display_name = ingredient.display_name().to_string();
                    let optional = ingredient.modifiers().is_optional();
                    let qty = if let Some(q) = &ingredient.quantity {
                        let mut grouped_qty = cooklang::quantity::GroupedQuantity::empty();
                        grouped_qty.add(q, crate::util::PARSER.converter());
                        grouped_qty
                    } else {
                        cooklang::quantity::GroupedQuantity::empty()
                    };

                    section_grouped_ingredients
                        .entry((display_name, optional))
                        .and_modify(|(merged_qty, igrs)| {
                            if let Some(q) = &ingredient.quantity {
                                merged_qty.add(q, crate::util::PARSER.converter());
                            }
                            igrs.push(ingredient);
                        })
                        .or_insert_with(|| (qty, vec![ingredient]));
                }
            }

            // Sort section ingredients by name
            let mut sorted_section_ingredients: Vec<_> =
                section_grouped_ingredients.into_iter().collect();
            sorted_section_ingredients.sort_by(|a, b| a.0.cmp(&b.0));

            let mut section_ingredients = Vec::new();
            for ((display_name, optional), (quantity, ingredient_list)) in
                sorted_section_ingredients
            {
                let first_ingredient = ingredient_list[0];
                let reference_path = first_ingredient
                    .reference
                    .as_ref()
                    .and_then(|r| reference_link_path(&recipe_dir, r));

                let reference_query = reference_path
                    .as_deref()
                    .map(|path| link_query(path, combined_quantity(&ingredient_list).as_ref()))
                    .unwrap_or_default();

                // Combine notes from all ingredients in the section
                let combined_note = if ingredient_list.len() > 1 {
                    let notes: Vec<_> = ingredient_list
                        .iter()
                        .filter_map(|i| i.note.as_ref())
                        .collect();
                    if notes.is_empty() {
                        None
                    } else {
                        Some(
                            notes
                                .iter()
                                .map(|n| n.as_str())
                                .collect::<Vec<_>>()
                                .join(", "),
                        )
                    }
                } else {
                    first_ingredient.note.clone()
                };

                // Format the merged quantity
                let (formatted_quantity, formatted_unit) = if quantity.is_empty() {
                    (None, None)
                } else {
                    let quantities: Vec<_> =
                        crate::util::format::quantity::ordered_components(&quantity)
                            .into_iter()
                            .map(|q| {
                                let qty_str = crate::util::format::number::format_quantity_value(q)
                                    .unwrap_or_default();
                                let unit_str =
                                    q.unit().as_ref().map(|u| u.to_string()).unwrap_or_default();
                                if unit_str.is_empty() {
                                    qty_str
                                } else {
                                    format!("{} {}", qty_str, unit_str)
                                }
                            })
                            .collect();
                    (Some(quantities.join(", ")), None)
                };

                section_ingredients.push(IngredientData {
                    name: display_name,
                    quantity: formatted_quantity,
                    unit: formatted_unit,
                    note: combined_note,
                    reference_path,
                    reference_query,
                    optional,
                });
            }

            // Build uncombined ingredients for cooking mode, sorted by aisle order
            let mut cooking_mode_ingredients_with_key: Vec<(
                Option<(usize, usize)>,
                IngredientData,
            )> = Vec::new();
            for idx in &cooking_mode_ingredient_indices {
                if let Some(ingredient) = recipe.ingredients.get(*idx) {
                    if !ingredient.modifiers().should_be_listed() {
                        continue;
                    }
                    let sort_key = aisle.ingredient_sort_key(&ingredient.name);

                    let (formatted_quantity, formatted_unit) = if let Some(q) = &ingredient.quantity
                    {
                        let qty_str = crate::util::format::number::format_quantity_value(q);
                        let unit_str = q.unit().as_ref().map(|u| u.to_string());
                        (qty_str, unit_str)
                    } else {
                        (None, None)
                    };

                    cooking_mode_ingredients_with_key.push((
                        sort_key,
                        IngredientData {
                            name: ingredient.name.to_string(),
                            quantity: formatted_quantity,
                            unit: formatted_unit,
                            note: ingredient.note.clone(),
                            reference_path: None,
                            reference_query: String::new(),
                            optional: ingredient.modifiers().is_optional(),
                        },
                    ));
                }
            }

            // Sort: aisle items first (by category_index, ingredient_index), then uncategorized at end
            cooking_mode_ingredients_with_key.sort_by(|a, b| match (&a.0, &b.0) {
                (Some(ka), Some(kb)) => ka.cmp(kb),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => a.1.name.cmp(&b.1.name),
            });

            let cooking_mode_ingredients: Vec<IngredientData> = cooking_mode_ingredients_with_key
                .into_iter()
                .map(|(_, data)| data)
                .collect();

            sections.push(RecipeSection {
                number: section_index + 1,
                name: section.name.clone(),
                items: section_items.clone(),
                step_offset: total_steps,
                ingredients: section_ingredients,
                cooking_mode_ingredients,
            });
            total_steps += step_count;
        }
    }

    let breadcrumbs: Vec<String> = recipe_path
        .split('/')
        .map(|s| s.trim_end_matches(".cook").to_string())
        .collect();

    let metadata = if recipe.metadata.map.is_empty() {
        None
    } else {
        // Get standard metadata fields (handle string, number and boolean types)
        let get_field = |key: &str| -> Option<String> {
            recipe
                .metadata
                .get(key)
                .filter(|v| !v.is_bool())
                .and_then(value_to_text)
        };

        // The servings the nutrition was written for and the ones shown, when
        // the recipe declares a whole number of servings.
        let nutrition_servings = servings.as_ref().map(|s| (f64::from(s.base), s.chosen));
        let panels = crate::web::family_renderers::build_family_panels(
            recipe.metadata.map_filtered(),
            &crate::web::family_renderers::PanelContext {
                lang: &lang,
                servings: nutrition_servings,
                weight: recipe.metadata.get("weight"),
                standard: features.standard(),
                essential: features.nutrition_essential,
            },
        );
        // The weight feeds the nutrition page's per-100 g column; as a pill of its own it only
        // adds noise there. A nutrition that is a list or a text has no such column, and
        // then the weight is shown.
        let weight_is_used = panels.iter().any(|panel| match panel {
            FamilyPanel::Link(link) => link.uses_weight,
            FamilyPanel::Nutrition(panel) => panel.has_100g,
            _ => false,
        });

        let mut custom_metadata = Vec::new();
        for (key, value) in recipe.metadata.map_filtered() {
            if let Some(key_str) = key.as_str() {
                if key_str.starts_with("source.") || key_str.starts_with("time.")
                    // aliases `get_field` reads that cooklang's `StdKey` does not know
                    || matches!(key_str, "preptime" | "cooktime")
                {
                    continue;
                }
                if key_str == "weight" && weight_is_used {
                    continue;
                }
                // A key prefixed with "." is hidden from the recipe page.
                if key_str.starts_with('.') {
                    continue;
                }

                // #838: numbers and booleans get the same pill as text
                if let Some(val_str) = value_to_text(value) {
                    custom_metadata.push((key_str.to_string(), val_str));
                }
            }
        }

        let (source, source_url) = source_metadata(|key| recipe.metadata.get(key));

        Some(RecipeMetadata {
            // The stepper's value rather than the metadata: `scale` rounds
            // `servings` to a whole number, so half of a 4-serving recipe
            // would read 1.
            servings: servings
                .as_ref()
                .map(|s| s.chosen.to_string())
                .or_else(|| get_field("servings")),
            time: get_field("time"),
            difficulty: get_field("difficulty"),
            course: get_field("course"),
            prep_time: get_field("prep time")
                .or_else(|| get_field("prep_time"))
                .or_else(|| get_field("preptime"))
                .or_else(|| get_field("time.prep")),
            cook_time: get_field("cook time")
                .or_else(|| get_field("cook_time"))
                .or_else(|| get_field("cooktime"))
                .or_else(|| get_field("time.cook")),
            cuisine: get_field("cuisine"),
            diet: get_field("diet"),
            author: get_field("author").or_else(|| get_field("source.author")),
            description: get_field("description"),
            source,
            source_url,
            custom: custom_metadata,
            panels,
        })
    };

    // Use title from metadata if available, otherwise use filename
    let recipe_name = recipe
        .metadata
        .get("title")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            recipe_path
                .split('/')
                .next_back()
                .unwrap_or(recipe_path)
                .replace(".cook", "")
        });

    let template = RecipeTemplate {
        active: "recipes".to_string(),
        recipe: RecipeData {
            name: recipe_name,
            metadata,
        },
        recipe_path: recipe_path.to_string(),
        breadcrumbs,
        scale,
        servings,
        tags,
        ingredients,
        cookware,
        sections,
        image_path,
        tr: Tr::new(lang),
        prefix: url_prefix.to_string(),
        static_mode,
        repo_url,
        features,
        viewer,
    };

    Ok(RecipeBuildOutput::Recipe(Box::new(template)))
}

#[allow(clippy::too_many_arguments)]
fn build_menu_template_inner(
    path: String,
    scale: f64,
    servings: Option<f64>,
    entry: cooklang_find::RecipeEntry,
    base_path: &Utf8Path,
    url_prefix: &str,
    lang: LanguageIdentifier,
    static_mode: bool,
    repo_url: Option<String>,
    features: FeatureFlags,
    viewer: Viewer,
) -> Result<MenuTemplate> {
    let menu_path = Utf8Path::new(&path);
    // The menu's own `servings` decide the scale when the stepper counts
    // servings; the references' factors are then resolved at that scale.
    let menu_servings = |menu: &cooklang_find::Menu| {
        menu.metadata.get("servings").and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
                .and_then(|n| u32::try_from(n).ok())
        })
    };
    let mut menu = crate::util::menu::parse_menu(&entry, menu_path, base_path)
        .map_err(|e| anyhow::anyhow!("Failed to parse menu: {e}"))?;
    // The planner needs the meals a plan names but has not filled yet.
    if let Ok(content) = entry.content() {
        crate::util::menu::keep_empty_meals(&mut menu, &content);
    }
    let (scale, servings) = resolve_servings(menu_servings(&menu), servings, scale);
    menu.resolve_scales(&[base_path], scale);

    // Referenced recipes are read from disk for their default `servings`.
    // Menus repeat references, so memoise per build.
    let mut ref_info_cache: std::collections::HashMap<String, RecipeInfo> =
        std::collections::HashMap::new();

    // Get the image path if available
    let image_path = entry
        .title_image()
        .clone()
        .and_then(|img_path| get_image_path(base_path, url_prefix, img_path));

    let breadcrumbs: Vec<String> = path.split('/').map(|s| s.to_string()).collect();

    // Parse sections and content
    let mut sections = Vec::new();

    for section in &menu.sections {
        let mut lines: Vec<Vec<MenuSectionItem>> = Vec::new();

        for meal in &section.meals {
            // The page shows a meal header as the line it was written as.
            if let Some(meal_type) = &meal.meal_type {
                let header = match &meal.time {
                    Some(time) => format!("{meal_type} ({time}):"),
                    None => format!("{meal_type}:"),
                };
                lines.push(vec![MenuSectionItem::Text(header)]);
            }

            let mut line = Vec::new();
            for item in &meal.items {
                match item {
                    MenuItem::RecipeReference {
                        path,
                        scale: factor,
                        ..
                    } => {
                        let factor = factor.unwrap_or(1.0);
                        let info = ref_info_cache.entry(path.clone()).or_insert_with(|| {
                            // A reference out of the recipe directory is
                            // not looked up: there is nothing inside to
                            // find, and the lookup is what would reach
                            // outside.
                            if crate::util::menu::is_outside_reference(path) {
                                RecipeInfo::default()
                            } else {
                                ref_info_or_default_inside(base_path, path, path)
                            }
                        });

                        // Display-only: a x1 badge on every unscaled reference
                        // would be pure noise, so suppress it. The number
                        // shown, when shown, is the same one the API reports.
                        // A recipe with servings is linked by its servings, as
                        // its page counts them.
                        let scaled = factor != 1.0;
                        line.push(MenuSectionItem::RecipeReference {
                            name: path.clone(),
                            scale: scaled.then_some(factor),
                            servings: info
                                .default_servings
                                .filter(|&n| n > 0 && scaled)
                                .map(|n| f64::from(n) * factor),
                            menu: info.is_menu,
                        });
                    }
                    MenuItem::Ingredient {
                        name,
                        quantity,
                        unit,
                    } => {
                        let (quantity, unit) = crate::util::menu::scaled_quantity(
                            quantity.as_deref(),
                            unit.as_deref(),
                            scale,
                        );
                        line.push(MenuSectionItem::Ingredient {
                            name: name.clone(),
                            quantity,
                            unit,
                        });
                    }
                    MenuItem::Text { text } => line.push(MenuSectionItem::Text(text.clone())),
                    MenuItem::LineBreak => lines.push(std::mem::take(&mut line)),
                    // `--` comments are for the author, not the page.
                    _ => {}
                }
            }
            if !line.is_empty() {
                lines.push(line);
            }
        }

        // Convert `>` note lines (`> ...`) before meal-heading / empty checks,
        // matching how `cook recipe` handles Cooklang `>` notes while keeping
        // `--` author comments hidden and `>>` metadata untouched.
        for line in &mut lines {
            if let [MenuSectionItem::Text(text)] = line.as_slice() {
                if let Some(rest) = text.trim_start().strip_prefix('>') {
                    if !rest.starts_with('>') {
                        let note = rest.trim();
                        if note.is_empty() {
                            line.clear();
                        } else {
                            *line = vec![MenuSectionItem::Note(note.to_string())];
                        }
                    }
                }
            }
        }

        // Filter out empty lines (empty notes or whitespace-only text)
        lines.retain(|line| {
            !line.is_empty()
                && !line
                    .iter()
                    .all(|item| matches!(item, MenuSectionItem::Text(t) if t.trim().is_empty()))
        });

        // An empty dated section is still a day of a plan; it is dropped
        // below if the menu is not one.
        let dated = section
            .name
            .as_deref()
            .and_then(crate::web::plan::section_date)
            .is_some();
        if !lines.is_empty() || dated {
            sections.push(MenuSection {
                name: section.name.clone(),
                lines,
            });
        }
    }

    // Get metadata
    let metadata = if menu.metadata == cooklang_find::Metadata::default() {
        None
    } else {
        let get_field = |key: &str| -> Option<String> {
            menu.metadata
                .get(key)
                .filter(|v| !v.is_bool())
                .and_then(value_to_text)
        };

        // `Metadata` keeps its entries in a `HashMap` and offers no iterator,
        // so custom fields come from its serialised form, sorted by key to
        // keep the page stable from one load to the next.
        let raw = serde_yaml::to_value(&menu.metadata).unwrap_or_default();
        let mut custom_metadata: Vec<(String, String)> = raw
            .as_mapping()
            .into_iter()
            .flatten()
            .filter_map(|(key, value)| {
                let key = key.as_str()?;
                // A key prefixed with "." is hidden from the page, a menu's as a recipe's.
                if key.parse::<cooklang::metadata::StdKey>().is_ok()
                    || key.starts_with("source.")
                    || key.starts_with('.')
                {
                    return None;
                }
                // #838: numbers and booleans get the same pill as text,
                // via the same helper as the recipe page.
                value_to_text(value).map(|text| (key.to_string(), text))
            })
            .collect();
        custom_metadata.sort();

        let (source, source_url) = source_metadata(|key| menu.metadata.get(key));
        // Menus expose their metadata as a plain map without YAML values, so
        // the family panels (e.g. nutrition) are recipe-only for now.
        let panels = Vec::new();

        Some(RecipeMetadata {
            // As on the recipe page: `scale` rounds `servings` to a whole number.
            servings: servings
                .as_ref()
                .map(|s| s.chosen.to_string())
                .or_else(|| get_field("servings")),
            time: get_field("time"),
            difficulty: get_field("difficulty"),
            course: get_field("course"),
            prep_time: get_field("prep time")
                .or_else(|| get_field("prep_time"))
                .or_else(|| get_field("preptime")),
            cook_time: get_field("cook time")
                .or_else(|| get_field("cook_time"))
                .or_else(|| get_field("cooktime")),
            cuisine: get_field("cuisine"),
            diet: get_field("diet"),
            author: get_field("author").or_else(|| get_field("source.author")),
            description: get_field("description"),
            source,
            source_url,
            custom: custom_metadata,
            panels,
        })
    };

    let menu_name = menu.name.clone();

    // Sections on two days or more are laid out as a calendar.
    let plan = crate::web::plan::build_plan_view(&sections, &lang);
    if plan.is_none() {
        sections.retain(|section| !section.lines.is_empty());
    }

    Ok(MenuTemplate {
        active: "recipes".to_string(),
        name: menu_name,
        recipe_path: path,
        breadcrumbs,
        scale,
        servings,
        metadata,
        sections,
        plan,
        image_path,
        tr: Tr::new(lang),
        prefix: url_prefix.to_string(),
        static_mode,
        repo_url,
        features,
        viewer,
    })
}

/// Paths of every `.cook` recipe in `tree` and below it, menus left out.
pub fn cook_recipe_paths(tree: &cooklang_find::RecipeTree) -> Vec<&Utf8Path> {
    let mut paths = Vec::new();
    let mut stack = vec![tree];
    while let Some(node) = stack.pop() {
        if let Some(path) = node
            .recipe
            .as_ref()
            .filter(|recipe| !recipe.is_menu())
            .and_then(|recipe| recipe.path())
        {
            paths.push(path.as_path());
        }
        stack.extend(node.children.values());
    }
    paths
}

fn count_recipes_tree(tree: &cooklang_find::RecipeTree) -> Option<usize> {
    let mut count = 0;

    for child in tree.children.values() {
        if !child.children.is_empty() {
            count += count_recipes_tree(child).unwrap_or(0);
        } else {
            count += 1;
        }
    }

    Some(count)
}

/// The picture to show on the card of the folder at `dir`, if it has one.
///
/// cooklang-find finds the folder's pictures as the Cooklang conventions
/// define them: `folder` plus jpg, jpeg, png, webp or heic, name and extension
/// in any ASCII case (Windows Media Player writes `Folder.jpg`), best first,
/// with the file's own spelling, which a case-sensitive file system needs to
/// serve it. Browsers don't show HEIC, so it is skipped and the next picture
/// is used, as the conventions allow.
fn folder_picture(dir: &Utf8Path) -> Option<Utf8PathBuf> {
    cooklang_find::folder_pictures(dir)
        .into_iter()
        .find(|path| {
            path.extension()
                .is_some_and(|ext| !ext.eq_ignore_ascii_case("heic"))
        })
}

/// The URL a recipe's title or step picture is served at.
///
/// An `http(s)` address from the metadata is passed through. A file becomes
/// `{prefix}/api/static/` followed by its path from the recipe directory,
/// **each segment percent-encoded**. The path is built from folder and file
/// names someone else may have chosen — a shared or synced collection, a
/// cloned repository — so it can hold anything a name can: `"` and `'`, which
/// end an attribute; `#` and `?`, which cut the URL short; `%`, which the
/// server would decode. Encoded, it is inert wherever it lands, and those
/// pictures load at all (#548).
pub(crate) fn get_image_path(
    base_path: &Utf8Path,
    prefix: &str,
    img_path: String,
) -> Option<String> {
    tracing::debug!("Recipe image path from entry: {}", img_path);
    // If it's a URL, use it directly
    if img_path.starts_with("http://") || img_path.starts_with("https://") {
        Some(img_path)
    } else {
        // For file paths, we need to make them relative to the base path and accessible via /api/static
        let img_path = camino::Utf8Path::new(&img_path);

        // Try to strip the base_path prefix to get a relative path
        if let Ok(relative) = img_path.strip_prefix(base_path) {
            let result = static_url(prefix, relative);
            tracing::debug!("Image path relative to base: {}", result);
            Some(result)
        } else if !img_path.is_absolute() {
            Some(static_url(prefix, img_path))
        } else {
            img_path
                .file_name()
                .map(|name| static_url(prefix, Utf8Path::new(name)))
        }
    }
}

/// The picture file shown for step `step` of section `section`, both
/// one-based, with `steps_before` steps in the sections ahead of it.
///
/// Step pictures come in two naming conventions (#374): `Recipe.S.N.ext`
/// (section S, step N within it — what the iOS app writes) and `Recipe.G.ext`
/// (step G counted across every section). The section-specific one wins.
/// `section` counts every section of the parsed recipe, empty ones included.
pub(crate) fn step_image(
    entry: &cooklang_find::RecipeEntry,
    section: usize,
    step: usize,
    steps_before: usize,
) -> Option<&String> {
    let images = entry.step_images();
    images
        .get(section, step)
        .or_else(|| images.get(0, steps_before + step))
}

/// `{prefix}/api/static/` and `relative`, one percent-encoded segment per
/// path component. Joined with `/` whatever the platform's separator is, so a
/// Windows path makes a working URL too.
fn static_url(prefix: &str, relative: &Utf8Path) -> String {
    let segments: Vec<_> = relative
        .components()
        .map(|component| urlencoding::encode(component.as_str()))
        .collect();
    format!("{prefix}/api/static/{}", segments.join("/"))
}

#[cfg(test)]
mod folder_picture_tests {
    use super::folder_picture;
    use camino::Utf8PathBuf;

    fn dir() -> (tempfile::TempDir, Utf8PathBuf) {
        let tmp = tempfile::TempDir::new().unwrap();
        let path = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
        (tmp, path)
    }

    #[test]
    fn a_folder_without_a_picture_has_none() {
        let (_tmp, dir) = dir();
        std::fs::write(dir.join("Soup.jpg"), b"").unwrap();
        assert_eq!(folder_picture(&dir), None);
    }

    #[test]
    fn folder_jpg_is_the_folders_picture() {
        let (_tmp, dir) = dir();
        std::fs::write(dir.join("folder.jpg"), b"").unwrap();
        assert_eq!(folder_picture(&dir), Some(dir.join("folder.jpg")));
    }

    #[test]
    fn jpg_wins_over_the_other_extensions() {
        let (_tmp, dir) = dir();
        std::fs::write(dir.join("folder.png"), b"").unwrap();
        std::fs::write(dir.join("folder.jpg"), b"").unwrap();
        assert_eq!(folder_picture(&dir), Some(dir.join("folder.jpg")));
    }

    #[test]
    fn the_name_matches_in_any_case() {
        let (_tmp, dir) = dir();
        std::fs::write(dir.join("Folder.JPG"), b"").unwrap();
        assert_eq!(folder_picture(&dir), Some(dir.join("Folder.JPG")));
    }

    #[test]
    fn the_order_holds_whatever_the_case() {
        let (_tmp, dir) = dir();
        std::fs::write(dir.join("FOLDER.PNG"), b"").unwrap();
        std::fs::write(dir.join("Folder.jpeg"), b"").unwrap();
        assert_eq!(folder_picture(&dir), Some(dir.join("Folder.jpeg")));
    }

    #[test]
    fn a_hidden_file_is_not_a_folder_picture() {
        let (_tmp, dir) = dir();
        std::fs::write(dir.join(".folder.jpg"), b"").unwrap();
        assert_eq!(folder_picture(&dir), None);
    }

    #[test]
    fn heic_is_skipped_for_the_next_picture() {
        let (_tmp, dir) = dir();
        std::fs::write(dir.join("folder.heic"), b"").unwrap();
        assert_eq!(folder_picture(&dir), None);
        std::fs::write(dir.join("Folder.WEBP"), b"").unwrap();
        assert_eq!(folder_picture(&dir), Some(dir.join("Folder.WEBP")));
    }

    #[test]
    fn a_directory_named_like_a_picture_is_not_one() {
        let (_tmp, dir) = dir();
        std::fs::create_dir(dir.join("folder.jpg")).unwrap();
        std::fs::write(dir.join("folder.webp"), b"").unwrap();
        assert_eq!(folder_picture(&dir), Some(dir.join("folder.webp")));
    }
}

#[cfg(test)]
mod image_path_tests {
    use super::get_image_path;
    use camino::Utf8Path;

    fn url(base: &str, prefix: &str, image: &str) -> Option<String> {
        get_image_path(Utf8Path::new(base), prefix, image.to_string())
    }

    /// The folder name from #548: unencoded, its `"` ended the `src`
    /// attribute cooking mode wrote and the rest became an event handler.
    #[test]
    fn a_quote_in_a_folder_name_cannot_leave_the_url() {
        let image = "/recipes/x\" onerror=\"alert(1)\" y=\"/Pancakes.1.jpg";
        let url = url("/recipes", "", image).unwrap();
        assert_eq!(
            url,
            "/api/static/x%22%20onerror%3D%22alert%281%29%22%20y%3D%22/Pancakes.1.jpg"
        );
        assert!(!url.contains(['"', '\'', '<', '>', ' ']), "{url}");
    }

    #[test]
    fn every_segment_is_encoded_and_slashes_are_kept() {
        assert_eq!(
            url("/recipes", "", "/recipes/Breakfast/Easy Pancakes.jpg").as_deref(),
            Some("/api/static/Breakfast/Easy%20Pancakes.jpg")
        );
        // `#`, `?` and `%` used to cut the URL short or be decoded by the
        // server, so these pictures never loaded.
        assert_eq!(
            url("/recipes", "/cook", "/recipes/50% #1?/Tart's.png").as_deref(),
            Some("/cook/api/static/50%25%20%231%3F/Tart%27s.png")
        );
    }

    #[test]
    fn relative_paths_are_encoded_too() {
        assert_eq!(
            url("/recipes", "", "Sub Dir/a b.jpg").as_deref(),
            Some("/api/static/Sub%20Dir/a%20b.jpg")
        );
    }

    /// Unix only: without a drive letter the path is not absolute on Windows.
    #[cfg(unix)]
    #[test]
    fn a_picture_outside_the_directory_is_encoded_by_name() {
        assert_eq!(
            url("/recipes", "", "/elsewhere/a \"b\".jpg").as_deref(),
            Some("/api/static/a%20%22b%22.jpg")
        );
    }

    #[test]
    fn web_addresses_are_passed_through() {
        let address = "https://example.com/a b.jpg?x=1#y";
        assert_eq!(url("/recipes", "", address).as_deref(), Some(address));
    }
}

#[cfg(test)]
mod natural_sort_tests {
    use super::{natural_cmp, natural_key};
    use std::cmp::Ordering;

    #[test]
    fn non_ascii_letters_keep_code_point_order() {
        // Accents are not folded: this pins the documented divergence from
        // the browser collator so a change here is deliberate.
        assert_eq!(natural_cmp("zucchini", "Äpfel"), Ordering::Less);
        // Case still folds for non-ASCII letters.
        assert_eq!(natural_key("äpfel"), natural_key("Äpfel"));
    }

    #[test]
    fn case_insensitive() {
        assert_eq!(natural_cmp("apple pie", "Banana bread"), Ordering::Less);
        assert_eq!(natural_cmp("Banana bread", "apple pie"), Ordering::Greater);
    }

    #[test]
    fn digit_runs_compare_numerically() {
        assert_eq!(natural_cmp("Recipe 9", "Recipe 10"), Ordering::Less);
        assert_eq!(natural_cmp("Recipe 10", "Recipe 9"), Ordering::Greater);
        assert_eq!(natural_cmp("Recipe 10", "Recipe 10"), Ordering::Equal);
    }

    #[test]
    fn case_only_differences_are_stable_ties() {
        // Equal under the natural key; byte order breaks the tie so the
        // result is deterministic across runs.
        assert_eq!(natural_cmp("a", "A"), Ordering::Greater);
        assert_eq!(natural_cmp("A", "a"), Ordering::Less);
        assert_eq!(natural_cmp("a", "a"), Ordering::Equal);
    }

    #[test]
    fn sorts_like_the_client_collator() {
        let mut names = vec![
            "Recipe 10",
            "banana bread",
            "Recipe 9",
            "Apple pie",
            "recipe 2",
        ];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            names,
            vec![
                "Apple pie",
                "banana bread",
                "recipe 2",
                "Recipe 9",
                "Recipe 10"
            ]
        );
    }

    #[test]
    fn directories_come_before_recipes() {
        struct Item {
            name: &'static str,
            is_directory: bool,
        }
        let mut items = [
            Item {
                name: "zucchini",
                is_directory: false,
            },
            Item {
                name: "Soups",
                is_directory: true,
            },
            Item {
                name: "Apple pie",
                is_directory: false,
            },
            Item {
                name: "breakfast",
                is_directory: true,
            },
        ];
        items.sort_by(|a, b| match (a.is_directory, b.is_directory) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            _ => natural_cmp(a.name, b.name),
        });
        let order: Vec<_> = items.iter().map(|i| i.name).collect();
        assert_eq!(order, vec!["breakfast", "Soups", "Apple pie", "zucchini"]);
    }
}

#[cfg(test)]
mod servings_tests {
    use super::*;
    use askama::Template;

    const SERVES_FOUR: &str = "---\nservings: 4\n---\n\nAdd @flour{200%g}.\n";
    const NO_SERVINGS: &str = "Add @flour{200%g}.\n";

    /// The recipe page for `recipe`, as `/recipe/Soup?scale=..&servings=..`.
    fn page(recipe: &str, scale: f64, servings: Option<f64>) -> Box<RecipeTemplate> {
        let dir = tempfile::TempDir::new().unwrap();
        let base = Utf8Path::from_path(dir.path()).unwrap();
        std::fs::write(base.join("Soup.cook"), recipe).unwrap();
        let output = build_recipe_template(RecipeBuildInput {
            base_path: base,
            url_prefix: "",
            recipe_path: "Soup",
            aisle_path: None,
            scale,
            servings,
            lang: "en-US".parse().unwrap(),
            static_mode: false,
            repo_url: None,
            features: FeatureFlags::default(),
            viewer: Viewer::default(),
        })
        .unwrap();
        match output {
            RecipeBuildOutput::Recipe(template) => template,
            RecipeBuildOutput::Menu(_) => panic!("Soup.cook is not a menu"),
        }
    }

    fn stepper(template: &RecipeTemplate) -> Option<(u32, f64)> {
        template.servings.as_ref().map(|s| (s.base, s.chosen))
    }

    #[test]
    fn a_recipe_with_servings_starts_at_its_own_servings() {
        let template = page(SERVES_FOUR, 1.0, None);
        assert_eq!(stepper(&template), Some((4, 4.0)));
        assert_eq!(template.scale, 1.0);

        let html = template.render().unwrap();
        assert!(html.contains(r#"id="servings""#), "{html}");
        assert!(html.contains(r#"value="4""#));
        assert!(html.contains(r#"data-base-servings="4""#));
        assert!(!html.contains(r#"id="scale""#));
        assert!(html.contains("👥 4 servings"));
    }

    /// #838: custom metadata whose value YAML reads as a number or a boolean
    /// used to be dropped from the page, while `cook recipe` printed it.
    #[test]
    fn custom_metadata_pills_cover_numbers_and_booleans() {
        let template = page(
            "---\ntitle: Test\nrating: 4\ntested: true\nprecision: 4.5\nrated: 4/5\n---\n\nMix @flour{200%g}.\n",
            1.0,
            None,
        );
        let custom = &template.recipe.metadata.as_ref().unwrap().custom;
        let get = |k: &str| {
            custom
                .iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(get("rating").as_deref(), Some("4"));
        assert_eq!(get("tested").as_deref(), Some("true"));
        assert_eq!(get("precision").as_deref(), Some("4.5")); // plain number, not a fraction
        assert_eq!(get("rated").as_deref(), Some("4/5"));

        let html = template.render().unwrap();
        assert!(html.contains("rating: 4"), "{html}");
        assert!(html.contains("tested: true"), "{html}");
    }

    /// #838: boolean values must stay out of the standard fields on the
    /// recipe page (only custom metadata pills may show them).
    #[test]
    fn booleans_stay_out_of_the_recipe_page_standard_fields() {
        let template = page(
            "---\nservings: true\nauthor: false\ntime: false\ntested: true\n---\n\nMix @flour{200%g}.\n",
            1.0,
            None,
        );
        let metadata = template.recipe.metadata.as_ref().unwrap();
        assert_eq!(metadata.servings, None);
        assert_eq!(metadata.author, None);
        assert_eq!(metadata.time, None);
        assert_eq!(metadata.custom, [("tested".into(), "true".into())]);
    }

    /// #838: boolean values must stay out of the standard fields on the
    /// menu page.
    #[test]
    fn booleans_stay_out_of_the_menu_page_standard_fields() {
        let (template, _) = menu_html(
            "servings: true\nauthor: false\ntime: false\ntested: true\n",
            1.0,
            None,
        );
        let metadata = template.metadata.as_ref().unwrap();
        assert_eq!(metadata.servings, None);
        assert_eq!(metadata.author, None);
        assert_eq!(metadata.time, None);
        assert_eq!(metadata.custom, [("tested".into(), "true".into())]);
    }

    /// #838: boolean values must stay out of the card facts.
    #[test]
    fn booleans_stay_out_of_the_card_facts() {
        let dir = tempfile::TempDir::new().unwrap();
        let base = Utf8Path::from_path(dir.path()).unwrap();
        std::fs::write(
            base.join("Soup.cook"),
            "---\nservings: true\ntime: false\ndifficulty: true\n---\n\nMix @flour{200%g}.\n",
        )
        .unwrap();
        let entry = cooklang_find::get_recipe(vec![base], Utf8Path::new("Soup")).unwrap();
        let facts = CardFacts::of(entry.metadata());
        assert_eq!(facts.servings, None);
        assert_eq!(facts.time, None);
        assert_eq!(facts.difficulty, None);
    }

    #[test]
    fn servings_set_the_factor() {
        let template = page(SERVES_FOUR, 1.0, Some(6.0));
        assert_eq!(template.scale, 1.5);
        assert_eq!(stepper(&template), Some((4, 6.0)));

        let html = template.render().unwrap();
        assert!(html.contains("300"), "200 g x 1.5: {html}");
        assert!(html.contains("👥 6 servings"));
        assert!(html.contains("6 servings</div>"), "print header");
    }

    #[test]
    fn half_a_serving_and_no_ceiling() {
        let half = page(SERVES_FOUR, 1.0, Some(0.5));
        assert_eq!(half.scale, 0.125);
        // `scale` rounds the metadata to a whole serving; the pill must not.
        assert!(half.render().unwrap().contains("👥 0.5 servings"));

        assert_eq!(page(SERVES_FOUR, 1.0, Some(1000.0)).scale, 250.0);
    }

    /// Scaled away from its own servings, the page says what the recipe was
    /// written for, since times and pan sizes do not always scale, and links
    /// back to it.
    #[test]
    fn a_scaled_recipe_says_what_it_was_written_for() {
        let html = page(SERVES_FOUR, 1.0, None).render().unwrap();
        assert!(!html.contains("metadata-original-servings"), "unscaled");

        let html = page(SERVES_FOUR, 1.0, Some(6.0)).render().unwrap();
        assert!(html.contains("📖 Written for 4 servings"), "{html}");
        assert!(html.contains(r#"<a href="/recipe/Soup""#));

        let one = "---\nservings: 1\n---\n\nAdd @flour{200%g}.\n";
        let html = page(one, 2.0, None).render().unwrap();
        assert!(html.contains("📖 Written for 1 serving<"));

        let html = page(NO_SERVINGS, 2.0, None).render().unwrap();
        assert!(!html.contains("metadata-original-servings"), "no servings");
    }

    /// Without servings to count, a scaled recipe gives the same reminder as
    /// a factor of the original, whether or not it has any metadata.
    #[test]
    fn a_recipe_scaled_by_the_multiplier_says_so() {
        let html = page(NO_SERVINGS, 1.0, None).render().unwrap();
        assert!(!html.contains("metadata-original"), "unscaled");

        // No metadata at all: the badge gets a row of its own.
        let html = page(NO_SERVINGS, 1.5, None).render().unwrap();
        assert!(html.contains("📖 ×1.5 of the original recipe"), "{html}");
        assert!(html.contains(r#"<a href="/recipe/Soup""#));

        let titled = "---\ntitle: Soup\n---\n\nAdd @flour{200%g}.\n";
        let html = page(titled, 0.333333, None).render().unwrap();
        assert_eq!(html.matches("📖 ×0.333 of the original recipe").count(), 1);

        // A recipe with servings says what it was written for instead.
        let html = page(SERVES_FOUR, 1.5, None).render().unwrap();
        assert!(!html.contains("metadata-original-scale"));
        assert!(html.contains("metadata-original-servings"));
    }

    /// The half-a-serving floor is the stepper's; a menu can link below it.
    #[test]
    fn servings_below_the_stepper_floor_are_taken_as_is() {
        let template = page(SERVES_FOUR, 1.0, Some(0.4));
        assert_eq!(template.scale, 0.1);
        assert_eq!(stepper(&template), Some((4, 0.4)));
        assert!(template.render().unwrap().contains(r#"min="0.4""#));
    }

    #[test]
    fn servings_win_over_scale() {
        assert_eq!(page(SERVES_FOUR, 3.0, Some(2.0)).scale, 0.5);
    }

    /// Menu links and bookmarks carry `?scale=`: same factor, shown as servings.
    #[test]
    fn scale_links_keep_their_factor() {
        let template = page(SERVES_FOUR, 1.5, None);
        assert_eq!(template.scale, 1.5);
        assert_eq!(stepper(&template), Some((4, 6.0)));

        let odd = page("---\nservings: 6\n---\n\nAdd @flour{200%g}.\n", 0.1, None);
        assert_eq!(odd.scale, 0.1);
        assert_eq!(stepper(&odd), Some((6, 0.6)), "rounded for display");
    }

    #[test]
    fn unusable_servings_fall_back_to_scale() {
        for servings in [0.0, -2.0, f64::NAN, f64::INFINITY] {
            let template = page(SERVES_FOUR, 2.0, Some(servings));
            assert_eq!(template.scale, 2.0, "?servings={servings}");
            assert_eq!(stepper(&template), Some((4, 8.0)));
        }
    }

    #[test]
    fn a_recipe_without_servings_keeps_the_multiplier() {
        let template = page(NO_SERVINGS, 2.0, Some(6.0));
        assert_eq!(template.scale, 2.0, "?servings= is ignored");
        assert!(template.servings.is_none());

        let html = template.render().unwrap();
        assert!(html.contains(r#"id="scale""#));
        assert!(html.contains(r#"max="200""#));
        assert!(!html.contains(r#"id="servings""#));
    }

    #[test]
    fn servings_that_are_not_a_whole_number_keep_the_multiplier() {
        for servings in ["4-6", "1.5", "0"] {
            let recipe = format!("---\nservings: {servings}\n---\n\nAdd @flour{{200%g}}.\n");
            let template = page(&recipe, 2.0, Some(6.0));
            assert_eq!(template.scale, 2.0, "servings: {servings}");
            assert!(template.servings.is_none(), "servings: {servings}");
        }
    }

    fn render_menu(
        menu_content: &str,
        scale: f64,
        servings: Option<f64>,
    ) -> (MenuTemplate, String) {
        let dir = tempfile::TempDir::new().unwrap();
        let base = Utf8Path::from_path(dir.path()).unwrap();
        std::fs::write(base.join("Soup.cook"), SERVES_FOUR).unwrap();
        std::fs::write(base.join("Toast.cook"), NO_SERVINGS).unwrap();
        std::fs::write(base.join("Week.menu"), menu_content).unwrap();
        let output = build_recipe_template(RecipeBuildInput {
            base_path: base,
            url_prefix: "",
            recipe_path: "Week.menu",
            aisle_path: None,
            scale,
            servings,
            lang: "en-US".parse().unwrap(),
            static_mode: false,
            repo_url: None,
            features: FeatureFlags::default(),
            viewer: Viewer::default(),
        })
        .unwrap();
        let RecipeBuildOutput::Menu(template) = output else {
            panic!("Week.menu is a menu");
        };
        let html = template.render().unwrap();
        (*template, html)
    }

    /// `Week.menu` serves 2 and references `Soup` (serves 4) and `Toast` (no
    /// servings), rendered as `/recipe/Week.menu?scale=..&servings=..`.
    fn menu_html(menu_servings: &str, scale: f64, servings: Option<f64>) -> (MenuTemplate, String) {
        render_menu(
            &format!(
                "---\n{menu_servings}---\n\n== Monday ==\n\nLunch: \\\n\
                 - @./Soup{{2%servings}} \\\n- @./Toast{{3}} \\\n- @./Soup{{}}\n"
            ),
            scale,
            servings,
        )
    }

    /// The query string of every link to `Soup` or `Toast` in `html`, in
    /// order. The page links to the menu itself too.
    fn links(html: &str) -> Vec<&str> {
        html.split(r#"href="/recipe/"#)
            .skip(1)
            .map(|rest| &rest[..rest.find('"').unwrap()])
            .filter(|href| href.starts_with("Soup") || href.starts_with("Toast"))
            .map(|href| href.split_once('?').map_or("", |(_, query)| query))
            .collect()
    }

    /// #838: the menu page's custom pills use the same module-level
    /// `value_to_text` as the recipe page, so numbers and booleans get a
    /// pill there too, with plain numbers rather than fractions.
    #[test]
    fn menu_custom_metadata_pills_cover_numbers_and_booleans() {
        let (template, html) = menu_html(
            "title: Week\nrating: 4\ntested: true\nprecision: 4.5\n",
            1.0,
            None,
        );
        let custom = &template.metadata.as_ref().unwrap().custom;
        let get = |k: &str| {
            custom
                .iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(get("rating").as_deref(), Some("4"));
        assert_eq!(get("tested").as_deref(), Some("true"));
        assert_eq!(get("precision").as_deref(), Some("4.5"));
        assert!(html.contains("rating: 4"), "{html}");
        assert!(html.contains("precision: 4.5"), "{html}");
    }

    #[test]
    fn a_menu_with_servings_counts_servings() {
        let (template, html) = menu_html("servings: 2\n", 1.0, None);
        assert_eq!(
            template.servings.as_ref().map(|s| (s.base, s.chosen)),
            Some((2, 2.0))
        );
        assert!(html.contains(r#"id="servings""#));
        assert!(!html.contains(r#"id="scale""#));

        assert!(!html.contains("metadata-original-servings"));

        let (template, html) = menu_html("servings: 2\n", 1.0, Some(4.0));
        assert_eq!(template.scale, 2.0);
        assert!(html.contains("👥 4 servings"));
        assert!(html.contains("📖 Written for 2 servings"));
    }

    #[test]
    fn a_menu_without_servings_keeps_the_multiplier() {
        let (template, html) = menu_html("title: Week\n", 2.0, Some(4.0));
        assert_eq!(template.scale, 2.0, "?servings= is ignored");
        assert!(template.servings.is_none());
        assert!(html.contains(r#"id="scale""#));
        assert!(html.contains("📖 ×2 of the original recipe"));
    }

    /// A recipe that declares servings is linked by its servings, as its page
    /// counts them; any other by its factor. A x1 reference has a plain link.
    #[test]
    fn menu_links_carry_servings_when_the_recipe_has_them() {
        // Soup{2%servings} is x0.5 of 4 servings; Toast{3} x3; Soup{} x1.
        let (_, html) = menu_html("servings: 2\n", 1.0, None);
        assert_eq!(links(&html), vec!["servings=2", "scale=3", ""]);

        // The whole menu at 4 servings doubles every factor, which brings
        // Soup{2%servings} to x1, Soup's own 4 servings: a plain link.
        let (_, html) = menu_html("servings: 2\n", 1.0, Some(4.0));
        assert_eq!(links(&html), vec!["", "scale=6", "servings=8"]);

        // Below the stepper's half a serving: 0.1 of 4 servings.
        let (_, html) = menu_html("title: Week\n", 0.1, None);
        assert_eq!(
            links(&html),
            vec!["servings=0.2", "scale=0.3", "servings=0.4"]
        );
    }

    #[test]
    fn menu_notes_strip_marker_and_render_with_note_style() {
        let (_, html) = render_menu(
            "== Christmas Eve (2026-12-24) ==\n\n\
             Make ahead: \\\n\
             - @cranberry sauce{1%jar}\n\n\
             > Make the Wellington filling today too.\n\n\
             > Note:\n\n\
             >   \n\n\
             -- Hidden author comment\n",
            1.0,
            None,
        );
        assert!(html.contains(r#"<div class="recipe-note">"#), "{html}");
        assert!(
            html.contains("Make the Wellington filling today too."),
            "{html}"
        );
        assert!(
            !html.contains("&gt; Make the Wellington filling today too."),
            "{html}"
        );
        assert!(
            !html.contains("> Make the Wellington filling today too."),
            "{html}"
        );
        assert!(!html.contains("> Note:"), "{html}");
        assert!(html.contains(">Note:</p>"), "{html}");
        assert!(!html.contains(">Note:</h3>"), "{html}");
        assert!(!html.contains("Hidden author comment"), "{html}");
    }

    #[test]
    fn plan_notes_render_as_notes_without_gt_marker() {
        let (_, html) = render_menu(
            "== 2026-12-24 ==\n\n\
             Dinner: \\\n\
             - @./Soup{}\n\
             > Defrost stock the night before.\n\n\
             == 2026-12-25 ==\n\n\
             Dinner: \\\n\
             - @./Toast{}\n",
            1.0,
            None,
        );
        assert!(html.contains("Defrost stock the night before."), "{html}");
        assert!(!html.contains("&gt; Defrost stock"), "{html}");
        assert!(html.contains("recipe-note"), "{html}");
    }
}

#[cfg(test)]
mod reference_link_tests {
    use super::*;
    use askama::Template;

    /// `Dinner` serves 2 and asks for each sub-recipe a different way.
    const DINNER: &str = "---\nservings: 2\n---\n\n\
        Make @./Sauce{2%servings}, @./Dough{}, @./Stock{250%ml}, @./Toast{3} \
        and @./Jam{200%g}.\n";

    /// The page for `Dinner` and its rendered HTML.
    fn dinner(servings: Option<f64>, static_mode: bool) -> (RecipeTemplate, String) {
        let dir = tempfile::TempDir::new().unwrap();
        let base = Utf8Path::from_path(dir.path()).unwrap();
        for (name, content) in [
            ("Dinner", DINNER),
            ("Sauce", "---\nservings: 4\n---\n\nStir @tomato{4}.\n"),
            ("Dough", "---\nservings: 4\n---\n\nKnead @flour{500%g}.\n"),
            ("Stock", "---\nyield: 500%ml\n---\n\nBoil @bones{1%kg}.\n"),
            ("Toast", "Toast @bread{2%slices}.\n"),
            ("Jam", "Cook @fruit{1%kg}.\n"),
        ] {
            std::fs::write(base.join(format!("{name}.cook")), content).unwrap();
        }
        let output = build_recipe_template(RecipeBuildInput {
            base_path: base,
            url_prefix: "",
            recipe_path: "Dinner",
            aisle_path: None,
            scale: 1.0,
            servings,
            lang: "en-US".parse().unwrap(),
            static_mode,
            repo_url: None,
            features: FeatureFlags::default(),
            viewer: Viewer::default(),
        })
        .unwrap();
        let RecipeBuildOutput::Recipe(template) = output else {
            panic!("Dinner.cook is not a menu");
        };
        let html = template.render().unwrap();
        (*template, html)
    }

    /// The query every link to `name` carries — the ingredient list and the
    /// step both link to it, and must agree. The link is the reference
    /// resolved root-relative, so the `./` it is written with is gone.
    fn query<'a>(html: &'a str, name: &str) -> &'a str {
        let prefix = format!(r#"href="/recipe/{name}"#);
        let queries: Vec<&str> = html
            .match_indices(&prefix)
            .map(|(at, _)| {
                let rest = &html[at + prefix.len()..];
                let rest = rest.strip_prefix(".html").unwrap_or(rest);
                rest[..rest.find('"').unwrap()].trim_start_matches('?')
            })
            .collect();
        assert!(queries.len() >= 2, "{name}: {queries:?}");
        assert!(
            queries.iter().all(|q| *q == queries[0]),
            "{name}: {queries:?}"
        );
        queries[0]
    }

    #[test]
    fn sub_recipes_open_at_the_size_the_recipe_asks_for() {
        let (_, html) = dinner(None, false);
        assert_eq!(query(&html, "Sauce"), "servings=2", "2 servings asked");
        assert_eq!(query(&html, "Dough"), "", "no quantity: as made");
        assert_eq!(query(&html, "Stock"), "scale=0.5", "250 ml of 500 ml");
        assert_eq!(query(&html, "Toast"), "scale=3", "a plain number");
        assert_eq!(query(&html, "Jam"), "", "grams of a recipe with no yield");
    }

    #[test]
    fn scaling_the_recipe_scales_its_sub_recipes() {
        let (_, html) = dinner(Some(4.0), false);
        assert_eq!(
            query(&html, "Sauce"),
            "",
            "4 servings is the sauce as written"
        );
        assert_eq!(query(&html, "Dough"), "servings=8", "follows the recipe");
        assert_eq!(query(&html, "Stock"), "", "500 ml is the stock as written");
        assert_eq!(query(&html, "Toast"), "scale=6");
        assert_eq!(query(&html, "Jam"), "");
    }

    #[test]
    fn a_static_site_links_plainly() {
        let (_, html) = dinner(Some(4.0), true);
        for name in ["Sauce", "Dough", "Stock", "Toast", "Jam"] {
            assert_eq!(query(&html, name), "", "{name}");
        }
    }

    #[test]
    fn a_factor_written_as_one_links_plainly() {
        assert_eq!(reference_query(Some(1.0004), None), "");
        assert_eq!(reference_query(Some(1.0004), Some(4)), "");
        assert_eq!(reference_query(Some(0.5), Some(4)), "?servings=2");
        assert_eq!(reference_query(Some(1.0 / 3.0), None), "?scale=0.333");
        assert_eq!(reference_query(None, Some(4)), "");
        assert_eq!(reference_query(Some(f64::NAN), None), "");
    }
}
