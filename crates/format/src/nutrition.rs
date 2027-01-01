//! The nutrients a recipe's `nutrition:` metadata can name.
//!
//! One table serves every reader of that metadata, so a recipe's keys mean the
//! same thing everywhere: the web page, the JSON-LD output of [`crate::schema`]
//! and the importers that write them. The canonical keys are the
//! [schema.org `NutritionInformation`](https://schema.org/NutritionInformation)
//! properties (`calories`, `fatContent`, `proteinContent`, ...), the very names
//! the JSON-LD output uses. The shorter spellings recipes were first written
//! with (`kcal`, `lipids`, `saturated-fat`, `carbohydrates`, `sugars`,
//! `fibers`, `proteins`) stay accepted as aliases. `salt` is the one key
//! schema.org has no property for, so it keeps its own name.

use serde_yaml::Value;

/// One nutrient: its canonical key, how it is measured and shown, and the
/// schema.org property it is exported as.
#[derive(Debug, PartialEq, Eq)]
pub struct Nutrient {
    /// The canonical key in a recipe's `nutrition:` mapping: a schema.org
    /// `NutritionInformation` property, or `salt`.
    pub name: &'static str,
    /// The schema.org property it is exported as: its own name, except `salt`,
    /// which is exported as `sodiumContent`, converted (see [`SALT_PER_SODIUM`]).
    pub schema: &'static str,
    /// Other spellings a recipe may use, compared without case, `-`, `_` or
    /// spaces.
    pub aliases: &'static [&'static str],
    /// The unit of a bare number.
    pub default_unit: &'static str,
    /// How many decimals the amount is shown with: 0 for energy, 1 for most,
    /// 2 for salt.
    pub decimals: usize,
    /// Whether this is the energy value.
    pub energy: bool,
}

/// An amount in micrograms, from its unit: `g`, `mg`, `µg` (also `ug`, `mcg`, `μg`)
/// or their names (`grams`, `milligrams`...). `None` for any other unit (kcal,
/// kJ, a percentage...).
pub fn to_micrograms(value: f64, unit: &str) -> Option<f64> {
    let factor = match unit.trim().to_lowercase().as_str() {
        "g" | "gr" | "gram" | "grams" => 1e6,
        "mg" | "milligram" | "milligrams" => 1e3,
        "µg" | "ug" | "mcg" | "μg" | "microgram" | "micrograms" => 1.0,
        _ => return None,
    };
    Some(value * factor)
}

/// Kilojoules in one kilocalorie.
const KJ_PER_KCAL: f64 = 4.184;

/// An energy in kcal, from its unit: `kcal`, `kJ` or their names. On a food
/// label "calories" (and `cal`) mean kilocalories. `None` for any other unit.
pub fn to_kilocalories(value: f64, unit: &str) -> Option<f64> {
    match unit.trim().to_lowercase().as_str() {
        "kcal" | "cal" | "calorie" | "calories" | "kilocalorie" | "kilocalories" => Some(value),
        "kj" | "kilojoule" | "kilojoules" => Some(value / KJ_PER_KCAL),
        _ => None,
    }
}

/// Salt in grams per gram of sodium. Importers that read sodium (USDA gives
/// it in mg) store salt in grams as `mg × 2.5 / 1000`; the JSON-LD output
/// goes the other way, since schema.org has `sodiumContent` and no salt.
pub const SALT_PER_SODIUM: f64 = 2.5;

/// Every nutrient a recipe can give, in the order a nutrition table lists
/// them.
pub const NUTRIENTS: &[Nutrient] = &[
    Nutrient {
        name: "calories",
        schema: "calories",
        aliases: &["kcal", "cal", "energy"],
        default_unit: "kcal",
        decimals: 0,
        energy: true,
    },
    Nutrient {
        name: "fatContent",
        schema: "fatContent",
        aliases: &["lipids", "fat", "fats", "lipid"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "saturatedFatContent",
        schema: "saturatedFatContent",
        aliases: &["saturated-fat"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "unsaturatedFatContent",
        schema: "unsaturatedFatContent",
        aliases: &["unsaturated-fat"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "monounsaturatedFatContent",
        schema: "",
        aliases: &["monounsaturated-fat", "mono-unsaturated-fat"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "polyunsaturatedFatContent",
        schema: "",
        aliases: &["polyunsaturated-fat", "poly-unsaturated-fat"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "transFatContent",
        schema: "transFatContent",
        aliases: &["trans-fat"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "carbohydrateContent",
        schema: "carbohydrateContent",
        aliases: &["carbohydrates", "carbohydrate", "carbs"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "sugarContent",
        schema: "sugarContent",
        aliases: &["sugars", "sugar"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "starchContent",
        schema: "",
        aliases: &["starch"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "fiberContent",
        schema: "fiberContent",
        aliases: &["fibers", "fiber", "fibre", "fibres"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "proteinContent",
        schema: "proteinContent",
        aliases: &["proteins", "protein"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "salt",
        schema: "sodiumContent",
        aliases: &[],
        default_unit: "g",
        decimals: 2,
        energy: false,
    },
    // Nutrients below carry no `parent`: how they nest is the business of the
    // standard in use (see `crate::reference`), which differs between norms.
    Nutrient {
        name: "cholesterolContent",
        schema: "cholesterolContent",
        aliases: &["cholesterol"],
        default_unit: "mg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "sodiumContent",
        schema: "sodiumContent",
        aliases: &["sodium"],
        default_unit: "mg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "addedSugars",
        schema: "",
        aliases: &["added-sugars", "added-sugar"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "polyols",
        schema: "",
        aliases: &["polyol"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "omega3",
        schema: "",
        aliases: &["omega-3"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "omega6",
        schema: "",
        aliases: &["omega-6"],
        default_unit: "g",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "calcium",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "phosphorus",
        schema: "",
        aliases: &["phosphorous"],
        default_unit: "mg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "magnesium",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "potassium",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "chloride",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "iron",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "zinc",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "copper",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "manganese",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "fluoride",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "selenium",
        schema: "",
        aliases: &[],
        default_unit: "µg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "chromium",
        schema: "",
        aliases: &[],
        default_unit: "µg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "molybdenum",
        schema: "",
        aliases: &[],
        default_unit: "µg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "iodine",
        schema: "",
        aliases: &["iodide"],
        default_unit: "µg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "vitaminA",
        schema: "",
        aliases: &["vitamin-a"],
        default_unit: "µg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "vitaminD",
        schema: "",
        aliases: &["vitamin-d"],
        default_unit: "µg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "vitaminE",
        schema: "",
        aliases: &["vitamin-e"],
        default_unit: "mg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "vitaminK",
        schema: "",
        aliases: &["vitamin-k"],
        default_unit: "µg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "vitaminC",
        schema: "",
        aliases: &["vitamin-c"],
        default_unit: "mg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "thiamin",
        schema: "",
        aliases: &["thiamine", "vitamin-b1"],
        default_unit: "mg",
        decimals: 2,
        energy: false,
    },
    Nutrient {
        name: "riboflavin",
        schema: "",
        aliases: &["vitamin-b2"],
        default_unit: "mg",
        decimals: 2,
        energy: false,
    },
    Nutrient {
        name: "niacin",
        schema: "",
        aliases: &["vitamin-b3"],
        default_unit: "mg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "pantothenicAcid",
        schema: "",
        aliases: &["vitamin-b5", "pantothenic-acid"],
        default_unit: "mg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "vitaminB6",
        schema: "",
        aliases: &["vitamin-b6"],
        default_unit: "mg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "biotin",
        schema: "",
        aliases: &["vitamin-b8", "vitamin-b7"],
        default_unit: "µg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "folate",
        schema: "",
        aliases: &["folic-acid", "vitamin-b9"],
        default_unit: "µg",
        decimals: 0,
        energy: false,
    },
    Nutrient {
        name: "vitaminB12",
        schema: "",
        aliases: &["vitamin-b12"],
        default_unit: "µg",
        decimals: 1,
        energy: false,
    },
    Nutrient {
        name: "choline",
        schema: "",
        aliases: &[],
        default_unit: "mg",
        decimals: 0,
        energy: false,
    },
];

/// Lowercases `name` and drops `-`, `_` and spaces, so `saturated_fat`,
/// `Saturated-Fat` and `saturatedFat` compare equal.
fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '-' | '_' | ' '))
        .flat_map(char::to_lowercase)
        .collect()
}

impl Nutrient {
    /// The amount a recipe's value gives, in this nutrient's own unit: a bare
    /// number is already in it, a value written with another unit of the same
    /// kind is converted (`0.4 g` of sodium is 400 mg). `None` when the value
    /// is not an amount of this nutrient.
    pub fn amount(&self, value: &Value) -> Option<f64> {
        let (amount, unit) = amount_and_unit(value).or_else(|| self.named_amount(value))?;
        if unit.is_empty() || unit == self.default_unit {
            Some(amount)
        } else if self.energy {
            to_kilocalories(amount, &unit)
        } else {
            Some(to_micrograms(amount, &unit)? / to_micrograms(1.0, self.default_unit)?)
        }
    }

    /// An amount written with its unit and then the name of this nutrient, as
    /// some sites write them (`25 grams fat`, `10 g saturated fat`).
    fn named_amount(&self, value: &Value) -> Option<(f64, String)> {
        let s = value.as_str()?.trim();
        let split = s.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',')))?;
        let (amount, rest) = s.split_at(split);
        let (unit, name) = rest.trim().split_once(char::is_whitespace)?;
        to_micrograms(1.0, unit).or_else(|| to_kilocalories(1.0, unit))?;
        self.matches(name.trim())
            .then_some((number(amount)?, unit.to_string()))
    }

    /// Whether a recipe's key `field` names this nutrient, by its canonical
    /// key or any alias.
    pub fn matches(&self, field: &str) -> bool {
        let field = normalize(field);
        normalize(self.name) == field || self.aliases.iter().any(|a| normalize(a) == field)
    }

    /// The position in [`NUTRIENTS`], which is the order tables list them in.
    pub fn index(&self) -> usize {
        NUTRIENTS
            .iter()
            .position(|n| n.name == self.name)
            .unwrap_or(usize::MAX)
    }

    /// `value` rounded to this nutrient's decimals, with a `.` separator and
    /// no unit: `4.2`, `111`, `0.05`.
    pub fn format_amount(&self, value: f64) -> String {
        format!("{value:.*}", self.decimals)
    }
}

/// The nutrient a recipe's key `field` names, if it is one of [`NUTRIENTS`].
pub fn find(field: &str) -> Option<&'static Nutrient> {
    NUTRIENTS.iter().find(|n| n.matches(field))
}

/// The largest amount read from a recipe, in whatever unit it is written: far
/// above any real figure, small enough to print.
const MAX_AMOUNT: f64 = 1e9;

/// Whether `value` can be an amount: finite, not negative, not absurdly large.
pub fn is_plausible_amount(value: f64) -> bool {
    value.is_finite() && (0.0..=MAX_AMOUNT).contains(&value)
}

/// A plausible number written with a `.` or a `,` as decimal separator. A
/// comma that may group thousands (`1,200`) is not guessed: it gives `None`.
fn number(text: &str) -> Option<f64> {
    let text = text.trim();
    if ambiguous_comma(text) {
        return None;
    }
    let value: f64 = text.replace(',', ".").parse().ok()?;
    is_plausible_amount(value).then_some(value)
}

/// Whether the comma of `text` may group thousands (`1,200`) as well as give
/// decimals.
pub fn ambiguous_comma(text: &str) -> bool {
    text.split_once(',').is_some_and(|(before, after)| {
        !before.starts_with('0') && before.len() <= 3 && after.len() == 3
    })
}

/// A numeric YAML value, or text such as `"4.2"`, `"20 g"`, `"400mg"` or
/// `"45.3%g"`, as an amount and the unit written with it (empty when none). A
/// `,` decimal separator is accepted.
///
/// After a `%` any unit is taken. Without it only a unit of mass or of energy
/// is, so that `1 bowl` is no amount, and one such as `1,200 mg`, which may mean
/// twelve hundred, is not guessed.
pub fn amount_and_unit(value: &Value) -> Option<(f64, String)> {
    match value {
        Value::Number(n) => Some((
            n.as_f64().filter(|v| is_plausible_amount(*v))?,
            String::new(),
        )),
        Value::String(s) => {
            if let Some((amount, unit)) = s.split_once('%') {
                // nothing after the sign: a percentage, not an amount
                let unit = Some(unit.trim()).filter(|u| !u.is_empty())?;
                return Some((number(amount)?, unit.to_string()));
            }
            let s = s.trim();
            if let Some(amount) = number(s) {
                return Some((amount, String::new()));
            }
            let split = s.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',')))?;
            let (amount, unit) = s.split_at(split);
            let unit = unit.trim();
            to_micrograms(1.0, unit).or_else(|| to_kilocalories(1.0, unit))?;
            Some((number(amount)?, unit.to_string()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_ld_names_and_short_aliases_find_the_same_nutrient() {
        for (a, b) in [
            ("proteinContent", "proteins"),
            ("fatContent", "Lipids"),
            ("saturatedFatContent", "saturated_fat"),
            ("saturatedFatContent", "saturated-fat"),
            ("calories", "kcal"),
            ("fiberContent", "fibres"),
            ("carbohydrateContent", "carbs"),
            ("sugarContent", "sugars"),
            ("monounsaturatedFatContent", "mono-unsaturated_fat"),
            ("transFatContent", "trans-fat"),
            ("starchContent", "Starch"),
        ] {
            assert_eq!(find(a), find(b), "{a} / {b}");
            assert!(find(a).is_some(), "{a}");
        }
    }

    /// Every nutrient can be written with a plain lowercase name, like the other
    /// Cooklang metadata keys (`prep time`), whatever its schema.org name is. A new
    /// nutrient has to be listed here with its plain name.
    #[test]
    fn every_nutrient_can_be_written_with_a_plain_lowercase_name() {
        let plain = [
            ("calories", "calories"),
            ("fatContent", "fat"),
            ("saturatedFatContent", "saturated fat"),
            ("unsaturatedFatContent", "unsaturated fat"),
            ("monounsaturatedFatContent", "monounsaturated fat"),
            ("polyunsaturatedFatContent", "polyunsaturated fat"),
            ("transFatContent", "trans fat"),
            ("carbohydrateContent", "carbohydrates"),
            ("sugarContent", "sugars"),
            ("starchContent", "starch"),
            ("fiberContent", "fiber"),
            ("proteinContent", "protein"),
            ("salt", "salt"),
            ("cholesterolContent", "cholesterol"),
            ("sodiumContent", "sodium"),
            ("addedSugars", "added sugars"),
            ("polyols", "polyols"),
            ("omega3", "omega 3"),
            ("omega6", "omega 6"),
            ("calcium", "calcium"),
            ("phosphorus", "phosphorus"),
            ("magnesium", "magnesium"),
            ("potassium", "potassium"),
            ("chloride", "chloride"),
            ("iron", "iron"),
            ("zinc", "zinc"),
            ("copper", "copper"),
            ("manganese", "manganese"),
            ("fluoride", "fluoride"),
            ("selenium", "selenium"),
            ("chromium", "chromium"),
            ("molybdenum", "molybdenum"),
            ("iodine", "iodine"),
            ("vitaminA", "vitamin a"),
            ("vitaminD", "vitamin d"),
            ("vitaminE", "vitamin e"),
            ("vitaminK", "vitamin k"),
            ("vitaminC", "vitamin c"),
            ("thiamin", "thiamin"),
            ("riboflavin", "riboflavin"),
            ("niacin", "niacin"),
            ("pantothenicAcid", "pantothenic acid"),
            ("vitaminB6", "vitamin b6"),
            ("biotin", "biotin"),
            ("folate", "folate"),
            ("vitaminB12", "vitamin b12"),
            ("choline", "choline"),
        ];
        for n in NUTRIENTS {
            let (_, name) = plain
                .iter()
                .find(|(canonical, _)| *canonical == n.name)
                .unwrap_or_else(|| panic!("{} has no plain name in this test", n.name));
            assert_eq!(*name, name.to_lowercase(), "{name} is not lowercase");
            assert_eq!(find(name).map(|f| f.name), Some(n.name), "{name}");
            // and the schema.org spelling stays accepted, for the same nutrient
            assert_eq!(find(n.name).map(|f| f.name), Some(n.name), "{}", n.name);
        }
        assert_eq!(plain.len(), NUTRIENTS.len(), "a plain name has no nutrient");
    }

    /// Every spelling a recipe may use today, the canonical name and each alias, per nutrient.
    /// Recipes in the wild are written with them, so none may stop naming its nutrient: take one
    /// out of the table and this fails. Adding a spelling needs no change here.
    #[test]
    fn every_spelling_accepted_so_far_still_names_its_nutrient() {
        const ACCEPTED: &[(&str, &[&str])] = &[
            ("calories", &["calories", "kcal", "cal", "energy"]),
            (
                "fatContent",
                &["fatContent", "lipids", "fat", "fats", "lipid"],
            ),
            (
                "saturatedFatContent",
                &["saturatedFatContent", "saturated-fat"],
            ),
            (
                "unsaturatedFatContent",
                &["unsaturatedFatContent", "unsaturated-fat"],
            ),
            (
                "monounsaturatedFatContent",
                &[
                    "monounsaturatedFatContent",
                    "monounsaturated-fat",
                    "mono-unsaturated-fat",
                ],
            ),
            (
                "polyunsaturatedFatContent",
                &[
                    "polyunsaturatedFatContent",
                    "polyunsaturated-fat",
                    "poly-unsaturated-fat",
                ],
            ),
            ("transFatContent", &["transFatContent", "trans-fat"]),
            (
                "carbohydrateContent",
                &[
                    "carbohydrateContent",
                    "carbohydrates",
                    "carbohydrate",
                    "carbs",
                ],
            ),
            ("sugarContent", &["sugarContent", "sugars", "sugar"]),
            ("starchContent", &["starchContent", "starch"]),
            (
                "fiberContent",
                &["fiberContent", "fibers", "fiber", "fibre", "fibres"],
            ),
            ("proteinContent", &["proteinContent", "proteins", "protein"]),
            ("salt", &["salt"]),
            ("cholesterolContent", &["cholesterolContent", "cholesterol"]),
            ("sodiumContent", &["sodiumContent", "sodium"]),
            (
                "addedSugars",
                &["addedSugars", "added-sugars", "added-sugar"],
            ),
            ("polyols", &["polyols", "polyol"]),
            ("omega3", &["omega3", "omega-3"]),
            ("omega6", &["omega6", "omega-6"]),
            ("calcium", &["calcium"]),
            ("phosphorus", &["phosphorus", "phosphorous"]),
            ("magnesium", &["magnesium"]),
            ("potassium", &["potassium"]),
            ("chloride", &["chloride"]),
            ("iron", &["iron"]),
            ("zinc", &["zinc"]),
            ("copper", &["copper"]),
            ("manganese", &["manganese"]),
            ("fluoride", &["fluoride"]),
            ("selenium", &["selenium"]),
            ("chromium", &["chromium"]),
            ("molybdenum", &["molybdenum"]),
            ("iodine", &["iodine", "iodide"]),
            ("vitaminA", &["vitaminA", "vitamin-a"]),
            ("vitaminD", &["vitaminD", "vitamin-d"]),
            ("vitaminE", &["vitaminE", "vitamin-e"]),
            ("vitaminK", &["vitaminK", "vitamin-k"]),
            ("vitaminC", &["vitaminC", "vitamin-c"]),
            ("thiamin", &["thiamin", "thiamine", "vitamin-b1"]),
            ("riboflavin", &["riboflavin", "vitamin-b2"]),
            ("niacin", &["niacin", "vitamin-b3"]),
            (
                "pantothenicAcid",
                &["pantothenicAcid", "vitamin-b5", "pantothenic-acid"],
            ),
            ("vitaminB6", &["vitaminB6", "vitamin-b6"]),
            ("biotin", &["biotin", "vitamin-b8", "vitamin-b7"]),
            ("folate", &["folate", "folic-acid", "vitamin-b9"]),
            ("vitaminB12", &["vitaminB12", "vitamin-b12"]),
            ("choline", &["choline"]),
        ];
        for (name, spellings) in ACCEPTED {
            for spelling in *spellings {
                // the case, `-`, `_` and spaces never matter
                let variants = [
                    spelling.to_string(),
                    spelling.to_uppercase(),
                    spelling.replace('-', "_"),
                    spelling.replace('-', " "),
                    spelling.replace('-', ""),
                ];
                for variant in &variants {
                    assert_eq!(
                        find(variant).map(|n| n.name),
                        Some(*name),
                        "`{variant}` (from `{spelling}`) should name {name}"
                    );
                }
            }
        }
    }

    /// No spelling names two nutrients: the first in the table would win and the other could
    /// never be written.
    #[test]
    fn no_spelling_names_two_nutrients() {
        for n in NUTRIENTS {
            for spelling in std::iter::once(&n.name).chain(n.aliases) {
                let named: Vec<_> = NUTRIENTS
                    .iter()
                    .filter(|m| m.matches(spelling))
                    .map(|m| m.name)
                    .collect();
                assert_eq!(named, [n.name], "`{spelling}` names {named:?}");
            }
        }
    }

    #[test]
    fn the_canonical_name_is_the_json_ld_property() {
        for n in NUTRIENTS
            .iter()
            .filter(|n| n.name != "salt" && !n.schema.is_empty())
        {
            assert_eq!(n.name, n.schema);
        }
        // Not in schema.org: shown, never exported.
        for name in [
            "monounsaturatedFatContent",
            "polyunsaturatedFatContent",
            "starchContent",
        ] {
            assert_eq!(find(name).unwrap().schema, "");
        }
        assert_eq!(find("salt").unwrap().schema, "sodiumContent");
    }

    #[test]
    fn unknown_names_are_not_nutrients() {
        assert!(find("allergens").is_none());
        assert!(find("sugar-free").is_none());
    }

    #[test]
    fn amounts_follow_the_rounding_of_each_nutrient() {
        assert_eq!(find("kcal").unwrap().format_amount(110.6), "111");
        assert_eq!(find("lipids").unwrap().format_amount(12.14), "12.1");
        assert_eq!(find("fatContent").unwrap().format_amount(2.0), "2.0");
        assert_eq!(find("salt").unwrap().format_amount(0.05), "0.05");
    }

    #[test]
    fn amount_and_unit_reads_numbers_and_text() {
        let y = |s: &str| serde_yaml::from_str::<Value>(s).unwrap();
        assert_eq!(amount_and_unit(&y("4.2")), Some((4.2, String::new())));
        assert_eq!(amount_and_unit(&y("\"45,3%g\"")), Some((45.3, "g".into())));
        assert_eq!(amount_and_unit(&y("[1]")), None);
    }

    #[test]
    fn the_nutrients_of_every_standard_are_known_to_the_table() {
        // every nutrient a standard's tree names can be read from a recipe
        for (id, standard) in crate::reference::standards() {
            for node in standard.tree.iter().filter(|n| !n.group) {
                assert!(
                    find(&node.name).is_some(),
                    "{id}: {} is not in the table",
                    node.name
                );
            }
        }
    }

    #[test]
    fn a_value_written_with_its_unit_is_read() {
        let y = |s: &str| serde_yaml::from_str::<Value>(s).unwrap();
        for (text, amount, unit) in [
            ("20 g", 20.0, "g"),
            ("400mg", 400.0, "mg"),
            ("\"1,5 g\"", 1.5, "g"),
            ("\"0,125 g\"", 0.125, "g"),
            ("300 calories", 300.0, "calories"),
            ("1255 kJ", 1255.0, "kJ"),
            ("12.5 µg", 12.5, "µg"),
        ] {
            assert_eq!(
                amount_and_unit(&y(text)),
                Some((amount, unit.to_string())),
                "{text}"
            );
        }
        // not amounts: another unit, a bound, a number that may group thousands
        for text in [
            "1 bowl",
            "<1 g",
            "10 %",
            "\"1,200 mg\"",
            "g",
            "inf",
            "nan",
            // a bare number that may group thousands, with or without `%unit`
            "\"1,200\"",
            "\"1,200%kcal\"",
            // not a plausible amount
            ".nan",
            ".inf",
            "-.inf",
            "-50",
            "\"-5 g\"",
            "1e308",
        ] {
            assert_eq!(amount_and_unit(&y(text)), None, "{text}");
        }
        // a comma with another count of digits after it is a decimal separator
        assert_eq!(amount_and_unit(&y("\"1,5\"")), Some((1.5, String::new())));
        assert_eq!(
            amount_and_unit(&y("\"0,125\"")),
            Some((0.125, String::new()))
        );
    }

    #[test]
    fn an_amount_comes_out_in_the_unit_of_its_nutrient() {
        let y = |s: &str| serde_yaml::from_str::<Value>(s).unwrap();
        let amount = |key: &str, value: &str| find(key).unwrap().amount(&y(value));
        // a bare number is in the unit of its key
        assert_eq!(amount("fat", "1.54"), Some(1.54));
        assert_eq!(amount("sodium", "400"), Some(400.0));
        assert_eq!(amount("fat", "20 g"), Some(20.0));
        assert_eq!(amount("fat", "20000 mg"), Some(20.0));
        assert_eq!(amount("sodium", "400 mg"), Some(400.0));
        assert_eq!(amount("sodium", "0.4 g"), Some(400.0));
        assert_eq!(amount("sodium", "\"0.4%g\""), Some(400.0));
        assert_eq!(amount("vitamin-d", "0.012 mg"), Some(12.0));
        assert_eq!(amount("calories", "300 calories"), Some(300.0));
        assert_eq!(amount("calories", "418.4 kJ").map(f64::round), Some(100.0));
        // a unit of another kind says nothing about the nutrient
        assert_eq!(amount("fat", "20 kcal"), None);
        assert_eq!(amount("calories", "20 g"), None);
        assert_eq!(amount("vitaminA", "\"500%IU\""), None);
    }

    #[test]
    fn an_amount_followed_by_the_name_of_its_nutrient_is_read() {
        let y = |s: &str| serde_yaml::from_str::<Value>(s).unwrap();
        let amount = |key: &str, value: &str| find(key).unwrap().amount(&y(value));
        assert_eq!(amount("fat", "25 grams fat"), Some(25.0));
        assert_eq!(amount("fatContent", "25 g Fat"), Some(25.0));
        assert_eq!(
            amount("saturated-fat", "10 grams saturated fat"),
            Some(10.0)
        );
        assert_eq!(
            amount("carbohydrates", "58 grams carbohydrates"),
            Some(58.0)
        );
        assert_eq!(amount("protein", "35 grams protein"), Some(35.0));
        assert_eq!(amount("sodium", "400 mg sodium"), Some(400.0));
        assert_eq!(amount("calories", "624 kcal calories"), Some(624.0));
        // text that changes the meaning is still no amount
        for (key, value) in [
            ("fat", "18 g per 100 g"),
            ("fat", "<1 g fat"),
            ("fat", "10 % fat"),
            ("fat", "10 grams protein"),
            ("fat", "10 grams saturated fat"),
            ("sodium", "1.6 milligram of sodium"),
            ("fat", "25 bowls fat"),
            ("fat", "\"1,200 mg fat\""),
        ] {
            assert_eq!(amount(key, value), None, "{key}: {value}");
        }
    }

    #[test]
    fn units_convert_to_micrograms() {
        assert_eq!(to_micrograms(1.5, "mg"), Some(1500.0));
        assert_eq!(to_micrograms(2.0, "g"), Some(2e6));
        assert_eq!(to_micrograms(12.0, "µg"), Some(12.0));
        assert_eq!(to_micrograms(12.0, "ug"), Some(12.0));
        assert_eq!(to_micrograms(120.0, "kcal"), None);
    }

    #[test]
    fn salt_per_sodium_is_the_one_of_every_standard() {
        for (id, standard) in crate::reference::standards() {
            assert_eq!(
                standard.conventions.salt_per_sodium, SALT_PER_SODIUM,
                "{id}"
            );
        }
    }
}
