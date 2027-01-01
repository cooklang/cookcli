//! Format a recipe as [schema.org/Recipe](https://schema.org/Recipe) JSON-LD.
//!
//! This is the shape search engines read, so the field names are fixed by the
//! vocabulary rather than chosen here.

use crate::number::format_quantity_with_unit;
use crate::nutrition::{NUTRIENTS, SALT_PER_SODIUM};
use crate::quantity::grouped_quantity_fmt;
use cooklang::{convert::Converter, model::Item, Recipe};
use serde_json::{json, Value};
use std::io;

/// Write `recipe` as a schema.org `Recipe` JSON-LD object.
///
/// `pretty` indents the JSON. Nothing here can fail except the write itself,
/// which `serde_json` reports as the underlying [`io::Error`].
pub fn print_schema(
    recipe: &Recipe,
    name: &str,
    scale: f64,
    converter: &Converter,
    writer: impl io::Write,
    pretty: bool,
) -> io::Result<()> {
    let schema = create_schema_object(recipe, name, scale, converter);

    if pretty {
        serde_json::to_writer_pretty(writer, &schema)?;
    } else {
        serde_json::to_writer(writer, &schema)?;
    }

    Ok(())
}

/// Build the JSON-LD object. Infallible: every field is optional, and a
/// missing or unparseable one is simply left out.
fn create_schema_object(recipe: &Recipe, name: &str, scale: f64, converter: &Converter) -> Value {
    let mut schema = json!({
        "@context": "https://schema.org",
        "@type": "Recipe",
        "name": if scale != 1.0 {
            format!("{name} (scaled {scale}x)")
        } else {
            name.to_string()
        }
    });

    // Add description if present
    if let Some(desc) = recipe.metadata.description() {
        schema["description"] = json!(desc);
    }

    // Add tags as keywords
    if let Some(tags) = recipe.metadata.tags() {
        schema["keywords"] = json!(tags.join(", "));
    }

    // Add author information if present
    if let Some(author) = recipe.metadata.author() {
        let author_name = author.name().unwrap_or(author.url().unwrap_or(""));
        schema["author"] = json!({
            "@type": "Person",
            "name": author_name
        });
    }

    // Add source URL if present
    if let Some(source) = recipe.metadata.source() {
        if let Some(url) = source.url() {
            schema["url"] = json!(url);
        } else if let Some(name) = source.name() {
            schema["url"] = json!(name);
        }
    }

    // Add servings/yield
    if let Some(servings) = recipe.metadata.servings() {
        use cooklang::metadata::Servings;
        match servings {
            Servings::Number(n) => {
                // Apply scaling to servings
                let scaled_servings = if scale != 1.0 {
                    (n as f64 * scale).round() as u32
                } else {
                    n
                };
                schema["recipeYield"] = json!(format!("{} servings", scaled_servings));
            }
            Servings::Text(text) => {
                schema["recipeYield"] = json!(text);
            }
        }
    }

    // Add timing information
    add_time_fields(&mut schema, recipe, converter);

    // Add nutrition information if present
    add_nutrition_info(&mut schema, recipe);

    // Add ingredients
    let ingredients = create_ingredients_list(recipe, converter);
    if !ingredients.is_empty() {
        schema["recipeIngredient"] = json!(ingredients);
    }

    // Add cookware as tools
    let tools = create_tools_list(recipe, converter);
    if !tools.is_empty() {
        schema["tool"] = json!(tools);
    }

    // Add instructions
    let instructions = create_instructions_list(recipe);
    if !instructions.is_empty() {
        schema["recipeInstructions"] = json!(instructions);
    }

    // Add recipe category and cuisine if available
    if let Some(category) = recipe.metadata.map.get("category") {
        if let Some(cat_str) = category.as_str() {
            schema["recipeCategory"] = json!(cat_str);
        }
    }

    if let Some(cuisine) = recipe.metadata.map.get("cuisine") {
        if let Some(cuisine_str) = cuisine.as_str() {
            schema["recipeCuisine"] = json!(cuisine_str);
        }
    }

    // Add image if present
    if let Some(image) = recipe.metadata.map.get("image") {
        if let Some(image_str) = image.as_str() {
            schema["image"] = json!(image_str);
        }
    }

    schema
}

fn add_time_fields(schema: &mut Value, recipe: &Recipe, converter: &Converter) {
    // `metadata.time` is cooklang's own parser — the same one `human` output
    // uses — so schema.org durations accept what the rest of the CLI accepts
    // (a `time:` total, `prep time`/`cook time`, YAML integers) and reject
    // what it rejects (ranges, unknown units) instead of guessing (#705). It
    // reports whole minutes, so anything under a minute is dropped.
    match recipe.metadata.time(converter) {
        Some(cooklang::metadata::RecipeTime::Total(minutes)) => {
            schema["totalTime"] = json!(minutes_iso(minutes));
        }
        Some(cooklang::metadata::RecipeTime::Composed {
            prep_time,
            cook_time,
        }) => {
            if let Some(prep) = prep_time {
                schema["prepTime"] = json!(minutes_iso(prep));
            }
            if let Some(cook) = cook_time {
                schema["cookTime"] = json!(minutes_iso(cook));
            }
            if let (Some(prep), Some(cook)) = (prep_time, cook_time) {
                schema["totalTime"] = json!(minutes_iso(prep.saturating_add(cook)));
            }
        }
        None => {}
    }
}

/// A whole number of minutes as an ISO 8601 duration, decomposed into days,
/// hours and minutes (`P2D`, `PT1H30M`).
fn minutes_iso(minutes: u32) -> String {
    let days = minutes / 1_440;
    let hours = minutes % 1_440 / 60;
    let minutes = minutes % 60;

    let mut out = String::from("P");
    if days != 0 {
        out += &format!("{days}D");
    }
    let mut time = String::new();
    if hours != 0 {
        time += &format!("{hours}H");
    }
    if minutes != 0 {
        time += &format!("{minutes}M");
    }
    if !time.is_empty() {
        out.push('T');
        out += &time;
    }
    if out == "P" {
        return "PT0M".to_string();
    }
    out
}

/// The flat top-level keys whose text is exported even when it is not an amount. Any other name of
/// a nutrient may be about something else there (`energy: low`), so it has to hold an amount.
const FLAT_TEXT_KEYS: &[&str] = &[
    "calories",
    "protein",
    "fat",
    "carbohydrates",
    "fiber",
    "sugar",
    "sodium",
];

/// Add a `nutrition` block built from the recipe's metadata, from the
/// nutrients of [`crate::nutrition`].
///
/// Values are read from a `nutrition:` mapping (`kcal: 111`, `proteins: 4.2`,
/// ...), from the older `nutrition:` list (`- "111%kcal"`, energy only), and
/// from flat top-level keys (`calories: 111`, `proteinContent: 4.2g`). The
/// mapping wins over flat keys when both name the same nutrient. Salt, which
/// schema.org has no property for, goes out as `sodiumContent` in mg. A value that is not an
/// amount the table can read (`9 grams fat`, `12 g per serving`) goes out as the author wrote it,
/// for flat keys only under the names in [`FLAT_TEXT_KEYS`].
fn add_nutrition_info(schema: &mut Value, recipe: &Recipe) {
    let mut nutrition = json!({
        "@type": "NutritionInformation"
    });
    let mut has_nutrition = false;

    let family = recipe.metadata.map.get("nutrition");
    let mapping = family.and_then(|v| v.as_mapping());

    for nutrient in NUTRIENTS {
        if nutrient.schema.is_empty() {
            continue; // shown on the page, no schema.org property
        }
        let found = mapping
            .and_then(|m| {
                m.iter()
                    .find(|(k, _)| k.as_str().is_some_and(|k| nutrient.matches(k)))
                    .map(|(_, v)| v)
            })
            .or_else(|| {
                recipe
                    .metadata
                    .map
                    .iter()
                    .find(|(k, v)| {
                        k.as_str().is_some_and(|k| {
                            nutrient.matches(k)
                                && (FLAT_TEXT_KEYS.contains(&k) || nutrient.amount(v).is_some())
                        })
                    })
                    .map(|(_, v)| v)
            });
        let Some(value) = found else { continue };
        let Some(amount) = nutrient.amount(value) else {
            // Not an amount this table can read ("9 grams fat", "12 g per serving", "1,200"):
            // what the author wrote goes out as written, as it did before the table, rather
            // than the value vanishing. Salt has no property of its own to carry a text.
            if nutrient.name != "salt" {
                if let Some(text) = as_written(value) {
                    nutrition[nutrient.schema] = json!(if nutrient.energy {
                        format!("{text} calories")
                    } else {
                        text
                    });
                    has_nutrition = true;
                }
            }
            continue;
        };

        let text = if nutrient.name == "salt" {
            // schema.org knows sodium, not salt: grams of salt back to mg of sodium.
            format!("{} mg", (amount / SALT_PER_SODIUM * 1000.0).round())
        } else if nutrient.energy {
            format!("{} calories", nutrient.format_amount(amount))
        } else {
            let value = nutrient.format_amount(amount);
            format!("{value} {}", nutrient.default_unit)
        };
        nutrition[nutrient.schema] = json!(text);
        has_nutrition = true;
    }

    // Legacy list form: `- "111%kcal"` gives the energy and nothing else, since free text names
    // no reliable property. The first entry that is an amount of energy is the one: `abc%kcal`
    // and `90%kcal fat` are not, so they neither export nor replace it.
    if nutrition.get("calories").is_none() {
        if let Some(energy) = NUTRIENTS.iter().find(|n| n.name == "calories") {
            let first = family
                .and_then(|v| v.as_sequence())
                .into_iter()
                .flatten()
                .filter(|item| item.as_str().is_some_and(|s| s.contains('%')))
                .find_map(|item| energy.amount(item));
            if let Some(amount) = first {
                nutrition["calories"] = json!(format!("{} calories", energy.format_amount(amount)));
                has_nutrition = true;
            }
        }
    }

    if has_nutrition {
        schema["nutrition"] = nutrition;
    }
}

/// A scalar front-matter value as its author wrote it: the text, or the number.
fn as_written(value: &serde_yaml::Value) -> Option<String> {
    match value {
        serde_yaml::Value::String(s) => Some(s.trim().to_string()).filter(|s| !s.is_empty()),
        serde_yaml::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn create_ingredients_list(recipe: &Recipe, converter: &Converter) -> Vec<String> {
    let mut ingredients = Vec::new();

    for entry in recipe.group_ingredients(converter) {
        let ingredient = entry.ingredient;

        if !ingredient.modifiers().should_be_listed() {
            continue;
        }

        let mut ingredient_text = String::new();

        if !entry.quantity.is_empty() {
            ingredient_text.push_str(&grouped_quantity_fmt(&entry.quantity));
            ingredient_text.push(' ');
        }

        ingredient_text.push_str(&ingredient.display_name());

        if ingredient.modifiers().is_optional() {
            ingredient_text.push_str(" (optional)");
        }

        if let Some(note) = &ingredient.note {
            ingredient_text.push_str(&format!(", {note}"));
        }

        ingredients.push(ingredient_text);
    }

    ingredients
}

fn create_tools_list(recipe: &Recipe, converter: &Converter) -> Vec<String> {
    let mut tools = Vec::new();

    for item in recipe.group_cookware(converter) {
        let cw = item.cookware;

        let mut tool_text = String::new();

        if !item.quantity.is_empty() {
            tool_text.push_str(&grouped_quantity_fmt(&item.quantity));
            tool_text.push(' ');
        }

        tool_text.push_str(cw.display_name());

        if cw.modifiers().is_optional() {
            tool_text.push_str(" (optional)");
        }

        if let Some(note) = &cw.note {
            tool_text.push_str(&format!(", {note}"));
        }

        tools.push(tool_text);
    }

    tools
}

fn build_step(recipe: &Recipe, step: &cooklang::model::Step, step_number: usize) -> Value {
    let mut step_text = String::new();
    let mut total_seconds: f64 = 0.0;
    let mut has_timers = false;

    for item in &step.items {
        match item {
            Item::Text { value } => {
                step_text.push_str(value);
            }
            &Item::Ingredient { index } => {
                let igr = &recipe.ingredients[index];
                step_text.push_str(&igr.display_name());
            }
            &Item::Cookware { index } => {
                let cw = &recipe.cookware[index];
                step_text.push_str(&cw.name);
            }
            &Item::Timer { index } => {
                let t = &recipe.timers[index];
                if let Some(name) = &t.name {
                    step_text.push_str(name);
                    if t.quantity.is_some() {
                        step_text.push_str(" for ");
                    }
                }
                if let Some(quantity) = &t.quantity {
                    step_text.push_str(&format_quantity_with_unit(quantity));

                    // Accumulate timer duration for timeRequired.
                    // Range values (~{15-30%min}) are averaged: 15-30 min → 22.5 min.
                    let seconds = match quantity.value() {
                        cooklang::quantity::Value::Number(n) => Some(n.value()),
                        cooklang::quantity::Value::Range { start, end } => {
                            Some((start.value() + end.value()) / 2.0)
                        }
                        cooklang::quantity::Value::Text(_) => None,
                    };
                    if let Some(val) = seconds {
                        let multiplier = match quantity.unit().map(|u| u.to_lowercase()).as_deref()
                        {
                            Some("s" | "sec" | "second" | "seconds") => Some(1.0),
                            Some("h" | "hr" | "hour" | "hours") => Some(3600.0),
                            // Cooklang timers without an explicit unit default to minutes
                            Some("m" | "min" | "minute" | "minutes") | None => Some(60.0),
                            Some(_) => None, // unknown unit — skip rather than guess
                        };
                        if let Some(m) = multiplier {
                            total_seconds += val * m;
                            has_timers = true;
                        }
                    }
                }
            }
            &Item::InlineQuantity { index } => {
                let q = &recipe.inline_quantities[index];
                step_text.push_str(&format_quantity_with_unit(q));
            }
        }
    }

    let mut instruction = json!({
        "@type": "HowToStep",
        "position": step_number,
        "text": step_text.trim()
    });

    // Add timeRequired if the step has timers with a positive total duration.
    // The total_secs > 0 guard also prevents emitting a bare "PT" string
    // when all timers round to zero (e.g. ~{0%minutes}).
    let total_secs = total_seconds.round() as i64;
    if has_timers && total_secs > 0 {
        let hours = total_secs / 3600;
        let mins = (total_secs % 3600) / 60;
        let secs = total_secs % 60;

        let mut dur = "PT".to_string();
        if hours > 0 {
            dur.push_str(&format!("{hours}H"));
        }
        if mins > 0 {
            dur.push_str(&format!("{mins}M"));
        }
        if secs > 0 {
            dur.push_str(&format!("{secs}S"));
        }
        instruction["timeRequired"] = json!(dur);
    }

    instruction
}

fn create_instructions_list(recipe: &Recipe) -> Vec<Value> {
    let mut instructions = Vec::new();
    // Step position is global across all sections, consistent with Google's
    // structured data examples for Recipe.
    let mut step_number = 0;

    for section in &recipe.sections {
        let mut section_steps = Vec::new();
        for content in &section.content {
            if let cooklang::Content::Step(step) = content {
                step_number += 1;
                section_steps.push(build_step(recipe, step, step_number));
            }
        }

        if section_steps.is_empty() {
            continue;
        }

        if let Some(name) = &section.name {
            // Wrap in HowToSection only for named sections
            let section_obj = json!({
                "@type": "HowToSection",
                "name": name,
                "itemListElement": section_steps
            });
            instructions.push(section_obj);
        } else {
            // Unnamed sections emit steps flat
            instructions.extend(section_steps);
        }
    }

    instructions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minutes_decompose_into_iso_8601() {
        assert_eq!(minutes_iso(90), "PT1H30M");
        assert_eq!(minutes_iso(120), "PT2H");
        assert_eq!(minutes_iso(30), "PT30M");
        assert_eq!(minutes_iso(45), "PT45M");
        assert_eq!(minutes_iso(1_440), "P1D");
        assert_eq!(minutes_iso(2_880), "P2D");
        assert_eq!(minutes_iso(0), "PT0M");
    }

    /// `metadata.time` is cooklang's own parser: it understands the
    /// `prep time`/`cook time` pair, YAML integers and the `time:` total,
    /// and refuses what it cannot read rather than guessing (#705).
    #[test]
    fn schema_times_come_from_the_shared_parser() {
        let recipe = crate::test_support::parse_recipe(
            "---\nprep time: 10 min\ncook time: 30\n---\n\nBoil @water{}.\n",
            "r",
            1.0,
        )
        .expect("parses")
        .value;
        let mut schema = json!({});
        add_time_fields(&mut schema, &recipe, &Converter::default());
        assert_eq!(schema["prepTime"], json!("PT10M"), "{schema}");
        assert_eq!(schema["cookTime"], json!("PT30M"), "{schema}");
        assert_eq!(schema["totalTime"], json!("PT40M"), "{schema}");

        let recipe = crate::test_support::parse_recipe(
            "---\ntime: 1h30m\n---\n\nBoil @water{}.\n",
            "r",
            1.0,
        )
        .expect("parses")
        .value;
        let mut schema = json!({});
        add_time_fields(&mut schema, &recipe, &Converter::default());
        assert_eq!(schema["totalTime"], json!("PT1H30M"), "{schema}");

        // An unreadable duration is omitted, not emitted as a wrong `PT0M`.
        let recipe = crate::test_support::parse_recipe(
            "---\nprep time: about an hour\n---\n\nBoil @water{}.\n",
            "r",
            1.0,
        )
        .expect("parses")
        .value;
        let mut schema = json!({});
        add_time_fields(&mut schema, &recipe, &Converter::default());
        assert_eq!(schema["prepTime"], Value::Null, "{schema}");
        assert_eq!(schema["totalTime"], Value::Null, "{schema}");
    }

    /// A timer can have only a name, and then nothing follows it.
    #[test]
    fn timer_without_quantity_is_just_its_name() {
        let recipe = crate::test_support::parse_recipe(
            "Then ~rest until cool, about ~resting{5%min}.\n",
            "r",
            1.0,
        )
        .expect("parses")
        .value;
        let steps = create_instructions_list(&recipe);
        assert_eq!(
            steps[0]["text"],
            json!("Then rest until cool, about resting for 5 min.")
        );
        assert_eq!(steps[0]["timeRequired"], json!("PT5M"));
    }

    fn nutrition_of(front_matter: &str) -> Value {
        let text = format!("---\n{front_matter}\n---\n\nBoil @water{{}}.\n");
        let recipe = crate::test_support::parse_recipe(&text, "r", 1.0)
            .expect("parses")
            .value;
        let mut schema = json!({});
        add_nutrition_info(&mut schema, &recipe);
        schema["nutrition"].clone()
    }

    /// Plain lowercase keys (`saturated fat`) and schema.org's (`saturatedFatContent`) are the
    /// same nutrients: the JSON-LD is the same, and it keeps schema.org's names.
    #[test]
    fn plain_keys_export_the_same_json_ld_as_schema_org_ones() {
        let plain = nutrition_of(
            "nutrition:\n  calories: 258\n  fat: 4.8\n  saturated fat: 1.2\n  trans fat: 0.1\n  \
             carbohydrates: 30\n  sugars: 20\n  fiber: 5.3\n  protein: 4.2\n  cholesterol: 12\n  sodium: 200",
        );
        let schema_org = nutrition_of(
            "nutrition:\n  calories: 258\n  fatContent: 4.8\n  saturatedFatContent: 1.2\n  transFatContent: 0.1\n  \
             carbohydrateContent: 30\n  sugarContent: 20\n  fiberContent: 5.3\n  proteinContent: 4.2\n  \
             cholesterolContent: 12\n  sodiumContent: 200",
        );
        assert_eq!(plain, schema_org);
        for key in [
            "fatContent",
            "saturatedFatContent",
            "proteinContent",
            "sodiumContent",
        ] {
            assert!(plain.get(key).is_some(), "{key} is missing from {plain}");
        }
    }

    /// What the table cannot read as an amount goes out as written, as before it (#914 review).
    #[test]
    fn a_value_that_is_not_an_amount_is_exported_as_written() {
        let n =
            nutrition_of("fat: 9 grams protein\nprotein: 12 g per serving\ncalories: \"1,200\"");
        assert_eq!(n["fatContent"], json!("9 grams protein"), "{n}");
        assert_eq!(n["proteinContent"], json!("12 g per serving"), "{n}");
        assert_eq!(n["calories"], json!("1,200 calories"), "{n}");
        // a value that is an amount is still normalised
        let n = nutrition_of("fat: 9 g\ncalories: 250 kcal");
        assert_eq!(n["fatContent"], json!("9.0 g"), "{n}");
        assert_eq!(n["calories"], json!("250 calories"), "{n}");
        // nothing readable and nothing written: no block at all
        assert_eq!(nutrition_of("fat: [1, 2]"), Value::Null);
    }

    /// An amount followed by the name of its own nutrient goes out clean (#936).
    #[test]
    fn an_amount_named_after_its_nutrient_is_exported_clean() {
        let n = nutrition_of(
            "nutrition:\n  calories: 624 calories\n  fat: 25 grams fat\n  protein: 35 grams protein",
        );
        assert_eq!(n["calories"], json!("624 calories"), "{n}");
        assert_eq!(n["fatContent"], json!("25.0 g"), "{n}");
        assert_eq!(n["proteinContent"], json!("35.0 g"), "{n}");
    }

    /// A flat key such as `energy: low` need not be about nutrition, so it counts only when it holds
    /// an amount (#932).
    #[test]
    fn a_flat_key_without_an_amount_is_not_nutrition() {
        assert_eq!(nutrition_of("energy: low"), Value::Null);
        // nor does it hide the key that is about nutrition
        let n = nutrition_of("energy: low\ncalories: 250");
        assert_eq!(n["calories"], json!("250 calories"), "{n}");
        // an amount is still read from every name, and any text inside `nutrition:`
        let n = nutrition_of("energy: 250 kcal\nproteinContent: 4.2 g");
        assert_eq!(n["calories"], json!("250 calories"), "{n}");
        assert_eq!(n["proteinContent"], json!("4.2 g"), "{n}");
        let n = nutrition_of("nutrition:\n  energy: about 250");
        assert_eq!(n["calories"], json!("about 250 calories"), "{n}");
    }

    /// The list form takes the first entry that is an amount of energy, and nothing else.
    #[test]
    fn the_list_form_exports_the_first_amount_of_energy() {
        let n = nutrition_of("nutrition:\n  - \"abc%kcal\"");
        assert_eq!(n, Value::Null, "{n}");
        let n = nutrition_of("nutrition:\n  - \"300%kcal\"\n  - \"90%kcal fat\"");
        assert_eq!(n["calories"], json!("300 calories"), "{n}");
        let n = nutrition_of("nutrition:\n  - \"90%kcal fat\"\n  - \"300%kcal\"");
        assert_eq!(n["calories"], json!("300 calories"), "{n}");
    }
}
