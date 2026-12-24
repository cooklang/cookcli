// MIT License
//
// Copyright (c) 2024 cooklang
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

//! Rendering support for non-standard recipe metadata whose value is a YAML
//! list or mapping (e.g. `nutrition:` or `file:`/`meta:`). Each such key
//! becomes one "family" line under the tags on the recipe page; see
//! `docs/server.md`.
//!
//! Every family renders generically by default ([`generic::GenericRenderer`]:
//! `field: value`, no icon). A family opts into a specific rendering by
//! adding a case to [`renderer_for`] plus a [`FamilyRenderer`] impl in its
//! own file — [`nutrition::NutritionRenderer`] for `nutrition:`,
//! [`file::FileRender`] for `file:`/`meta:`. There's no filename-based
//! auto-discovery: Rust has no runtime filesystem scanning for this, so
//! `renderer_for` stays the single explicit, greppable registry — adding a
//! renderer still means adding one match arm here.

pub mod allergens;
pub mod file;
pub mod generic;
pub mod nutrition;
pub mod panel;

use crate::web::templates::{FamilyLink, FamilyPanel, MetaListFamily, MetaListItem};
pub use panel::build_list_nutrition;
use unic_langid::LanguageIdentifier;

/// Converts a YAML scalar to its display string, matching the number
/// formatting used for the recipe's other metadata fields.
fn scalar_to_string(value: &serde_yaml::Value) -> Option<String> {
    if let Some(s) = value.as_str() {
        Some(s.to_string())
    } else if let Some(n) = value.as_i64() {
        Some(n.to_string())
    } else {
        value
            .as_f64()
            .map(crate::util::format::number::format_number)
    }
}

/// The first `shown` entries joined by commas, then `+N` for the others:
/// `gluten-free, vegan +2`. Numbers need no translation.
pub(super) fn summarize(items: &[MetaListItem], shown: usize) -> String {
    let head: Vec<&str> = items.iter().take(shown).map(|i| i.text.as_str()).collect();
    let more = items.len().saturating_sub(shown);
    if more == 0 {
        head.join(", ")
    } else {
        format!("{} +{more}", head.join(", "))
    }
}

fn capitalize(label: &str) -> String {
    let label = label.replace(['_', '-'], " ");
    let mut chars = label.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => label,
    }
}

/// Turns a raw list-form entry like `"258%kcal"` into display text `"258
/// kcal"`. Entries without the `%` separator are left untouched. Shared by
/// every family's default list rendering.
fn format_list_entry_default(raw: &str) -> String {
    match raw.split_once('%') {
        Some((value, unit)) => format!("{} {}", value.trim(), unit.trim()),
        None => raw.trim().to_string(),
    }
}

/// Formats a mapping-form `field: value` pair the generic way, e.g.
/// `file: {modified-at: 2026-08-24}` -> `"modified-at: 2026-08-24"`.
fn format_mapping_entry_default(field: &str, raw: &str) -> String {
    match raw.split_once('%') {
        Some((amount, unit)) => format!("{field}: {} {}", amount.trim(), unit.trim()),
        None => format!("{field}: {}", raw.trim()),
    }
}

/// How one metadata family (a non-standard, list- or mapping-valued YAML
/// key) renders its entries. Every method has a generic default; a family
/// overrides only what makes it "specific" — see [`nutrition::NutritionRenderer`]
/// and [`file::FileRender`].
trait FamilyRenderer {
    /// Icon for one list-form entry, given its already-formatted display
    /// text. `None` renders as a plain bullet.
    fn list_icon(&self, _text: &str) -> Option<&'static str> {
        None
    }

    /// Formats one list-form entry's raw text into display text.
    fn format_list_entry(&self, raw: &str) -> String {
        format_list_entry_default(raw)
    }

    /// Icon for one mapping-form entry, given its YAML field name. `None`
    /// renders as a plain bullet.
    fn mapping_icon(&self, _field: &str) -> Option<&'static str> {
        None
    }

    /// Formats one mapping-form field/value pair into display text.
    fn format_mapping_entry(&self, field: &str, raw: &str, _lang: &LanguageIdentifier) -> String {
        format_mapping_entry_default(field, raw)
    }

    /// Icon of the chip that stands for the whole family in the row of pills.
    /// `None` draws the generic list icon.
    fn chip_icon(&self) -> Option<&'static str> {
        None
    }

    /// Whether the chip says the family's name before its text. A family whose
    /// text already says what it is (`Modified on 2026-08-24`) turns it off.
    fn chip_names_family(&self) -> bool {
        true
    }

    /// The short text of the chip, from the family's entries: the first one and
    /// how many others there are. The bubble has all of them.
    fn chip_text(&self, items: &[MetaListItem]) -> String {
        summarize(items, 1)
    }

    /// Small translated qualifier shown under the family's label (e.g.
    /// `nutrition`'s "per serving"). `None` shows no second line.
    fn note(&self, _lang: &LanguageIdentifier) -> Option<String> {
        None
    }

    /// The panel this family is shown in. A renderer that needs its own
    /// layout overrides this and returns its own [`FamilyPanel`] variant,
    /// drawn by its own template under `templates/panels/`. The default is
    /// the generic line of chips.
    fn panel(
        &self,
        family: &str,
        value: &serde_yaml::Value,
        ctx: &PanelContext<'_>,
    ) -> Option<FamilyPanel> {
        list_family(self, family, value, ctx.lang).map(FamilyPanel::Generic)
    }

    /// Whether the family has a page of its own, `/detail/<family>/<recipe>`. The recipe page then
    /// shows [`FamilyRenderer::link`] where it would show the panel, and the page shows the panel.
    fn has_page(&self) -> bool {
        false
    }

    /// What the recipe page shows of a family that has a page of its own: a chip that opens it.
    /// `None` when there is nothing to open (the recipe's value is not one the page can lay out),
    /// and the recipe page shows [`FamilyRenderer::panel`] as it does for any other family.
    fn link(
        &self,
        _family: &str,
        _value: &serde_yaml::Value,
        _ctx: &PanelContext<'_>,
    ) -> Option<FamilyLink> {
        None
    }
}

/// The renderer "registry": maps a family's YAML key to its
/// [`FamilyRenderer`]. `nutrition` and `file`/`meta` have one of their own,
/// every other family the generic one. To give a family its own icons and
/// formatting, add a case here and a small file next to `nutrition.rs` and
/// `file.rs`. There is no discovery by file name, so this match is the whole
/// list of the families shown in a special way.
fn renderer_for(family: &str) -> Box<dyn FamilyRenderer> {
    match family.to_lowercase().as_str() {
        "nutrition" => Box::new(nutrition::NutritionRenderer),
        "file" | "meta" => Box::new(file::FileRender),
        "allergens" | "allergen" => Box::new(allergens::AllergensRenderer),
        _ => Box::new(generic::GenericRenderer),
    }
}

/// What a renderer may need beyond its own family's value: the page language
/// and the servings the page is scaled to.
pub struct PanelContext<'a> {
    /// The page language.
    pub lang: &'a LanguageIdentifier,
    /// The servings the recipe was written for and the ones the page is scaled
    /// to, when the recipe declares a whole number of servings. `None` for a
    /// recipe without `servings` or with a range such as `10-12`: its
    /// nutrition can only be shown per serving.
    pub servings: Option<(f64, f64)>,
    /// The recipe's `weight:` metadata, when it has one.
    pub weight: Option<&'a serde_yaml::Value>,
    /// The standard that decides how nutrition is laid out and rated.
    pub standard: &'a crate::util::format::reference::Standard,
    /// Whether the table is the essential one: the basic rows, flat.
    pub essential: bool,
}

/// The families that have a page of their own, as they are written in its address. Each one is
/// one whose renderer says [`FamilyRenderer::has_page`].
pub const PAGE_FAMILIES: &[&str] = &["nutrition"];

/// Whether `family` has a page of its own.
pub fn has_page(family: &str) -> bool {
    PAGE_FAMILIES
        .iter()
        .any(|known| known.eq_ignore_ascii_case(family))
}

/// The host of `raw` when it is an absolute http(s) URL, so a chip shows
/// `github.com` and links to the whole address.
fn web_host(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.contains(char::is_whitespace) {
        return None;
    }
    let url = url::Url::parse(raw).ok()?;
    matches!(url.scheme(), "http" | "https").then(|| {
        url.host_str()
            .map(|h| h.trim_start_matches("www.").to_string())
    })?
}

/// One family as a line of entries: every item of a YAML **list**
/// (`nutrition: [...]`, the original form) or **mapping** (`file: {...}`),
/// formatted by `renderer`. `None` when the value is neither or is empty.
fn list_family<R: FamilyRenderer + ?Sized>(
    renderer: &R,
    family: &str,
    value: &serde_yaml::Value,
    lang: &LanguageIdentifier,
) -> Option<MetaListFamily> {
    let items: Vec<MetaListItem> = if let Some(seq) = value.as_sequence() {
        seq.iter()
            .filter_map(|v| v.as_str())
            .map(|raw| match web_host(raw) {
                Some(host) => MetaListItem {
                    icon: None,
                    text: host,
                    url: Some(raw.trim().to_string()),
                },
                None => {
                    let text = renderer.format_list_entry(raw);
                    let icon = renderer.list_icon(&text).map(str::to_string);
                    MetaListItem {
                        icon,
                        text,
                        url: None,
                    }
                }
            })
            .collect()
    } else if let Some(mapping) = value.as_mapping() {
        mapping
            .iter()
            .filter_map(|(k, v)| Some((k.as_str()?, scalar_to_string(v)?)))
            .filter(|(field, _)| !field.starts_with('.'))
            .map(|(field, raw)| {
                let host = web_host(&raw);
                let text =
                    renderer.format_mapping_entry(field, host.as_deref().unwrap_or(&raw), lang);
                let icon = renderer.mapping_icon(field).map(str::to_string);
                MetaListItem {
                    icon,
                    text,
                    url: host.map(|_| raw.trim().to_string()),
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    (!items.is_empty()).then(|| MetaListFamily {
        label: capitalize(family),
        note: renderer.note(lang),
        chip_icon: renderer.chip_icon().map(str::to_string),
        chip_label: renderer.chip_names_family().then(|| capitalize(family)),
        chip_text: renderer.chip_text(&items),
        items,
    })
}

/// Builds one panel per non-standard metadata key whose value is a YAML list
/// or mapping, in the order the recipe writes them. `tags` is excluded — it
/// has its own row — and so is any key starting with `.`, which hides it.
/// Each family's renderer ([`renderer_for`]) decides which panel it gets.
pub fn build_family_panels<'a>(
    map_filtered: impl Iterator<Item = (&'a serde_yaml::Value, &'a serde_yaml::Value)>,
    ctx: &PanelContext<'_>,
) -> Vec<FamilyPanel> {
    let mut panels = Vec::new();
    for (key, value) in map_filtered {
        let Some(key_str) = key.as_str() else {
            continue;
        };
        if key_str.eq_ignore_ascii_case("tags") || key_str.eq_ignore_ascii_case("tag") {
            continue;
        }
        // A key prefixed with "." is hidden from the recipe page, e.g.
        // `.file:` hides the whole family, `.lipids:` (inside `nutrition:`)
        // hides just that entry.
        if key_str.starts_with('.') {
            continue;
        }
        let renderer = renderer_for(key_str);
        // A family with a page of its own is a chip on the recipe page.
        if renderer.has_page() {
            if let Some(link) = renderer.link(key_str, value, ctx) {
                panels.push(FamilyPanel::Link(Box::new(link)));
                continue;
            }
        }
        if let Some(panel) = renderer.panel(key_str, value, ctx) {
            panels.push(panel);
        }
    }
    // The panels come in the order the recipe's front matter lists its families.
    panels
}

/// The panel of one family, laid out in full for the page of its own. `None` when the recipe has
/// no such family, when it is hidden (`.nutrition`), when the family has no page, or when its value
/// is not one the page can lay out (a list of chips has nothing more to show on a page).
pub fn build_family_page<'a>(
    mut map_filtered: impl Iterator<Item = (&'a serde_yaml::Value, &'a serde_yaml::Value)>,
    family: &str,
    ctx: &PanelContext<'_>,
) -> Option<FamilyPanel> {
    if !has_page(family) {
        return None;
    }
    let (key, value) = map_filtered.find(|(key, _)| {
        key.as_str()
            .is_some_and(|key| !key.starts_with('.') && key.eq_ignore_ascii_case(family))
    })?;
    let panel = renderer_for(key.as_str()?).panel(family, value, ctx)?;
    (!matches!(panel, FamilyPanel::Generic(_))).then_some(panel)
}

/// Extracts the calorie entry from a recipe's `nutrition:` metadata, for the
/// compact badge shown on the recipe list page — from either the list form
/// (`"258%kcal"` -> `"258 kcal"`) or the mapping form (`kcal: 258`).
/// Uses the lightweight [`cooklang_find::Metadata`] (frontmatter only, no
/// full recipe parse) so listing a directory stays cheap.
pub fn extract_nutrition_kcal(metadata: &cooklang_find::Metadata) -> Option<String> {
    let nutrition_value = metadata.get("nutrition")?;

    if let Some(seq) = nutrition_value.as_sequence() {
        return seq.iter().find_map(|v| {
            let raw = v.as_str()?;
            if raw.to_lowercase().contains("kcal") {
                Some(format_list_entry_default(raw))
            } else {
                None
            }
        });
    }

    if let Some(mapping) = nutrition_value.as_mapping() {
        for (k, v) in mapping {
            if let Some(energy) = k
                .as_str()
                .and_then(crate::util::format::nutrition::find)
                .filter(|n| n.energy)
            {
                // an energy written with its unit (kJ, calories) is shown in kcal
                let written = crate::util::format::nutrition::amount_and_unit(v)
                    .is_some_and(|(_, unit)| !unit.is_empty());
                if let Some(kcal) = energy.amount(v).filter(|_| written) {
                    return Some(format!("{} kcal", energy.format_amount(kcal)));
                }
                if let Some(raw) = scalar_to_string(v) {
                    // "kcal" needs no translation, so any locale works here.
                    return Some(nutrition::NutritionRenderer.format_mapping_entry(
                        "kcal",
                        &raw,
                        &LanguageIdentifier::default(),
                    ));
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECIPE: &str = "nutrition:
  calories: 300
  fatContent: 10
  carbohydrateContent: 30
  proteinContent: 20
file:
  modified-at: 2026-08-24
";

    fn context(lang: &LanguageIdentifier) -> PanelContext<'_> {
        PanelContext {
            lang,
            servings: None,
            weight: None,
            standard: crate::util::format::reference::standard("eu").unwrap(),
            essential: false,
        }
    }

    /// The panels the recipe page builds for this front matter.
    fn panels(yaml: &str) -> Vec<FamilyPanel> {
        let map: serde_yaml::Mapping = serde_yaml::from_str(yaml).unwrap();
        let lang = LanguageIdentifier::default();
        build_family_panels(map.iter(), &context(&lang))
    }

    /// The panel the page of `family` shows for this front matter.
    fn page(yaml: &str, family: &str) -> Option<FamilyPanel> {
        let map: serde_yaml::Mapping = serde_yaml::from_str(yaml).unwrap();
        let lang = LanguageIdentifier::default();
        build_family_page(map.iter(), family, &context(&lang))
    }

    #[test]
    fn every_family_with_a_page_has_a_renderer_that_says_so() {
        for family in PAGE_FAMILIES {
            assert!(renderer_for(family).has_page(), "{family}");
            assert!(has_page(&family.to_uppercase()), "{family}");
        }
        assert!(!has_page("file") && !has_page("meta") && !has_page("anything"));
    }

    #[test]
    fn a_family_with_a_page_is_a_chip_on_the_recipe_page_and_a_panel_on_its_own() {
        let on_the_recipe = panels(RECIPE);
        assert_eq!(on_the_recipe.len(), 2);
        assert!(matches!(&on_the_recipe[0], FamilyPanel::Link(link) if link.family == "nutrition"));
        assert!(matches!(on_the_recipe[1], FamilyPanel::File(_)));
        assert!(matches!(
            page(RECIPE, "Nutrition"),
            Some(FamilyPanel::Nutrition(_))
        ));
    }

    #[test]
    fn only_a_family_with_a_page_and_something_to_lay_out_gets_one() {
        // a family without a page of its own
        assert!(page(RECIPE, "file").is_none());
        // a recipe without the family
        assert!(page("file:\n  modified-at: 2026-08-24\n", "nutrition").is_none());
        // a list of chips has nothing more to show on a page, and stays among the panels
        let list = "nutrition:\n  - 258%kcal\n";
        assert!(page(list, "nutrition").is_none());
        assert!(matches!(panels(list)[..], [FamilyPanel::Generic(_)]));
        // a hidden family has no page either
        assert!(page(".nutrition:\n  calories: 300\n", "nutrition").is_none());
    }

    fn items(names: &[&str]) -> Vec<MetaListItem> {
        names
            .iter()
            .map(|n| MetaListItem {
                url: None,
                icon: None,
                text: (*n).to_string(),
            })
            .collect()
    }

    #[test]
    fn a_summary_is_the_first_entries_and_a_count_of_the_others() {
        assert_eq!(summarize(&items(&["vegan"]), 1), "vegan");
        assert_eq!(
            summarize(&items(&["vegan", "gluten-free", "nut-free"]), 1),
            "vegan +2"
        );
        assert_eq!(summarize(&items(&["a", "b", "c"]), 2), "a, b +1");
        assert_eq!(summarize(&items(&["a", "b"]), 2), "a, b");
    }

    #[test]
    fn the_generic_chip_names_its_family_and_the_allergens_chip_has_its_icon() {
        let lang = LanguageIdentifier::default();
        let value: serde_yaml::Value = serde_yaml::from_str("[eggs, soy, sesame]").unwrap();
        let diet = list_family(&*renderer_for("diet"), "diet", &value, &lang).unwrap();
        assert_eq!(diet.chip_label.as_deref(), Some("Diet"));
        assert_eq!(diet.chip_text, "eggs +2");
        assert!(diet.chip_icon.is_none());
        let allergens =
            list_family(&*renderer_for("allergens"), "allergens", &value, &lang).unwrap();
        assert_eq!(allergens.chip_text, "eggs, soy +1");
        assert!(allergens.chip_icon.is_some());
    }
}
