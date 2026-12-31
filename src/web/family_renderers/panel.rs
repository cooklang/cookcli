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

//! The nutrition panel of a recipe page and the nutrition summary of a recipe
//! card.
//!
//! The recipe's `nutrition:` mapping holds the values **per serving**. The
//! optional `weight:` key holds the weight of the whole recipe as written
//! (`weight: 900g`, or a bare number of grams) and enables the per-100 g
//! column and the per-100 g ratings; without it, a plain weight as the serving
//! size (`serving size: 396 g`) does. Per serving and per 100 g never change
//! with the scale; the amounts shown for "the servings chosen" do.
//!
//! **Nothing here decides how nutrition is read.** The shape of the table (what
//! nests in what, where the fibre sits), the reference intakes behind the
//! percentages, how a nutrient is rated, what counts as well present and the
//! substances the donut is made of all come from the active
//! [standard](cooklang_format::reference::Standard), a file of
//! `crates/format/data/standards/`. This module lays out what that file says.

use super::nutrition::{
    decimal_separator, localized_number, nutrient_label_key, translated_group_label,
    translated_nutrient_label, NutritionRenderer,
};
use super::FamilyRenderer;
use crate::util::format::nutrition::{amount_and_unit, find, to_micrograms, Nutrient};
use crate::util::format::reference::{Node, Rating, Recipe, Standard};
use crate::web::templates::{
    FamilyLink, FlaggedLine, LegendItem, ListNutrition, MacroLine, NutrientCard, NutritionNote,
    NutritionPanel, NutritionPick, NutritionRow, RingArc, WellPresent,
};
use fluent_templates::Loader;
use std::collections::{BTreeMap, HashMap};
use unic_langid::LanguageIdentifier;

/// The recipe's weight in grams from `weight:` — a bare number, `"900g"`,
/// `"900 g"` or `"0.9kg"`.
pub(super) fn parse_weight_grams(value: &serde_yaml::Value) -> Option<f64> {
    let grams = match value {
        serde_yaml::Value::Number(n) => n.as_f64()?,
        serde_yaml::Value::String(s) => {
            // `1,200 g` may mean twelve hundred: not guessed
            let digits = s
                .trim()
                .split(|c: char| !(c.is_ascii_digit() || c == ','))
                .next();
            if digits.is_some_and(crate::util::format::nutrition::ambiguous_comma) {
                return None;
            }
            let s = s.trim().to_lowercase().replace(',', ".");
            let split = s
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap_or(s.len());
            let (number, unit) = s.split_at(split);
            let number: f64 = number.parse().ok()?;
            match unit.trim() {
                "" | "g" | "gr" => number,
                "kg" => number * 1000.0,
                _ => return None,
            }
        }
        _ => return None,
    };
    (crate::util::format::nutrition::is_plausible_amount(grams) && grams > 0.0).then_some(grams)
}

/// Whether `field` is the size of a serving, as an importer writes it: not a nutrient, even when it
/// is a weight.
fn is_serving_size(field: &str) -> bool {
    readable(field) == "serving size"
}

/// The weight of a serving in grams, when its size is a plain weight: not `1 cup (240 g)`, nor a
/// number without a unit.
fn serving_grams(mapping: &serde_yaml::Mapping) -> Option<f64> {
    mapping.iter().find_map(|(key, value)| {
        if !is_serving_size(key.as_str()?) {
            return None;
        }
        let (amount, unit) = amount_and_unit(value)?;
        to_micrograms(amount, &unit)
            .map(|micrograms| micrograms / 1e6)
            .filter(|grams| *grams > 0.0)
    })
}

/// An amount of an unknown nutrient: one decimal, without a trailing `.0`.
fn fmt_unknown(value: f64) -> String {
    let text = format!("{:.1}", (value * 10.0).round() / 10.0);
    text.strip_suffix(".0").unwrap_or(&text).to_string()
}

/// `value` with the rounding of its nutrient, or generically when unknown.
fn fmt_amount(nutrient: Option<&Nutrient>, value: f64) -> String {
    nutrient.map_or_else(|| fmt_unknown(value), |n| n.format_amount(value))
}

/// The slice of the donut a substance is: `fat`, `carb` or `prot`. These are the
/// names of the colours of `components.css`; which substances the energy is made
/// of is the standard's `energy_sources`.
fn kind_of(name: &str) -> Option<&'static str> {
    match name {
        "fatContent" => Some("fat"),
        "carbohydrateContent" => Some("carb"),
        "proteinContent" => Some("prot"),
        _ => None,
    }
}

/// Energy in kcal per gram of what a slice is made of: the standard's own factors
/// (Annex XIV of the EU regulation), or the general Atwater factors where a
/// standard gives none (the FDA pages read state no value).
fn kcal_per_gram(standard: &Standard, kind: &str) -> f64 {
    let (key, atwater) = match kind {
        "fat" => ("fat", 9.0),
        "carb" => ("carbohydrate", 4.0),
        _ => ("protein", 4.0),
    };
    standard
        .energy_factors
        .get(key)
        .map_or(atwater, |factor| factor.kcal)
}

/// Each slice's share of the energy, as percentages that add up to 100, in the
/// order carbohydrates, fat, proteins.
fn energy_shares(carbs: f64, fat: f64, proteins: f64, kcal: (f64, f64, f64)) -> Option<[f64; 3]> {
    let energy = [carbs * kcal.0, fat * kcal.1, proteins * kcal.2];
    let total: f64 = energy.iter().sum();
    (total > 0.0 && total.is_finite()).then(|| energy.map(|e| e / total * 100.0))
}

/// Whole percentages of `shares` that add up to 100 (largest remainder).
fn percents(shares: [f64; 3]) -> [u32; 3] {
    let mut out = shares.map(|s| s.floor() as u32);
    let mut missing = 100u32.saturating_sub(out.iter().sum());
    let mut order = [0usize, 1, 2];
    order.sort_by(|&a, &b| {
        let (ra, rb) = (shares[a].fract(), shares[b].fract());
        rb.partial_cmp(&ra).unwrap_or(std::cmp::Ordering::Equal)
    });
    for i in order {
        if missing == 0 {
            break;
        }
        out[i] += 1;
        missing -= 1;
    }
    out
}

/// The gap between two arcs of the donut, on a circumference of 100: it tells
/// the slices apart without relying on their colours alone.
const RING_GAP: f64 = 1.2;

/// The donut's arcs for `shares` (carbohydrates, fat, proteins), laid end to
/// end from the top on a circle whose circumference is 100. When the ring has
/// more than one slice, each arc keeps its place but gives up `RING_GAP`
/// (half on each side); a slice too thin for that keeps half its length.
fn ring_arcs(shares: [f64; 3]) -> Vec<RingArc> {
    let gap = if shares.iter().filter(|&&s| s > 0.0).count() > 1 {
        RING_GAP
    } else {
        0.0
    };
    let mut before = 0.0;
    ["carb", "fat", "prot"]
        .into_iter()
        .zip(shares)
        .map(|(kind, share)| {
            let len = if share > 2.0 * gap {
                share - gap
            } else {
                share / 2.0
            };
            let start = before + (share - len) / 2.0;
            let arc = RingArc {
                kind: kind.to_string(),
                dasharray: format!("{len:.2} {:.2}", 100.0 - len),
                dashoffset: format!("{:.2}", 25.0 - start),
            };
            before += share;
            arc
        })
        .collect()
}

/// One nutrient the recipe gives, in the unit of the nutrient (as written for a key the table
/// does not know).
struct Entry<'a> {
    field: &'a str,
    nutrient: Option<&'static Nutrient>,
    per_serving: f64,
    unit: String,
}

impl Entry<'_> {
    /// `value` as shown, with `separator` between the units and the decimals.
    fn text(&self, value: f64, separator: &str) -> String {
        let number = fmt_amount(self.nutrient, value).replace('.', separator);
        format!("{number} {}", unit_label(&self.unit))
            .trim()
            .to_string()
    }

    /// The canonical name of the nutrient, when the table knows it.
    fn canon(&self) -> Option<&'static str> {
        self.nutrient.map(|n| n.name)
    }
}

/// The numeric entries of a `nutrition:` mapping, hidden (`.`-prefixed) ones
/// left out.
fn entries(mapping: &serde_yaml::Mapping) -> Vec<Entry<'_>> {
    mapping
        .iter()
        .filter_map(|(key, value)| {
            let field = key.as_str().filter(|f| !f.starts_with('.'))?;
            if value.is_string() && is_serving_size(field) {
                return None;
            }
            let nutrient = find(field);
            let (per_serving, unit) = match nutrient {
                Some(n) => (n.amount(value)?, n.default_unit.to_string()),
                None => amount_and_unit(value)?,
            };
            Some(Entry {
                field,
                nutrient,
                per_serving,
                unit,
            })
        })
        .collect()
}

/// The fields of a `nutrition:` mapping that hold words, not an amount: `servingSize: 1 bowl`, as an
/// importer writes it. They have no place in the table, so the panel shows them as they are,
/// the hidden (`.`-prefixed) ones and the very long ones left out.
fn text_notes(mapping: &serde_yaml::Mapping) -> Vec<(String, String)> {
    mapping
        .iter()
        .filter_map(|(key, value)| {
            let field = key.as_str().filter(|f| !f.starts_with('.'))?;
            if find(field).is_some()
                || (amount_and_unit(value).is_some() && !is_serving_size(field))
            {
                return None;
            }
            let text = value.as_str()?.trim();
            (!text.is_empty() && text.chars().count() <= 80)
                .then(|| (field.to_string(), text.to_string()))
        })
        .collect()
}

/// What a recipe gives once the standard has read it.
struct Prepared<'a> {
    entries: Vec<Entry<'a>>,
}

/// The entries of `mapping`, read the way the standard reads a label: salt and sodium are one
/// quantity, so the one the norm declares is there even when the recipe gave the other; and a
/// norm that gives carbohydrates without the fibre gets them without it.
fn prepare<'a>(mapping: &'a serde_yaml::Mapping, standard: &Standard) -> Prepared<'a> {
    let mut entries = entries(mapping);
    let position =
        |entries: &[Entry<'_>], canon: &str| entries.iter().position(|e| e.canon() == Some(canon));
    let factor = standard.conventions.salt_per_sodium;
    let (salt, sodium) = (
        position(&entries, "salt"),
        position(&entries, "sodiumContent"),
    );
    if standard.conventions.declares == "sodium" {
        if let (Some(i), None) = (salt, sodium) {
            if let Some(grams) = to_micrograms(entries[i].per_serving, &entries[i].unit) {
                entries.push(Entry {
                    field: "sodiumContent",
                    nutrient: find("sodiumContent"),
                    per_serving: grams / 1e6 / factor * 1000.0,
                    unit: "mg".to_string(),
                });
            }
        }
    } else if let (None, Some(i)) = (salt, sodium) {
        if let Some(grams) = to_micrograms(entries[i].per_serving, &entries[i].unit) {
            entries.push(Entry {
                field: "salt",
                nutrient: find("salt"),
                per_serving: grams / 1e6 * factor,
                unit: "g".to_string(),
            });
        }
    }
    if !standard.conventions.fibre_in_carbohydrate {
        if let (Some(c), Some(f)) = (
            position(&entries, "carbohydrateContent"),
            position(&entries, "fiberContent"),
        ) {
            if entries[c].unit == "g" && entries[f].unit == "g" {
                entries[c].per_serving = (entries[c].per_serving - entries[f].per_serving).max(0.0);
            }
        }
    }
    Prepared { entries }
}

/// The per-serving amount of the nutrient called `name`.
fn amount_of(entries: &[Entry<'_>], name: &str) -> Option<f64> {
    entries
        .iter()
        .find(|e| e.canon() == Some(name))
        .map(|e| e.per_serving)
}

/// The slices of the donut the standard names, in its order, as (kind, nutrient name).
fn slices(standard: &Standard) -> Vec<(&'static str, &str)> {
    standard
        .energy_sources
        .iter()
        .filter_map(|name| Some((kind_of(name)?, name.as_str())))
        .collect()
}

/// The energy of one serving in kcal: the `kcal` value, or worked out from
/// the macros when they are all given. The fibre, once taken out of the
/// carbohydrates, and the polyols, which a standard counts for less than the
/// other carbohydrates, are counted with the factor the standard gives them.
fn energy_per_serving(entries: &[Entry<'_>], standard: &Standard) -> Option<f64> {
    amount_of(entries, "calories").or_else(|| {
        let carbs = amount_of(entries, "carbohydrateContent")?;
        let fat = amount_of(entries, "fatContent")?;
        let proteins = amount_of(entries, "proteinContent")?;
        let grams_of = |name: &str| {
            entries
                .iter()
                .find(|e| e.canon() == Some(name) && e.unit == "g")
                .map(|e| e.per_serving)
        };
        let factor = |key: &str| standard.energy_factors.get(key).map(|f| f.kcal);
        // Only what the standard gives a factor for: nothing is guessed.
        let (polyols, polyols_kcal) = match (grams_of("polyols"), factor("polyols")) {
            (Some(grams), Some(kcal)) => (grams.min(carbs), kcal),
            _ => (0.0, 0.0),
        };
        let fibre = match (standard.conventions.fibre_in_carbohydrate, factor("fibre")) {
            (false, Some(kcal)) => grams_of("fiberContent").unwrap_or(0.0) * kcal,
            _ => 0.0,
        };
        Some(
            (carbs - polyols) * kcal_per_gram(standard, "carb")
                + polyols * polyols_kcal
                + fibre
                + fat * kcal_per_gram(standard, "fat")
                + proteins * kcal_per_gram(standard, "prot"),
        )
    })
}

/// The donut's arcs when the carbohydrates, fat and proteins are all given.
fn ring_of(entries: &[Entry<'_>], standard: &Standard) -> Option<(Vec<RingArc>, [u32; 3])> {
    let shares = energy_shares(
        amount_of(entries, "carbohydrateContent")?,
        amount_of(entries, "fatContent")?,
        amount_of(entries, "proteinContent")?,
        (
            kcal_per_gram(standard, "carb"),
            kcal_per_gram(standard, "fat"),
            kcal_per_gram(standard, "prot"),
        ),
    )?;
    Some((ring_arcs(shares), percents(shares)))
}

/// The percentage of the slice `kind` out of the order carbohydrates, fat,
/// proteins that `percents` uses.
fn macro_percent(percents: &[u32; 3], kind: &str) -> u32 {
    match kind {
        "carb" => percents[0],
        "fat" => percents[1],
        _ => percents[2],
    }
}

/// The slice of the donut a nutrient belongs to in the standard's tree (a macro is its
/// own, a sub-nutrient is its macro's), or `None`.
fn slice_of(standard: &Standard, canon: &str) -> Option<&'static str> {
    let mut name = Some(canon);
    let mut found = None;
    while let Some(current) = name {
        if standard.energy_sources.iter().any(|s| s == current) {
            found = kind_of(current);
        }
        name = standard.parent_of(current);
    }
    found
}

/// Capitalises the first letter of a translated label.
fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// A field name as words: `servingSize`, `serving_size` and `serving-size` give `serving size`.
fn readable(field: &str) -> String {
    let mut out = String::new();
    let mut previous_lower = false;
    for c in field.chars() {
        if c == '_' || c == '-' {
            out.push(' ');
            previous_lower = false;
        } else if c.is_uppercase() && previous_lower {
            out.push(' ');
            out.extend(c.to_lowercase());
            previous_lower = false;
        } else {
            out.extend(c.to_lowercase());
            previous_lower = c.is_lowercase() || c.is_ascii_digit();
        }
    }
    out
}

/// `text` with the unit `ug` written as `µg`.
fn unit_label(unit: &str) -> &str {
    if matches!(unit, "ug" | "mcg" | "μg") {
        "µg"
    } else {
        unit
    }
}

/// A sum of masses, in the unit the terms share, or in the one that reads best.
fn format_mass(micrograms: f64, unit: Option<&str>, separator: &str) -> String {
    let unit = unit
        .filter(|u| to_micrograms(1.0, u).is_some())
        .unwrap_or(if micrograms >= 1e6 {
            "g"
        } else if micrograms >= 1e3 {
            "mg"
        } else {
            "µg"
        });
    let value = micrograms / to_micrograms(1.0, unit).unwrap_or(1.0);
    let decimals = match unit {
        "g" => {
            if value >= 10.0 {
                1
            } else {
                2
            }
        }
        "mg" => usize::from(value < 100.0),
        _ => 0,
    };
    let number = format!("{value:.decimals$}").replace('.', separator);
    format!("{number} {}", unit_label(unit))
}

/// What the table and the cards are made from.
struct Layout<'a> {
    standard: &'a Standard,
    entries: &'a [Entry<'a>],
    /// What stands before the decimals in the language of the page.
    separator: String,
    weight: Option<f64>,
    base: f64,
    chosen: f64,
    per_serving_only: bool,
    lang: &'a LanguageIdentifier,
}

impl Layout<'_> {
    fn l(&self, key: &str) -> String {
        crate::web::i18n::LOCALES.lookup(self.lang, key)
    }

    fn label_of(&self, entry: &Entry<'_>) -> String {
        if entry.nutrient.is_some_and(|n| n.energy) {
            self.l("nutrition-energy")
        } else {
            translated_nutrient_label(entry.field, self.lang)
                .unwrap_or_else(|| entry.field.to_string())
        }
    }

    /// An amount of what `entry` gives, as shown.
    fn text(&self, entry: &Entry<'_>, value: f64) -> String {
        entry.text(value, &self.separator)
    }

    /// The amount per 100 g of what one serving holds.
    fn per_100g(&self, per_serving: f64) -> Option<f64> {
        self.weight.map(|w| per_serving * self.base / w * 100.0)
    }

    /// What the rest of the recipe says, for the ratings that look beyond one nutrient: the
    /// energy, the other fats, how much a serving weighs.
    fn facts(&self) -> Recipe {
        Recipe {
            energy_kcal: energy_per_serving(self.entries, self.standard),
            micrograms: self
                .entries
                .iter()
                .filter_map(|e| {
                    Some((
                        e.canon()?.to_string(),
                        to_micrograms(e.per_serving, &e.unit)?,
                    ))
                })
                .collect(),
            grams_per_serving: self.weight.map(|w| w / self.base),
        }
    }

    /// Whether a nutrient of the tree has a row: the recipe gave it.
    fn has(&self, canon: &str) -> bool {
        self.entries.iter().any(|e| e.canon() == Some(canon))
    }

    /// Whether something under `name` in the tree has a row.
    fn below(&self, name: &str) -> bool {
        self.standard.tree.iter().any(|c| {
            c.parent.as_deref() == Some(name)
                && (if c.group {
                    self.below(&c.name)
                } else {
                    self.has(&c.name) || self.below(&c.name)
                })
        })
    }

    fn shown(&self, node: &Node) -> bool {
        if node.group {
            self.below(&node.name)
        } else {
            self.has(&node.name)
        }
    }

    /// The nodes above `node` that the table shows, nearest first.
    fn ancestors(&self, node: &Node) -> Vec<&Node> {
        let mut out = Vec::new();
        let mut parent = node.parent.as_deref().and_then(|p| self.standard.node(p));
        while let Some(p) = parent {
            if self.shown(p) {
                out.push(p);
            }
            parent = p.parent.as_deref().and_then(|p| self.standard.node(p));
        }
        out
    }
}

/// What a family adds up: the three columns in micrograms, and the unit its terms share.
type Sum = ([Option<f64>; 3], Option<String>);

/// A row with the numbers the subtotals add up, kept next to it.
struct Built {
    row: NutritionRow,
    /// The masses of the three columns in micrograms; `None` for energy and for a family.
    mass: [Option<f64>; 3],
    unit: String,
}

/// The table, laid out by the tree of the standard: every nutrient the recipe gave that the tree
/// knows sits where the tree puts it, under the families that hold it; what the tree does not
/// know follows in a family of its own.
fn table_rows(layout: &Layout<'_>) -> Vec<NutritionRow> {
    let standard = layout.standard;
    let renderer = NutritionRenderer;
    let by_canon: HashMap<&str, &Entry<'_>> = layout
        .entries
        .iter()
        .rev()
        .filter_map(|e| Some((e.canon()?, e)))
        .collect();
    let mut built: Vec<Built> = Vec::new();
    let mut placed: Vec<&str> = Vec::new();
    for node in &standard.tree {
        if !layout.shown(node) {
            continue;
        }
        let ancestors = layout.ancestors(node);
        let depth = ancestors.len();
        let parent = ancestors.first().copied();
        let part = parent.is_some_and(|p| !p.group) && node.relation.as_deref() != Some("listed");
        let sub = !node.group
            && (depth >= 2 || (depth == 1 && parent.is_some_and(|p| p.name != "macronutrients")));
        let family = ancestors.last().copied().unwrap_or(node);
        let family_kind = if family.group {
            match family.name.as_str() {
                "macronutrients" => "macro",
                "minerals" => "min",
                "vitamins" => "vit",
                _ => "other",
            }
        } else {
            ""
        };
        let mac = slice_of(standard, &node.name).unwrap_or("");
        let group = if !mac.is_empty() {
            mac
        } else if node.name == "calories" || node.name == "macronutrients" {
            "all"
        } else {
            "other"
        };
        let mut row = NutritionRow {
            icon: None,
            label: String::new(),
            sub,
            part,
            fam: node.group,
            family: family_kind.to_string(),
            mac: mac.to_string(),
            depth: depth.min(255) as u8,
            group: group.to_string(),
            key: node.name.clone(),
            per_serving: String::new(),
            per_100g: None,
            total: String::new(),
            pct: None,
            foldable: false,
            simple: 0,
        };
        let mut mass = [None; 3];
        let mut unit = String::new();
        if node.group {
            row.label = capitalize(&translated_group_label(&node.name, layout.lang));
        } else if let Some(entry) = by_canon.get(node.name.as_str()) {
            placed.push(&node.name);
            let label = layout.label_of(entry);
            row.label = if part { label } else { capitalize(&label) };
            row.icon = renderer.mapping_icon(entry.field).map(str::to_string);
            row.simple = SIMPLE_VIEW
                .iter()
                .find(|(name, _)| *name == node.name)
                .map_or(0, |(_, of_which)| if *of_which { 2 } else { 1 });
            row.per_serving = layout.text(entry, entry.per_serving);
            row.per_100g = layout
                .per_100g(entry.per_serving)
                .map(|v| layout.text(entry, v));
            row.total = layout.text(entry, entry.per_serving * layout.chosen);
            row.pct = if node.name == "calories" {
                (entry.unit == "kcal")
                    .then(|| (entry.per_serving / standard.energy_kcal * 100.0).round() as u32)
            } else {
                standard
                    .share_of(&node.name, entry.per_serving, &entry.unit)
                    .map(|share| (share * 100.0).round() as u32)
            };
            mass = [
                to_micrograms(entry.per_serving, &entry.unit),
                layout
                    .per_100g(entry.per_serving)
                    .and_then(|v| to_micrograms(v, &entry.unit)),
                to_micrograms(entry.per_serving * layout.chosen, &entry.unit),
            ];
            unit = entry.unit.clone();
        }
        built.push(Built { row, mass, unit });
    }

    // What the tree does not know: unknown fields, and nutrients this norm has no place for.
    let loose: Vec<&Entry<'_>> = layout
        .entries
        .iter()
        .filter(|e| !e.canon().is_some_and(|c| placed.contains(&c)))
        .collect();
    if !loose.is_empty() {
        let new_row = |label: String, depth: u8, fam: bool| NutritionRow {
            icon: None,
            label,
            sub: !fam,
            part: false,
            fam,
            family: "other".to_string(),
            mac: String::new(),
            depth,
            group: "other".to_string(),
            key: if fam {
                "otherData".to_string()
            } else {
                String::new()
            },
            per_serving: String::new(),
            per_100g: None,
            total: String::new(),
            pct: None,
            foldable: false,
            simple: 0,
        };
        built.push(Built {
            row: new_row(layout.l("nutrition-group-other-data"), 0, true),
            mass: [None; 3],
            unit: String::new(),
        });
        for entry in loose {
            // a nutrient is named like any other row, an unknown key stays as written
            let label = layout.label_of(entry);
            let label = match entry.nutrient {
                Some(_) => capitalize(&label),
                None => label,
            };
            let mut row = new_row(label, 1, false);
            row.icon = renderer.mapping_icon(entry.field).map(str::to_string);
            row.per_serving = layout.text(entry, entry.per_serving);
            row.per_100g = layout
                .per_100g(entry.per_serving)
                .map(|v| layout.text(entry, v));
            row.total = layout.text(entry, entry.per_serving * layout.chosen);
            built.push(Built {
                row,
                mass: [None; 3],
                unit: String::new(),
            });
        }
    }

    // A family shows the sum of what sits directly under it (a sub-family counts as its own sum),
    // in mass. Adding milligrams of different minerals or vitamins says nothing about nutrition,
    // so only the other families get a subtotal.
    let mut sums: Vec<Option<Sum>> = vec![None; built.len()];
    for i in (0..built.len()).rev() {
        if !built[i].row.fam {
            continue;
        }
        let depth = built[i].row.depth;
        let mut total = [Some(0.0); 3];
        let mut units: Vec<String> = Vec::new();
        for j in i + 1..built.len() {
            if built[j].row.depth <= depth {
                break;
            }
            if built[j].row.depth != depth + 1 {
                continue;
            }
            let (mass, unit) = match &sums[j] {
                Some((mass, unit)) if built[j].row.fam => (*mass, unit.clone().unwrap_or_default()),
                _ => (built[j].mass, built[j].unit.clone()),
            };
            units.push(unit);
            for (slot, value) in total.iter_mut().zip(mass) {
                if let (Some(sum), Some(value)) = (slot.as_mut(), value) {
                    *sum += value;
                }
            }
        }
        let common = units
            .first()
            .filter(|first| units.iter().all(|u| u == *first) && !first.is_empty())
            .cloned();
        sums[i] = Some((total, common));
    }
    for (i, item) in built.iter_mut().enumerate() {
        if !item.row.fam || matches!(item.row.family.as_str(), "min" | "vit") {
            continue;
        }
        if let Some((mass, unit)) = &sums[i] {
            let text = |value: Option<f64>| {
                value
                    .filter(|v| *v > 0.0)
                    .map(|v| format_mass(v, unit.as_deref(), &layout.separator))
                    .unwrap_or_default()
            };
            item.row.per_serving = text(mass[0]);
            item.row.per_100g = layout.weight.map(|_| text(mass[1]));
            item.row.total = text(mass[2]);
        }
    }

    // A row with something under it can be folded.
    let depths: Vec<u8> = built.iter().map(|b| b.row.depth).collect();
    for (i, item) in built.iter_mut().enumerate() {
        item.row.foldable = depths.get(i + 1).is_some_and(|d| *d > item.row.depth);
    }
    let _ = layout.per_serving_only;
    built.into_iter().map(|b| b.row).collect()
}

/// The essential table, the one that came before the standards: these rows, flat, in the
/// order of the tree, with an "of which" line for the saturated fat and the sugars. It is a way of
/// looking that belongs to no standard, so it is the one place that names nutrients for a layout.
const SIMPLE_VIEW: &[(&str, bool)] = &[
    ("calories", false),
    ("fatContent", false),
    ("saturatedFatContent", true),
    ("carbohydrateContent", false),
    ("sugarContent", true),
    ("fiberContent", false),
    ("proteinContent", false),
    ("salt", false),
];

/// The small cards: the nutrients the standard singles out, coloured by its own rating.
fn cards_of(layout: &Layout<'_>, renderer: &NutritionRenderer) -> Vec<NutrientCard> {
    let standard = layout.standard;
    let facts = layout.facts();
    standard
        .cards
        .iter()
        .filter_map(|canon| {
            let entry = layout
                .entries
                .iter()
                .find(|e| e.canon() == Some(canon.as_str()))?;
            let level = if to_micrograms(1.0, &entry.unit).is_some() {
                standard.rate_in(
                    canon,
                    layout.per_100g(entry.per_serving),
                    entry.per_serving,
                    &entry.unit,
                    &facts,
                )
            } else {
                "neutral"
            };
            // The word is the scheme's own (low, medium, high; a claim earned), never a verdict on
            // health. A share of the daily value between the 5 % and the 20 % has no word.
            let word = match level {
                "low" | "dv-low" => Some(layout.l("nutrition-rating-low")),
                "mid" => Some(layout.l("nutrition-rating-medium")),
                "high" | "dv-high" => Some(layout.l("nutrition-rating-high")),
                "claim" => Some(layout.l("nutrition-rating-claim")),
                _ => None,
            };
            // The figure is the one the rating is made on: per serving under a share of the
            // daily value, per 100 g under a rating per 100 g (per serving when the recipe has
            // no weight, where nothing is rated anyway).
            let shown = match (&standard.rating, layout.per_100g(entry.per_serving)) {
                (Rating::PercentDv { .. }, _) | (_, None) => entry.per_serving,
                (_, Some(per_100g)) => per_100g,
            };
            Some(NutrientCard {
                icon: renderer.mapping_icon(entry.field).map(str::to_string),
                label: capitalize(&layout.label_of(entry)),
                value: layout.text(entry, shown),
                level: level.to_string(),
                word,
                group: slice_of(standard, canon).unwrap_or("other").to_string(),
                claim: None,
                key: canon.clone(),
            })
        })
        .collect()
}

/// The vitamins and minerals the standard's rule calls well present, the most present first.
fn well_present(layout: &Layout<'_>, renderer: &NutritionRenderer) -> Option<WellPresent> {
    let standard = layout.standard;
    let mut found: Vec<(f64, NutrientCard)> = layout
        .entries
        .iter()
        .filter_map(|entry| {
            let canon = entry.canon()?;
            let presence = standard.presence(
                canon,
                layout.per_100g(entry.per_serving),
                entry.per_serving,
                &entry.unit,
            )?;
            let share = standard.share_of(canon, entry.per_serving, &entry.unit)?;
            // The figure the rule is applied to, next to the rule that names its basis: one
            // serving, or 100 g (one serving when the recipe has no weight).
            let shown = match standard.significant_amount.basis.as_str() {
                "per-serving" => entry.per_serving,
                _ => layout
                    .per_100g(entry.per_serving)
                    .unwrap_or(entry.per_serving),
            };
            Some((
                share,
                NutrientCard {
                    icon: renderer.mapping_icon(entry.field).map(str::to_string),
                    label: capitalize(&layout.label_of(entry)),
                    value: layout.text(entry, shown),
                    level: "claim".to_string(),
                    word: None,
                    group: "other".to_string(),
                    key: canon.to_string(),
                    claim: Some(layout.l(if presence == "high" {
                        "nutrition-well-high"
                    } else {
                        "nutrition-well-source"
                    })),
                },
            ))
        })
        .collect();
    if found.is_empty() {
        return None;
    }
    found.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let rule = &standard.significant_amount;
    let args = HashMap::from([
        (
            std::borrow::Cow::Borrowed("source"),
            fluent::FluentValue::from(rule.source_percent.unwrap_or(0.0)),
        ),
        (
            std::borrow::Cow::Borrowed("high"),
            fluent::FluentValue::from(rule.high_percent),
        ),
    ]);
    let key = match (rule.basis.as_str(), rule.source_percent) {
        ("per-serving", None) => "nutrition-well-rule-serving-high",
        ("per-serving", Some(_)) => "nutrition-well-rule-serving",
        _ => "nutrition-well-rule-100g",
    };
    Some(WellPresent {
        title: layout.l("nutrition-well-present"),
        rule: crate::web::i18n::LOCALES.lookup_with_args(layout.lang, key, &args),
        tiles: found.into_iter().map(|(_, card)| card).collect(),
    })
}

/// One explanation bubble: what a nutrient is, what it is for, where to find it, where that text
/// comes from, then the reference intake and the rating of the standard in use and the recipe's figure.
#[derive(serde::Serialize)]
struct Tip {
    title: String,
    what: Option<String>,
    #[serde(rename = "use")]
    usage: Option<String>,
    #[serde(rename = "where")]
    whereabouts: Option<String>,
    source: String,
    reference: String,
    rating: Option<String>,
    recipe: String,
}

/// A message with its arguments.
fn say(
    lang: &LanguageIdentifier,
    key: &str,
    args: &[(&'static str, fluent::FluentValue<'static>)],
) -> String {
    let args: HashMap<std::borrow::Cow<'static, str>, fluent::FluentValue<'static>> = args
        .iter()
        .map(|(name, value)| (std::borrow::Cow::Borrowed(*name), value.clone()))
        .collect();
    crate::web::i18n::LOCALES.lookup_with_args(lang, key, &args)
}

/// The text of a message, when the locale (or English) has it.
fn try_say(lang: &LanguageIdentifier, key: &str) -> Option<String> {
    crate::web::i18n::LOCALES.try_lookup(lang, key)
}

/// An amount of a nutrient the way a person reads it: `800 mg`, `2.5 µg`.
fn amount_text(amount: f64, unit: &str, separator: &str) -> String {
    let number = fmt_unknown(amount).replace('.', separator);
    format!("{number} {}", unit_label(unit))
}

/// How the standard in use rates a nutrient, in a sentence; `None` when it does not.
fn rating_line(layout: &Layout<'_>, canon: &str) -> Option<String> {
    use fluent::FluentValue as V;
    let (standard, lang) = (layout.standard, layout.lang);
    let factor = standard.conventions.salt_per_sodium;
    // salt and sodium are one quantity: what the norm says of one holds for the other
    let twin = match canon {
        "salt" => Some("sodiumContent"),
        "sodiumContent" => Some("salt"),
        _ => None,
    };
    let names = [Some(canon), twin];
    let threshold = |v: f64| V::from(localized_number(v, &layout.separator));
    if let Rating::TrafficLight { nutrients, .. } = &standard.rating {
        if let Some(t) = nutrients.get(canon) {
            return Some(say(
                lang,
                "nutrition-help-rating-traffic",
                &[
                    ("low", threshold(t.low)),
                    ("high", threshold(t.high)),
                    ("unit", V::from(t.unit.clone())),
                ],
            ));
        }
        // The lights are given for salt: the sodium card carries the same limits, in milligrams
        // of sodium, rather than the claim of another standard.
        if canon == "sodiumContent" && factor > 0.0 {
            if let Some(t) = nutrients.get("salt").filter(|t| t.unit == "g") {
                return Some(say(
                    lang,
                    "nutrition-help-rating-traffic",
                    &[
                        ("low", threshold((t.low / factor * 1000.0).round())),
                        ("high", threshold((t.high / factor * 1000.0).round())),
                        ("unit", V::from("mg".to_string())),
                    ],
                ));
            }
        }
    }
    if matches!(
        standard.rating,
        Rating::Claims {} | Rating::TrafficLight { .. }
    ) {
        let mut parts = Vec::new();
        for claim in standard.claims.iter().filter(|c| c.per == "100g") {
            if !names.contains(&Some(claim.nutrient.as_str())) {
                continue;
            }
            let Some(name) = try_say(lang, &format!("nutrition-claim-{}", claim.claim)) else {
                continue;
            };
            // a claim written for sodium reads as salt on the salt card
            let as_salt = canon == "salt" && claim.nutrient == "sodiumContent";
            let convert = |v: f64| {
                if as_salt {
                    to_micrograms(v, &claim.unit).map_or(v, |ug| ug / 1e6 * factor)
                } else {
                    v
                }
            };
            let unit = if as_salt { "g" } else { claim.unit.as_str() };
            if let (true, Some(max)) = (claim.claim.starts_with("low-"), claim.max) {
                parts.push(say(
                    lang,
                    "nutrition-help-rating-claim-max",
                    &[
                        ("name", V::from(name)),
                        ("amount", threshold(convert(max))),
                        ("unit", V::from(unit.to_string())),
                    ],
                ));
            } else if let Some(min) = claim.min {
                parts.push(say(
                    lang,
                    "nutrition-help-rating-claim-min",
                    &[
                        ("name", V::from(name)),
                        ("amount", threshold(convert(min))),
                        ("unit", V::from(unit.to_string())),
                    ],
                ));
            }
        }
        return (!parts.is_empty()).then(|| parts.join(" "));
    }
    if let Rating::PercentDv {
        low_percent,
        high_percent,
    } = &standard.rating
    {
        let (low, high) = (V::from(*low_percent), V::from(*high_percent));
        for name in names.into_iter().flatten() {
            // The FDA's own definition, for every nutrient it names: it does not say which to
            // choose, so neither does the text.
            if standard.direction.limit.iter().any(|n| n == name)
                || standard.direction.encourage.iter().any(|n| n == name)
            {
                return Some(say(
                    lang,
                    "nutrition-help-rating-dv",
                    &[("low", low), ("high", high)],
                ));
            }
        }
        if names
            .into_iter()
            .flatten()
            .all(|n| standard.intake(n).is_none())
        {
            return Some(l_none(lang));
        }
    }
    None
}

fn l_none(lang: &LanguageIdentifier) -> String {
    crate::web::i18n::LOCALES.lookup(lang, "nutrition-help-rating-dv-none")
}

/// The bubbles, as JSON for the page's script.
fn tips_json(layout: &Layout<'_>) -> String {
    use fluent::FluentValue as V;
    let (standard, lang) = (layout.standard, layout.lang);
    let standard_name = layout.l(&format!("standard-{}", standard.id));
    let reference_amount =
        |amount: f64, unit: &str| V::from(amount_text(amount, unit, &layout.separator));
    let mut tips: BTreeMap<String, Tip> = BTreeMap::new();
    for entry in layout.entries {
        let Some(canon) = entry.canon() else { continue };
        let slug = if canon == "calories" {
            Some("energy")
        } else {
            nutrient_label_key(canon).and_then(|key| key.strip_prefix("nutrition-"))
        };
        let part =
            |what: &str| slug.and_then(|s| try_say(lang, &format!("nutrition-help-{s}-{what}")));
        let source = match slug.and_then(|s| try_say(lang, &format!("nutrition-help-{s}-source"))) {
            Some(source) => say(
                lang,
                "nutrition-help-source",
                &[("source", V::from(source))],
            ),
            None => layout.l("nutrition-help-source-todo"),
        };
        let reference = match (canon, standard.intake(canon)) {
            ("calories", _) => say(
                lang,
                "nutrition-help-reference",
                &[
                    ("standard", V::from(standard_name.clone())),
                    ("amount", reference_amount(standard.energy_kcal, "kcal")),
                ],
            ),
            (_, Some(intake)) => say(
                lang,
                "nutrition-help-reference",
                &[
                    ("standard", V::from(standard_name.clone())),
                    ("amount", reference_amount(intake.amount, &intake.unit)),
                ],
            ),
            _ => say(
                lang,
                "nutrition-help-reference-none",
                &[("standard", V::from(standard_name.clone()))],
            ),
        };
        let pct = if canon == "calories" {
            (entry.unit == "kcal").then_some(entry.per_serving / standard.energy_kcal * 100.0)
        } else {
            standard
                .share_of(canon, entry.per_serving, &entry.unit)
                .map(|s| s * 100.0)
        };
        let amount = layout.text(entry, entry.per_serving);
        let recipe = match pct {
            Some(p) => say(
                lang,
                "nutrition-help-recipe-pct",
                &[("amount", V::from(amount)), ("pct", V::from(p.round()))],
            ),
            None => say(
                lang,
                "nutrition-help-recipe",
                &[("amount", V::from(amount))],
            ),
        };
        tips.insert(
            canon.to_string(),
            Tip {
                title: capitalize(&layout.label_of(entry)),
                what: part("what"),
                usage: part("use"),
                whereabouts: part("where"),
                source,
                reference,
                rating: rating_line(layout, canon),
                recipe,
            },
        );
    }
    let labels = serde_json::json!({
        "what": layout.l("nutrition-help-what"),
        "use": layout.l("nutrition-help-use"),
        "where": layout.l("nutrition-help-where"),
    });
    // `<` is escaped so no text can close the script element it is written in
    serde_json::json!({ "labels": labels, "tips": tips })
        .to_string()
        .replace('<', "\\u003c")
}

/// Builds the panel from `nutrition:` (a mapping of numeric values per
/// serving). `base` is the servings the recipe was written for and `chosen`
/// the servings the page is scaled to. Returns `None` when `nutrition:` is
/// not a mapping or holds no numeric value, so the list form keeps its
/// plain family line.
pub fn build_nutrition_panel(
    nutrition: Option<&serde_yaml::Value>,
    weight: Option<&serde_yaml::Value>,
    servings: Option<(f64, f64)>,
    lang: &LanguageIdentifier,
    standard: &Standard,
) -> Option<NutritionPanel> {
    let mapping = nutrition?.as_mapping()?;
    // The weight is that of the whole recipe: it only means something next to
    // the number of servings it makes.
    let weight = servings.and_then(|(base, _)| match weight {
        Some(weight) => parse_weight_grams(weight),
        None => serving_grams(mapping).map(|grams| grams * base),
    });
    let per_serving_only = servings.is_none();
    let (base, chosen) = servings.unwrap_or((1.0, 1.0));
    let renderer = NutritionRenderer;
    let prepared = prepare(mapping, standard);
    if prepared.entries.is_empty() {
        return None;
    }
    let layout = Layout {
        standard,
        entries: &prepared.entries,
        separator: decimal_separator(lang),
        weight,
        base,
        chosen,
        per_serving_only,
        lang,
    };
    let l = |key: &str| layout.l(key);

    let rows = table_rows(&layout);

    // The donut and its slices, for the servings chosen.
    let ring = ring_of(&prepared.entries, standard);
    // The same slices for the servings chosen (the page's donut) and for one serving (the
    // bubble of the chip, which gives the energy of one serving too).
    let macro_lines = |servings: f64| -> Vec<MacroLine> {
        slices(standard)
            .into_iter()
            .filter_map(|(kind, name)| {
                let entry = prepared.entries.iter().find(|e| e.canon() == Some(name))?;
                Some(MacroLine {
                    kind: kind.to_string(),
                    label: capitalize(&layout.label_of(entry)),
                    amount: layout.text(entry, entry.per_serving * servings),
                    pct: ring.as_ref().map(|(_, p)| macro_percent(p, kind)),
                })
            })
            .collect()
    };
    let macros = macro_lines(chosen);
    let macros_per_serving = macro_lines(1.0);

    let cards = cards_of(&layout, &renderer);

    // The legend lists the ratings the standard can give, once each, and greys those no card has. It
    // says what the scheme says, in its words: the traffic lights are the UK's, the 5 % and the
    // 20 % are the FDA's, a claim is the EU's. None of them says what is good for health.
    let legend: Vec<LegendItem> = if cards.is_empty() {
        Vec::new()
    } else {
        // What "neutral" means: no claim earned under the EU, nothing rated without a weight
        // where a rating is per 100 g, no threshold otherwise.
        let unrated = match (&standard.rating, weight.is_some()) {
            (Rating::Claims {} | Rating::TrafficLight { .. }, false) => {
                "nutrition-legend-no-weight"
            }
            (Rating::Claims {}, true) => "nutrition-legend-no-claim",
            _ => "nutrition-legend-unrated",
        };
        let items: Vec<(&str, String)> = match &standard.rating {
            Rating::Claims {} => vec![
                ("claim", l("nutrition-legend-claim")),
                ("neutral", l(unrated)),
            ],
            Rating::PercentDv {
                low_percent,
                high_percent,
            } => vec![
                (
                    "dv-low",
                    say(
                        lang,
                        "nutrition-legend-dv-low",
                        &[("percent", fluent::FluentValue::from(*low_percent))],
                    ),
                ),
                (
                    "dv-high",
                    say(
                        lang,
                        "nutrition-legend-dv-high",
                        &[("percent", fluent::FluentValue::from(*high_percent))],
                    ),
                ),
                ("neutral", l(unrated)),
            ],
            _ => vec![
                ("low", l("nutrition-legend-low")),
                ("mid", l("nutrition-legend-medium")),
                ("high", l("nutrition-legend-high")),
                ("claim", l("nutrition-legend-claim")),
                ("neutral", l(unrated)),
            ],
        };
        items
            .into_iter()
            .map(|(swatch, word)| LegendItem {
                level: swatch.to_string(),
                word,
                used: cards.iter().any(|c: &NutrientCard| c.level == swatch),
            })
            .collect()
    };
    // What the legend title says depends on how the standard rates.
    let legend_label = match standard.rating {
        Rating::Claims {} => l("nutrition-legend-claims"),
        Rating::PercentDv { .. } => l("nutrition-legend-dv"),
        _ => l("nutrition-legend-traffic"),
    };

    let energy = energy_per_serving(&prepared.entries, standard);
    Some(NutritionPanel {
        title: l("nutrition-title"),
        per_serving_label: l("nutrition-per-serving"),
        per_100g_label: l("nutrition-per-100g"),
        whole_recipe_label: l("nutrition-whole-recipe"),
        of_which: l("nutrition-of-which"),
        legend_label,
        legend,
        for_label: l("nutrition-for"),
        full_table_label: l("nutrition-more-info"),
        collapse_all_label: l("nutrition-collapse-all"),
        expand_all_label: l("nutrition-expand-all"),
        fold_label: l("nutrition-fold"),
        picks: crate::util::format::reference::standards()
            .values()
            .map(|s| NutritionPick {
                id: s.id.clone(),
                name: l(&format!("standard-{}", s.id)),
                selected: s.id == standard.id,
            })
            .chain(std::iter::once(NutritionPick {
                id: crate::web::language::ESSENTIAL.to_string(),
                name: l("standard-essential"),
                selected: false,
            }))
            .collect(),
        essential: false,
        pick_label: l("nutrition-pick-label"),
        well_present: well_present(&layout, &renderer),
        tips_json: tips_json(&layout),
        notes: text_notes(mapping)
            .into_iter()
            .map(|(field, text)| NutritionNote {
                label: capitalize(&readable(&field)),
                text,
            })
            .collect(),
        servings: fmt_unknown(chosen).replace('.', &layout.separator),
        has_100g: weight.is_some(),
        per_serving_only,
        kcal_total: energy.map(|e| format!("{:.0}", e * chosen)),
        kcal_per_serving: energy.map(|e| format!("{e:.0}")),
        ring: ring.map(|(arcs, _)| arcs),
        macros,
        macros_per_serving,
        cards,
        rows,
    })
}

/// What the recipe page shows of the nutrition when the table has a page of its own: the energy of
/// a serving and the worst rating of the cards, in the words of the scheme that rates them. Only a
/// traffic light has a colour (the UK's own); a share of the daily value is told by its word alone,
/// and under the EU's claims nothing is rated worse than another, so the chip counts the nutrients
/// that are well present instead.
pub fn link_of(family: &str, panel: &NutritionPanel, lang: &LanguageIdentifier) -> FamilyLink {
    let l = |key: &str| say(lang, key, &[]);
    // A scheme with colours of its own gives `low`, `mid` or `high` to a card.
    let coloured = panel
        .cards
        .iter()
        .any(|c| matches!(c.level.as_str(), "low" | "mid" | "high"));
    let is_high = |level: &str| matches!(level, "high" | "dv-high");
    let mut flagged: Vec<&NutrientCard> = panel
        .cards
        .iter()
        .filter(|c| matches!(c.level.as_str(), "mid" | "high" | "dv-high"))
        .collect();
    // The worst first, the others in the order of the cards.
    flagged.sort_by_key(|c| !is_high(&c.level));
    let rated_low = panel.cards.iter().filter(|c| c.level == "low").count();
    let well = panel.well_present.as_ref().map_or(0, |wp| wp.tiles.len());

    // The colour of the chip: the traffic light's, or none.
    let level = if !coloured {
        if well > 0 {
            "neutral"
        } else {
            ""
        }
    } else if flagged.iter().any(|c| is_high(&c.level)) {
        "high"
    } else if !flagged.is_empty() {
        "mid"
    } else if rated_low > 0 {
        "low"
    } else if well > 0 {
        "neutral"
    } else {
        ""
    };
    // As many nutrients as there are at the worst level: one is named, several are counted.
    let worst = flagged.first().map(|c| c.level.clone());
    let at_worst: Vec<&&NutrientCard> = flagged
        .iter()
        .filter(|c| Some(&c.level) == worst.as_ref())
        .collect();
    let status = if !at_worst.is_empty() {
        let word = at_worst
            .first()
            .and_then(|c| c.word.clone())
            .unwrap_or_default();
        Some(match at_worst.as_slice() {
            [only] => say(
                lang,
                "nutrition-chip-one",
                &[
                    ("nutrient", fluent::FluentValue::from(only.label.clone())),
                    ("word", fluent::FluentValue::from(word)),
                ],
            ),
            many => say(
                lang,
                "nutrition-chip-many",
                &[
                    ("count", fluent::FluentValue::from(many.len())),
                    ("word", fluent::FluentValue::from(word)),
                ],
            ),
        })
    } else if level == "low" {
        Some(l("nutrition-chip-all-low"))
    } else if well > 0 {
        Some(say(
            lang,
            "nutrition-chip-well-present",
            &[("count", fluent::FluentValue::from(well))],
        ))
    } else {
        None
    };

    // The bubble gives everything for one serving, the energy of the chip included: the
    // grams of the slices and the kcal are then to be read together.
    let header = panel.per_serving_label.clone();

    FamilyLink {
        family: family.to_lowercase(),
        title: panel.title.clone(),
        uses_weight: panel.has_100g,
        kcal: panel.kcal_per_serving.clone().or(panel.kcal_total.clone()),
        ring: panel.ring.clone(),
        level: level.to_string(),
        status,
        header,
        macros: panel.macros_per_serving.clone(),
        flagged_title: l(if coloured {
            "nutrition-chip-worth"
        } else {
            "nutrition-chip-worth-high"
        }),
        rest: (coloured && !flagged.is_empty() && rated_low > 0).then(|| l("nutrition-chip-rest")),
        flagged: flagged
            .iter()
            .map(|c| FlaggedLine {
                label: c.label.clone(),
                value: c.value.clone(),
                word: c.word.clone().unwrap_or_default(),
                // Only a traffic light has a colour; a share of the daily value has none.
                level: if coloured {
                    c.level.clone()
                } else {
                    String::new()
                },
            })
            .collect(),
        open_label: l("nutrition-chip-open"),
    }
}

/// What a recipe card shows: the chip of the recipe page, in little: the energy of a serving and the
/// worst rating of the standard in use, with the donut when the recipe gives all three macros.
/// `None` unless `nutrition:` is a mapping that gives an energy, so the card keeps the plain kcal
/// badge of the list form.
pub fn build_list_nutrition(
    metadata: &cooklang_find::Metadata,
    lang: &LanguageIdentifier,
    standard: &Standard,
) -> Option<ListNutrition> {
    let value = metadata.get("nutrition")?;
    value.as_mapping()?;
    // The rating of a card does not depend on the servings chosen, only on the recipe's own.
    let servings = metadata
        .get("servings")
        .and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        })
        .filter(|&n| n > 0)
        .map(|n| (n as f64, n as f64));
    let panel = build_nutrition_panel(
        Some(value),
        metadata.get("weight"),
        servings,
        lang,
        standard,
    )?;
    let link = link_of("nutrition", &panel, lang);
    Some(ListNutrition {
        kcal: link.kcal?,
        arcs: link.ring.unwrap_or_default(),
        level: link.level,
        status: link.status,
        title: link.title,
        per_serving: crate::web::i18n::LOCALES.lookup(lang, "nutrition-per-serving"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::format::reference::standard;

    fn yaml(s: &str) -> serde_yaml::Value {
        serde_yaml::from_str(s).unwrap()
    }

    fn eu() -> &'static Standard {
        standard("eu").unwrap()
    }

    fn panel(
        nutrition: &str,
        weight: Option<&str>,
        servings: Option<(f64, f64)>,
        which: &str,
    ) -> NutritionPanel {
        let nutrition = yaml(nutrition);
        let weight = weight.map(yaml);
        build_nutrition_panel(
            Some(&nutrition),
            weight.as_ref(),
            servings,
            &LanguageIdentifier::default(),
            standard(which).unwrap(),
        )
        .unwrap()
    }

    fn row<'a>(panel: &'a NutritionPanel, key: &str) -> &'a NutritionRow {
        panel
            .rows
            .iter()
            .find(|r| r.key == key)
            .unwrap_or_else(|| panic!("no row {key}"))
    }

    #[test]
    fn a_field_that_holds_words_is_shown_as_a_note_not_lost() {
        let p = panel(
            "calories: 300\nservingSize: 1 bowl\n.secret: hidden\nfatContent: 10\nnotes: 7 g",
            None,
            Some((1.0, 1.0)),
            "eu",
        );
        let notes: Vec<(&str, &str)> = p
            .notes
            .iter()
            .map(|n| (n.label.as_str(), n.text.as_str()))
            .collect();
        // an amount stays in the table, a hidden key stays hidden
        assert_eq!(notes, vec![("Serving size", "1 bowl")]);
        assert_eq!(readable("serving_size"), "serving size");
        assert_eq!(readable("servingSize"), "serving size");
    }

    #[test]
    fn weight_forms() {
        assert_eq!(parse_weight_grams(&yaml("900")), Some(900.0));
        assert_eq!(parse_weight_grams(&yaml("\"900g\"")), Some(900.0));
        assert_eq!(parse_weight_grams(&yaml("\"0.9 kg\"")), Some(900.0));
        assert_eq!(parse_weight_grams(&yaml("\"2 cups\"")), None);
        assert_eq!(parse_weight_grams(&yaml("0")), None);
    }

    #[test]
    fn total_follows_servings_and_100g_does_not() {
        // Written for 4 servings of 200 kcal, weighing 800 g in all.
        let base = panel(
            "kcal: 200\nproteins: 5",
            Some("800g"),
            Some((4.0, 4.0)),
            "eu",
        );
        let scaled = panel(
            "kcal: 200\nproteins: 5",
            Some("800g"),
            Some((4.0, 6.0)),
            "eu",
        );
        let energy = row(&base, "calories");
        assert_eq!(energy.per_serving, "200 kcal");
        assert_eq!(energy.total, "800 kcal");
        assert_eq!(row(&scaled, "calories").total, "1200 kcal");
        // 4 x 200 kcal over 800 g = 100 kcal per 100 g, at any scale.
        assert_eq!(energy.per_100g.as_deref(), Some("100 kcal"));
        assert_eq!(row(&scaled, "calories").per_100g, energy.per_100g);
        assert_eq!(scaled.kcal_total.as_deref(), Some("1200"));
        assert_eq!(scaled.kcal_per_serving.as_deref(), Some("200"));
    }

    #[test]
    fn rows_follow_the_tree_of_the_standard_and_the_decimals_of_the_table() {
        // Written out of order, with a sub-nutrient and a salt value.
        let p = panel(
            "salt: 0.05\nsaturated-fat: 7.6\nlipids: 12.1\nkcal: 110.6",
            None,
            Some((1.0, 1.0)),
            "eu",
        );
        let keys: Vec<&str> = p.rows.iter().map(|r| r.key.as_str()).collect();
        // energy, the macronutrients family and what is under it, then the other components
        assert_eq!(
            keys,
            [
                "calories",
                "macronutrients",
                "fatContent",
                "saturatedFatContent",
                "other",
                "salt"
            ]
        );
        let amounts: Vec<&str> = p
            .rows
            .iter()
            .filter(|r| !r.fam)
            .map(|r| r.per_serving.as_str())
            .collect();
        assert_eq!(amounts, ["111 kcal", "12.1 g", "7.6 g", "0.05 g"]);
        assert!(row(&p, "saturatedFatContent").sub && !row(&p, "fatContent").sub);
        assert!(row(&p, "saturatedFatContent").part && !row(&p, "fatContent").part);
    }

    #[test]
    fn the_fibre_sits_where_the_standard_puts_it() {
        let recipe = "carbohydrateContent: 58\nsugarContent: 7.5\nfiberContent: 14.5\nproteinContent: 38\nfatContent: 36";
        let in_eu = panel(recipe, None, Some((1.0, 1.0)), "eu");
        let in_us = panel(recipe, None, Some((1.0, 1.0)), "us");
        // next to the carbohydrates in the EU, a part of them in the US
        assert_eq!(
            row(&in_eu, "fiberContent").depth,
            row(&in_eu, "carbohydrateContent").depth
        );
        assert!(!row(&in_eu, "fiberContent").part);
        assert_eq!(
            row(&in_us, "fiberContent").depth,
            row(&in_us, "carbohydrateContent").depth + 1
        );
        assert!(row(&in_us, "fiberContent").part);
        // and it follows the carbohydrates when a slice of the donut is picked
        assert_eq!(row(&in_us, "fiberContent").group, "carb");
        assert_eq!(row(&in_eu, "fiberContent").group, "other");
    }

    #[test]
    fn carbohydrates_are_shown_without_the_fibre_where_the_norm_gives_them_so() {
        let recipe = "carbohydrateContent: 58\nfiberContent: 14.5";
        let eu = panel(recipe, None, Some((1.0, 1.0)), "eu");
        let us = panel(recipe, None, Some((1.0, 1.0)), "us");
        assert_eq!(row(&eu, "carbohydrateContent").per_serving, "43.5 g");
        assert_eq!(row(&us, "carbohydrateContent").per_serving, "58.0 g");
    }

    #[test]
    fn the_percentages_use_the_reference_intakes_of_the_standard() {
        let recipe = "calcium: 142\nvitaminD: 12.5\ncholesterolContent: 78";
        let eu = panel(recipe, None, Some((1.0, 1.0)), "eu");
        let us = panel(recipe, None, Some((1.0, 1.0)), "us");
        // 142 mg of 800 mg in the EU, of 1300 mg in the US
        assert_eq!(row(&eu, "calcium").pct, Some(18));
        assert_eq!(row(&us, "calcium").pct, Some(11));
        assert_eq!(row(&eu, "vitaminD").pct, Some(250));
        assert_eq!(row(&us, "vitaminD").pct, Some(63));
        // the EU has no reference for cholesterol, the US has
        assert_eq!(row(&eu, "cholesterolContent").pct, None);
        assert_eq!(row(&us, "cholesterolContent").pct, Some(26));
    }

    #[test]
    fn the_label_gives_salt_or_sodium_and_the_other_follows_from_the_factor() {
        // a recipe that gives salt, read by a norm that declares sodium: 1,4 g of salt is 560 mg
        let us = panel("salt: 1.4", None, Some((1.0, 1.0)), "us");
        assert_eq!(row(&us, "sodiumContent").per_serving, "560 mg");
        assert_eq!(row(&us, "salt").per_serving, "1.40 g");
        // and the other way round
        let eu = panel("sodiumContent: 560", None, Some((1.0, 1.0)), "eu");
        assert_eq!(row(&eu, "salt").per_serving, "1.40 g");
    }

    #[test]
    fn a_family_adds_up_what_is_directly_under_it() {
        let p = panel(
            "fatContent: 36\ncarbohydrateContent: 58\nproteinContent: 38\ncalcium: 142\nvitaminD: 12.5\nsalt: 1.4",
            None,
            Some((1.0, 1.0)),
            "us",
        );
        // macronutrients: fat + carbohydrates + proteins, in grams
        assert_eq!(row(&p, "macronutrients").per_serving, "132.0 g");
        // the other components: the salt alone, in its own unit
        assert_eq!(row(&p, "other").per_serving, "1.40 g");
        // minerals and vitamins add up to nothing worth saying
        assert_eq!(row(&p, "minerals").per_serving, "");
        assert_eq!(row(&p, "vitamins").per_serving, "");
        // only a row with something under it can be folded
        assert!(row(&p, "macronutrients").foldable && !row(&p, "carbohydrateContent").foldable);
    }

    #[test]
    fn what_the_tree_does_not_know_follows_in_a_family_of_its_own() {
        let p = panel("kcal: 100\nmystery: 3", None, Some((1.0, 1.0)), "eu");
        let last = p.rows.last().unwrap();
        assert_eq!(last.label, "mystery");
        assert!(last.sub && last.depth == 1);
        assert!(p.rows[p.rows.len() - 2].fam);
    }

    #[test]
    fn bare_numbers_are_in_the_unit_of_their_key() {
        let recipe = "calories: 185\nfatContent: 1.54\nsaturatedFatContent: 0.205\nunsaturatedFatContent: 0.722\nmonounsaturatedFatContent: 0.269\npolyunsaturatedFatContent: 0.453";
        let p = panel(recipe, None, Some((1.0, 1.0)), "eu");
        assert_eq!(row(&p, "calories").per_serving, "185 kcal");
        assert_eq!(row(&p, "fatContent").per_serving, "1.5 g");
        assert_eq!(row(&p, "saturatedFatContent").per_serving, "0.2 g");
        assert_eq!(row(&p, "polyunsaturatedFatContent").per_serving, "0.5 g");
    }

    #[test]
    fn values_written_with_a_unit_are_converted_before_any_figure() {
        // as an importer writes them, and sodium given in grams
        let recipe =
            "calories: 1255 kJ\nfat: 20000 mg\ncarbohydrates: 30 g\nprotein: 10 g\nsodium: 0.4 g";
        let p = panel(recipe, Some("200g"), Some((2.0, 2.0)), "eu");
        assert_eq!(row(&p, "calories").per_serving, "300 kcal");
        assert_eq!(row(&p, "fatContent").per_serving, "20.0 g");
        assert_eq!(row(&p, "fatContent").total, "40.0 g");
        assert_eq!(row(&p, "fatContent").per_100g.as_deref(), Some("20.0 g"));
        assert_eq!(row(&p, "sodiumContent").per_serving, "400 mg");
        // the salt the EU declares follows from the converted sodium
        assert_eq!(row(&p, "salt").per_serving, "1.00 g");
        assert!(p.ring.is_some());
    }

    #[test]
    fn a_nutrient_outside_the_tree_is_named_like_the_others() {
        // the US tree has no fluoride
        let p = panel("fluoride: 0.1", None, Some((1.0, 1.0)), "us");
        assert_eq!(p.rows.last().unwrap().label, "Fluoride");
    }

    #[test]
    fn decimals_follow_the_language() {
        let nutrition = yaml("fat: 12.5\ncarbs: 30\nproteins: 4.2\nsalt: 1.4");
        let lang: LanguageIdentifier = "fr-FR".parse().unwrap();
        let p =
            build_nutrition_panel(Some(&nutrition), None, Some((1.0, 1.0)), &lang, eu()).unwrap();
        assert_eq!(row(&p, "fatContent").per_serving, "12,5 g");
        assert_eq!(row(&p, "macronutrients").per_serving, "46,7 g");
        assert!(p.macros.iter().any(|m| m.amount == "12,5 g"));
        assert!(p.tips_json.contains("1,40 g"), "{}", p.tips_json);
        // the donut is drawn with numbers a browser reads
        assert!(p.ring.unwrap().iter().all(|a| !a.dasharray.contains(',')));
    }

    #[test]
    fn the_ring_shares_add_up_to_one_hundred() {
        // Butter-like: nearly all fat.
        let shares = energy_shares(0.5, 12.1, 0.5, (4.0, 9.0, 4.0)).unwrap();
        assert!((shares.iter().sum::<f64>() - 100.0).abs() < 1e-9);
        assert_eq!(percents(shares), [2, 96, 2]);
        let arcs = ring_arcs(shares);
        assert_eq!(
            arcs.iter().map(|a| a.kind.as_str()).collect::<Vec<_>>(),
            ["carb", "fat", "prot"]
        );
        // the thin carbohydrate slice keeps half its length, centred on its place
        assert!(shares[0] < 2.0 * RING_GAP);
        let half = shares[0] / 2.0;
        assert_eq!(arcs[0].dasharray, format!("{half:.2} {:.2}", 100.0 - half));
        assert_eq!(arcs[0].dashoffset, format!("{:.2}", 25.0 - half / 2.0));
        // the others give up the gap, half on each side
        assert_eq!(
            arcs[1].dasharray,
            format!(
                "{:.2} {:.2}",
                shares[1] - RING_GAP,
                100.0 - shares[1] + RING_GAP
            )
        );
        assert_eq!(
            arcs[1].dashoffset,
            format!("{:.2}", 25.0 - shares[0] - RING_GAP / 2.0)
        );
    }

    #[test]
    fn a_ring_of_one_slice_has_no_gap() {
        let arcs = ring_arcs([0.0, 100.0, 0.0]);
        assert_eq!(arcs[1].dasharray, "100.00 0.00");
        assert_eq!(arcs[1].dashoffset, "25.00");
    }

    #[test]
    fn the_energy_factors_come_from_the_standard() {
        // the EU gives 9, 4 and 4 kcal per gram; the US file gives none: the Atwater factors stand in
        assert_eq!(kcal_per_gram(eu(), "fat"), 9.0);
        assert_eq!(kcal_per_gram(eu(), "carb"), 4.0);
        assert!(standard("us").unwrap().energy_factors.is_empty());
        assert_eq!(kcal_per_gram(standard("us").unwrap(), "fat"), 9.0);
    }

    #[test]
    fn cards_are_the_standards_and_are_coloured_by_its_rating() {
        let recipe = "saturatedFatContent: 6.2\nsugarContent: 7.5\nfiberContent: 14.5\nsalt: 1.4";
        let weight = Some("720g");
        let servings = Some((2.0, 2.0));
        let level = |p: &NutritionPanel, label: &str| {
            p.cards
                .iter()
                .find(|c| c.label.to_lowercase().contains(label))
                .map(|c| c.level.clone())
        };
        let uk = panel(recipe, weight, servings, "uk");
        // 1.7 g per 100 g is amber, but 6.2 g in a 360 g portion is 31 % of the 20 g intake: the
        // FSA makes a portion over 100 g red from 30 %
        assert_eq!(level(&uk, "saturated").as_deref(), Some("high"));
        assert_eq!(level(&uk, "sugar").as_deref(), Some("low"));
        let eu = panel(recipe, weight, servings, "eu");
        assert_eq!(level(&eu, "saturated").as_deref(), Some("neutral"));
        // a claim earned is marked, not called good
        assert_eq!(level(&eu, "sugar").as_deref(), Some("claim"));
        let us = panel(recipe, weight, servings, "us");
        // the FDA's 20 % of the daily value: a share of the daily value has no colour of approval
        assert_eq!(level(&us, "saturated").as_deref(), Some("dv-high"));
        assert_eq!(level(&us, "fib").as_deref(), Some("dv-high"));
        // the US card is the sodium, not the salt
        assert!(level(&us, "sodium").is_some() && level(&us, "salt").is_none());
        assert!(level(&eu, "salt").is_some() && level(&eu, "sodium").is_none());
    }

    #[test]
    fn a_weight_that_may_group_thousands_is_not_guessed() {
        let weight = |text: &str| parse_weight_grams(&serde_yaml::Value::String(text.into()));
        assert_eq!(weight("1,200 g"), None);
        assert_eq!(weight("1,5 kg"), Some(1500.0));
        assert_eq!(weight("900 g"), Some(900.0));
        assert_eq!(parse_weight_grams(&yaml(".inf")), None);
        assert_eq!(parse_weight_grams(&yaml("-300")), None);
    }

    #[test]
    fn a_card_shows_the_figure_its_rating_is_made_on() {
        let recipe = "sodiumContent: 1206\nsaturatedFatContent: 6.2";
        let value = |p: &NutritionPanel, key: &str| {
            p.cards
                .iter()
                .find(|c| c.key == key)
                .map(|c| c.value.clone())
        };
        // the US rates the share of the daily value in one serving: 4 servings, 302 mg each
        let us = panel(recipe, Some("800g"), Some((4.0, 4.0)), "us");
        assert_eq!(value(&us, "sodiumContent").as_deref(), Some("1206 mg"));
        // (the figures are per serving in the file: 1206 mg per serving, not per recipe)
        let uk = panel(
            "saturatedFatContent: 6.2",
            Some("800g"),
            Some((4.0, 4.0)),
            "uk",
        );
        // the UK rates per 100 g: 6.2 g x 4 / 800 g
        assert_eq!(value(&uk, "saturatedFatContent").as_deref(), Some("3.1 g"));
        // without a weight, per serving
        let none = panel("saturatedFatContent: 6.2", None, Some((4.0, 4.0)), "uk");
        assert_eq!(
            value(&none, "saturatedFatContent").as_deref(),
            Some("6.2 g")
        );
    }

    #[test]
    fn the_legend_says_why_a_card_is_not_rated() {
        let recipe = "fiberContent: 1\nsaturatedFatContent: 1";
        let lang: LanguageIdentifier = "en-US".parse().unwrap();
        let word = |id: &str, weight: Option<&str>| {
            let p = panel(recipe, weight, Some((1.0, 1.0)), id);
            p.legend
                .iter()
                .find(|i| i.level == "neutral")
                .unwrap()
                .word
                .clone()
        };
        let say = |key: &str| crate::web::i18n::LOCALES.lookup(&lang, key);
        assert_eq!(word("eu", Some("500g")), say("nutrition-legend-no-claim"));
        assert_eq!(word("eu", None), say("nutrition-legend-no-weight"));
        assert_eq!(word("uk", None), say("nutrition-legend-no-weight"));
        assert_eq!(word("us", None), say("nutrition-legend-unrated"));
    }

    #[test]
    fn the_legend_lists_what_the_standard_can_give_and_greys_what_no_card_has() {
        let recipe = "saturatedFatContent: 7\nsugarContent: 0.5\nstarchContent: 3";
        let uk = panel(recipe, Some("100g"), Some((1.0, 1.0)), "uk");
        let used = |p: &NutritionPanel| -> Vec<(String, bool)> {
            p.legend.iter().map(|i| (i.level.clone(), i.used)).collect()
        };
        // the UK can give all four; saturated fat 7 g per 100 g is high, sugars 0.5 g low, starch has no threshold
        assert_eq!(
            used(&uk),
            [
                ("low".into(), true),
                ("mid".into(), false),
                ("high".into(), true),
                ("claim".into(), false),
                ("neutral".into(), true)
            ]
        );
        // Without a weight every per-100 g rating is neutral: the legend is still there, only the blue is in use.
        let none = panel(recipe, None, Some((1.0, 1.0)), "uk");
        assert_eq!(none.legend.len(), 5);
        assert_eq!(none.legend.iter().filter(|i| i.used).count(), 1);
        // the EU marks a claim earned and nothing else: no amber, no red
        let eu = panel(recipe, Some("100g"), Some((1.0, 1.0)), "eu");
        let levels: Vec<&str> = eu.legend.iter().map(|i| i.level.as_str()).collect();
        assert_eq!(levels, ["claim", "neutral"]);
        // each standard says in its own words how it rates
        let us = panel(recipe, Some("100g"), Some((1.0, 1.0)), "us");
        assert_ne!(eu.legend_label, uk.legend_label);
        assert_ne!(us.legend_label, uk.legend_label);
    }

    #[test]
    fn a_low_rating_and_a_claim_earned_are_two_entries_and_the_claim_is_not_green() {
        // sugars 0.5 g per 100 g is a green light, fibre 8 g per 100 g earns a claim: two different
        // things, so two entries, and the claim has no colour of a traffic light
        let p = panel(
            "sugarContent: 0.5\nfiberContent: 8",
            Some("100g"),
            Some((1.0, 1.0)),
            "uk",
        );
        assert!(p.legend.iter().find(|i| i.level == "low").unwrap().used);
        assert!(p.legend.iter().find(|i| i.level == "claim").unwrap().used);
        let fibre = p.cards.iter().find(|c| c.key == "fiberContent").unwrap();
        assert_eq!(fibre.level, "claim");
    }

    #[test]
    fn what_a_card_or_a_chip_says_is_never_a_verdict_on_health() {
        // The words are the scheme's own (low, medium, high, a claim earned). A word that judges
        // the food is an editorial position, which belongs to no standard file.
        let lang = LanguageIdentifier::default();
        for key in [
            "nutrition-rating-low",
            "nutrition-rating-medium",
            "nutrition-rating-high",
            "nutrition-rating-claim",
            "nutrition-legend-low",
            "nutrition-legend-medium",
            "nutrition-legend-high",
            "nutrition-legend-claim",
            "nutrition-legend-traffic",
            "nutrition-legend-dv-low",
            "nutrition-legend-dv-high",
            "nutrition-chip-all-low",
            "nutrition-chip-worth",
            "nutrition-chip-worth-high",
            "nutrition-chip-rest",
            "nutrition-help-rating-traffic",
        ] {
            let text = crate::web::i18n::LOCALES.lookup(&lang, key).to_lowercase();
            for word in ["good", "bad", "poor", "health", "fine", "worth a look"] {
                assert!(!text.contains(word), "{key}: {text}");
            }
        }
    }

    #[test]
    fn well_present_follows_the_rule_of_the_standard() {
        // vitamin D 12,5 µg and vitamin E 6,8 mg per serving of 360 g
        let recipe = "vitaminD: 12.5\nvitaminE: 6.8\ncalcium: 142\nsodiumContent: 560";
        let eu = panel(recipe, Some("720g"), Some((2.0, 2.0)), "eu");
        let wp = eu.well_present.expect("a vitamin is well present");
        let labels: Vec<&str> = wp.tiles.iter().map(|t| t.label.as_str()).collect();
        assert_eq!(labels, ["Vitamin D", "Vitamin E"]);
        // no weight: the EU's per-100 g rule gives nothing, the US's per-serving rule still does
        assert!(panel(recipe, None, Some((1.0, 1.0)), "eu")
            .well_present
            .is_none());
        let us = panel(recipe, None, Some((1.0, 1.0)), "us")
            .well_present
            .unwrap();
        assert!(us.tiles.iter().any(|t| t.label == "Vitamin D"));
        // what is to limit is never well present
        assert!(us
            .tiles
            .iter()
            .all(|t| !t.label.to_lowercase().contains("sodium")));
    }

    #[test]
    fn cards_are_neutral_without_a_weight_under_a_per_100g_rating() {
        let p = panel("sugars: 40", None, Some((1.0, 1.0)), "uk");
        assert_eq!(p.cards[0].level, "neutral");
        assert!(p.cards[0].word.is_none());
    }

    #[test]
    fn without_a_whole_number_of_servings_everything_is_per_serving() {
        // `servings: 10-12`: the weight of the whole recipe cannot give an amount per 100 g.
        let p = panel("kcal: 79\nproteins: 4.7", Some("325g"), None, "eu");
        assert!(p.per_serving_only && !p.has_100g);
        assert!(row(&p, "calories").per_100g.is_none());
        assert_eq!(p.kcal_total.as_deref(), Some("79"));
        assert_eq!(p.cards.len(), 0);
    }

    #[test]
    fn sub_nutrients_follow_their_macro_for_the_highlight() {
        let p = panel(
            "calories: 100\nfatContent: 5\nsaturatedFatContent: 2\nsugarContent: 1\nsalt: 0.1",
            None,
            Some((1.0, 1.0)),
            "eu",
        );
        assert_eq!(row(&p, "calories").group, "all");
        assert_eq!(row(&p, "fatContent").group, "fat");
        assert_eq!(row(&p, "saturatedFatContent").group, "fat");
        assert_eq!(row(&p, "sugarContent").group, "carb");
        let card_group = |label: &str| {
            p.cards
                .iter()
                .find(|c| c.label.to_lowercase().contains(label))
                .map(|c| c.group.as_str())
        };
        assert_eq!(card_group("saturated"), Some("fat"));
        assert_eq!(card_group("sugar"), Some("carb"));
        assert_eq!(card_group("salt"), Some("other"));
    }

    #[test]
    fn a_deeper_nutrient_is_indented_further_and_stays_in_its_slice() {
        let p = panel(
            "fatContent: 8\nunsaturatedFatContent: 5\nmonounsaturatedFatContent: 3\npolyunsaturatedFatContent: 2",
            None,
            Some((1.0, 1.0)),
            "eu",
        );
        let depths: Vec<u8> = p.rows.iter().filter(|r| !r.fam).map(|r| r.depth).collect();
        assert_eq!(depths, [1, 2, 3, 3]);
        assert!(p.rows.iter().filter(|r| !r.fam).all(|r| r.group == "fat"));
        // The cards follow: all of them under the fat slice of the donut.
        assert!(p.cards.iter().all(|c| c.group == "fat"));
    }

    #[test]
    fn a_serving_size_that_is_a_weight_stands_in_for_the_weight() {
        let with = |size: &str, weight, servings| {
            let nutrition = format!("kcal: 200\nserving size: {size}");
            panel(&nutrition, weight, servings, "eu")
        };
        let per_100g = |p: &NutritionPanel| row(p, "calories").per_100g.clone();
        for size in ["250 g", "250 grams"] {
            let p = with(size, None, Some((4.0, 6.0)));
            assert_eq!(per_100g(&p).as_deref(), Some("80 kcal"), "{size}");
            // it is said in words, not as a nutrient
            assert!(p.rows.iter().all(|r| r.key != "serving size"), "{size}");
            assert_eq!(p.notes[0].text, size);
        }
        // 4 x 200 kcal over 800 g
        let explicit = with("250 g", Some("800g"), Some((4.0, 4.0)));
        assert_eq!(per_100g(&explicit).as_deref(), Some("100 kcal"));
        let unreadable = with("250 g", Some("2 cups"), Some((4.0, 4.0)));
        assert_eq!(per_100g(&unreadable), None);

        for size in [
            "1 serving",
            "1 bowl",
            "1 cup (240 g)",
            "0 g",
            "\"250\"",
            "250",
        ] {
            let p = with(size, None, Some((4.0, 4.0)));
            assert_eq!(per_100g(&p), None, "{size}");
        }
        assert!(!with("250 g", None, None).has_100g);
    }

    #[test]
    fn a_serving_size_that_is_a_weight_gives_the_ratings_per_100g() {
        let p = panel(
            "sugars: 60\nservingSize: 200 g",
            None,
            Some((2.0, 2.0)),
            "uk",
        );
        assert_eq!(p.cards[0].level, "high");
    }

    #[test]
    fn no_weight_means_no_100g_column() {
        let p = panel("kcal: 200", None, Some((4.0, 4.0)), "eu");
        assert!(!p.has_100g);
        assert!(row(&p, "calories").per_100g.is_none());
        assert!(p.ring.is_none());
    }

    #[test]
    fn list_form_has_no_panel() {
        let nutrition = yaml("[\"258%kcal\"]");
        let lang = LanguageIdentifier::default();
        assert!(
            build_nutrition_panel(Some(&nutrition), None, Some((1.0, 1.0)), &lang, eu()).is_none()
        );
    }

    #[test]
    fn a_bubble_says_what_a_nutrient_is_and_where_the_text_comes_from() {
        let recipe = "saturatedFatContent: 6.2
vitaminD: 12.5
choline: 300
salt: 1.4
sodiumContent: 560";
        let tips = |which: &str| -> serde_json::Value {
            let p = panel(recipe, Some("720g"), Some((2.0, 2.0)), which);
            serde_json::from_str(&p.tips_json).unwrap()
        };
        let eu = tips("eu");
        let sat = &eu["tips"]["saturatedFatContent"];
        assert!(sat["what"].as_str().unwrap().contains("animal"));
        assert!(sat["source"].as_str().unwrap().contains("WHO"));
        // 6,2 g of 20 g is 31 % of the EU's reference intake
        assert!(sat["recipe"].as_str().unwrap().contains("31 %"), "{sat}");
        // a nutrient whose text has not been sourced yet says so and invents nothing
        let choline = &eu["tips"]["choline"];
        assert!(choline["what"].is_null());
        assert!(choline["source"]
            .as_str()
            .unwrap()
            .contains("to be documented"));
        // a vitamin whose text comes from the NHS says what it is for, where to find it, and from which page
        let d = &eu["tips"]["vitaminD"];
        assert!(d["use"].as_str().unwrap().contains("calcium"), "{d}");
        assert!(d["where"].as_str().unwrap().contains("Sunlight"), "{d}");
        assert!(d["source"].as_str().unwrap().contains("NHS, Vitamin D"));
        // the EU rates by claims: "low in salt" is 0,3 g of salt, written for the salt card from the sodium claim
        assert!(
            eu["tips"]["salt"]["rating"]
                .as_str()
                .unwrap()
                .contains("0.3"),
            "{}",
            eu["tips"]["salt"]
        );
        // the UK by traffic lights, the US by the daily value, and a sodium to limit says so
        assert!(tips("uk")["tips"]["saturatedFatContent"]["rating"]
            .as_str()
            .unwrap()
            .contains("1.5"));
        // the UK's lights are written for salt: the sodium card gives them as sodium, 0,3 g of
        // salt being 120 mg of sodium, and does not fall back on the EU's claim text
        let uk_sodium = tips("uk")["tips"]["sodiumContent"]["rating"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(
            uk_sodium.contains("120") && uk_sodium.contains("600") && uk_sodium.contains("mg"),
            "{uk_sodium}"
        );
        // the US text is the FDA's definition, named, and says nothing of what to choose
        let us_sodium = tips("us")["tips"]["sodiumContent"]["rating"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(
            us_sodium.starts_with("FDA") && us_sodium.contains('5') && us_sodium.contains("20"),
            "{us_sodium}"
        );
        assert!(!us_sodium.contains("limit"), "{us_sodium}");
        // the sections of a bubble are labelled
        assert_eq!(eu["labels"]["what"], "What it is");
        // nothing in the data can close the script element it is written in
        assert!(!panel(recipe, None, Some((1.0, 1.0)), "eu")
            .tips_json
            .contains('<'));
    }

    #[test]
    fn every_label_the_trees_need_is_translated() {
        let lang = LanguageIdentifier::default();
        for (id, s) in crate::util::format::reference::standards() {
            for node in s.tree.iter().filter(|n| n.name != "calories") {
                let label = if node.group {
                    translated_group_label(&node.name, &lang)
                } else {
                    translated_nutrient_label(&node.name, &lang).unwrap_or_default()
                };
                // a missing message comes back as "Unknown localization key", or empty
                assert!(
                    !label.is_empty() && !label.contains("Unknown localization"),
                    "{id}: {}",
                    node.name
                );
            }
        }
    }

    fn link(
        nutrition: &str,
        weight: Option<&str>,
        servings: Option<(f64, f64)>,
        which: &str,
    ) -> FamilyLink {
        link_of(
            "nutrition",
            &panel(nutrition, weight, servings, which),
            &LanguageIdentifier::default(),
        )
    }

    #[test]
    fn the_chip_takes_the_worst_rating_of_the_standard_in_use() {
        let recipe = "saturatedFatContent: 6.2\nsugarContent: 7.5\nfiberContent: 14.5\nsalt: 1.4";
        let (weight, servings) = (Some("720g"), Some((2.0, 2.0)));
        // Under the UK a saturated fat of 31 % of the intake in a portion is red, the sugar green:
        // one nutrient is named, with its rating in words, and the rest is said to be fine
        let uk = link(recipe, weight, servings, "uk");
        assert_eq!(uk.level, "high");
        let status = uk.status.as_deref().unwrap();
        assert!(
            status.contains("Saturated fat") && status.contains("high"),
            "{status}"
        );
        assert_eq!(uk.flagged[0].label, "Saturated fat");
        assert!(uk.rest.is_some());
        // the EU rates by claims, which only say good things: no colour, and no warning
        let eu = link(recipe, weight, servings, "eu");
        assert_eq!(eu.level, "");
        assert!(eu.status.is_none() && eu.flagged.is_empty() && eu.rest.is_none());
        // the energy and the servings are the page's own
        assert_eq!(uk.kcal, None);
        assert_eq!(uk.header, "per serving");
    }

    #[test]
    fn a_chip_counts_the_nutrients_at_the_worst_level() {
        // 4 servings of 800 g: 1206 mg of sodium and 6.2 g of saturated fat are both over a fifth of
        // the daily value in a serving
        let us = link(
            "sodiumContent: 1206\nsaturatedFatContent: 6.2\ncalories: 300",
            Some("800g"),
            Some((4.0, 4.0)),
            "us",
        );
        // a share of the daily value has no colour of its own, and the words are the FDA's
        assert_eq!(us.level, "");
        let status = us.status.as_deref().unwrap();
        assert!(status.contains('2') && status.contains("high"), "{status}");
        assert!(
            !status.contains("poor") && !status.contains("good"),
            "{status}"
        );
        assert_eq!(us.flagged.len(), 2);
        assert!(us.flagged.iter().all(|f| f.level.is_empty()));
        assert!(us.rest.is_none());
        assert_eq!(us.kcal.as_deref(), Some("300"));
        assert_eq!(us.header, "per serving");
    }

    #[test]
    fn a_chip_says_when_every_rated_nutrient_is_fine() {
        let uk = link(
            "saturatedFatContent: 0.5\nsugarContent: 1\nfiberContent: 3\nsalt: 0.1",
            Some("500g"),
            Some((1.0, 1.0)),
            "uk",
        );
        assert_eq!(uk.level, "low", "{uk:?}");
        assert_eq!(uk.status.as_deref(), Some("All low"));
        assert!(uk.flagged.is_empty() && uk.rest.is_none());
    }

    #[test]
    fn under_the_eu_a_chip_counts_the_nutrients_well_present() {
        let eu = link("vitaminD: 12.5", Some("720g"), Some((2.0, 2.0)), "eu");
        assert_eq!(eu.level, "neutral");
        assert!(eu.status.as_deref().unwrap().contains("well present"));
        assert!(eu.flagged.is_empty());
    }

    #[test]
    fn a_chip_with_nothing_to_rate_is_only_the_energy() {
        let chip = link("calories: 300", None, None, "eu");
        assert_eq!(chip.level, "");
        assert!(chip.status.is_none());
        assert_eq!(chip.kcal.as_deref(), Some("300"));
        assert_eq!(chip.header, "per serving");
    }

    #[test]
    fn the_energy_worked_out_counts_the_fibre_the_standard_holds_apart() {
        // no calories given: 58 g carbohydrates of which 14.5 g fibre, 36 g fat, 38 g proteins.
        // The EU takes the fibre out of the carbohydrates and counts it at 2 kcal a gram.
        let recipe =
            "carbohydrateContent: 58\nfiberContent: 14.5\nfatContent: 36\nproteinContent: 38";
        let kcal = |which: &str| {
            panel(recipe, None, Some((1.0, 1.0)), which)
                .kcal_per_serving
                .unwrap()
        };
        // 43.5 x 4 + 14.5 x 2 + 36 x 9 + 38 x 4
        assert_eq!(kcal("eu"), "679");
        // the US keeps the fibre in the carbohydrates and gives it no factor of its own
        assert_eq!(kcal("us"), "708");
    }

    #[test]
    fn the_energy_worked_out_counts_polyols_at_their_own_factor() {
        // 50 g carbohydrates of which 10 g polyols: 40 x 4 + 10 x 2.4
        let p = panel(
            "carbohydrateContent: 50\npolyols: 10\nfatContent: 0\nproteinContent: 0",
            None,
            Some((1.0, 1.0)),
            "eu",
        );
        assert_eq!(p.kcal_per_serving.as_deref(), Some("184"));
    }

    #[test]
    fn a_well_present_tile_shows_the_figure_the_rule_is_applied_to() {
        // 12 micrograms of vitamin D in a serving of 300 g, shown for 8 servings: the EU's rule is
        // per 100 g, so the tile says 4, not the 96 of the whole page
        let p = panel("vitaminD: 12", Some("600g"), Some((2.0, 8.0)), "eu");
        let tile = &p.well_present.expect("vitamin D is well present").tiles[0];
        assert!(
            tile.value.starts_with('4') && !tile.value.contains("96"),
            "{}",
            tile.value
        );
        // under a rule per serving, the figure is that of one serving
        let p = panel("vitaminD: 12", None, Some((2.0, 8.0)), "us");
        let tile = &p.well_present.expect("vitamin D is well present").tiles[0];
        assert!(tile.value.starts_with("12"), "{}", tile.value);
    }
}
