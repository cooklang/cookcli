//! Format a recipe as a standalone Typst document.

use crate::{
    capitalized, number::format_quantity_with_unit, quantity::grouped_quantity_fmt, Labels,
    PaperSize,
};
use cooklang::{
    convert::Converter,
    model::{Item, Section, Step},
    Recipe,
};
use std::io;

/// Write a complete Typst document for `recipe`.
///
/// `margin` is in centimetres and is applied to all four sides.
///
/// The headings and labels are English; [`print_typst_with_labels`] takes others.
pub fn print_typst(
    recipe: &Recipe,
    name: &str,
    scale: f64,
    converter: &Converter,
    writer: impl io::Write,
    paper_size: PaperSize,
    margin: f64,
) -> io::Result<()> {
    print_typst_with_labels(
        recipe,
        name,
        scale,
        converter,
        writer,
        paper_size,
        margin,
        &Labels::default(),
    )
}

/// [`print_typst`] with the headings and labels taken from `labels`.
#[allow(clippy::too_many_arguments)]
pub fn print_typst_with_labels(
    recipe: &Recipe,
    name: &str,
    scale: f64,
    converter: &Converter,
    mut writer: impl io::Write,
    paper_size: PaperSize,
    margin: f64,
    labels: &Labels,
) -> io::Result<()> {
    write_document_header(&mut writer, paper_size, margin)?;

    writeln!(writer)?;
    writeln!(writer, "// BEGIN_RECIPE_CONTENT")?;

    write_title(&mut writer, name, scale)?;

    if let Some(desc) = recipe.metadata.description() {
        write_description(&mut writer, desc)?;
    }

    if let Some(tags) = recipe.metadata.tags() {
        let tags_vec: Vec<String> = tags.into_iter().map(|t| t.to_string()).collect();
        write_tags(&mut writer, &tags_vec)?;
    }

    write_metadata(&mut writer, recipe, labels)?;

    write_ingredients(&mut writer, recipe, converter, labels)?;

    write_cookware(&mut writer, recipe, converter, labels)?;

    write_instructions(&mut writer, recipe, labels)?;

    writeln!(writer, "// END_RECIPE_CONTENT")?;

    write_document_footer(&mut writer)?;

    Ok(())
}

fn write_document_header(
    w: &mut impl io::Write,
    paper_size: PaperSize,
    margin: f64,
) -> io::Result<()> {
    let paper_size = paper_size.typst_name();
    writeln!(
        w,
        r#"#set page(paper: "{paper_size}", margin: (left: {margin}cm, right: {margin}cm, top: {margin}cm, bottom: {margin}cm))"#
    )?;
    writeln!(w)?;
    writeln!(w, r"#set text(size: 11pt)")?;
    writeln!(w)?;
    writeln!(w, r"// Define colors for recipe elements")?;
    writeln!(w, r"#let ingredientcolor = rgb(204, 85, 0)")?;
    writeln!(w, r"#let cookwarecolor = rgb(34, 139, 34)")?;
    writeln!(w, r"#let timercolor = rgb(220, 20, 60)")?;
    writeln!(w)?;
    writeln!(w, r"// Custom commands for recipe elements")?;
    writeln!(
        w,
        "#let ingredient(ingredient) = {{ text(fill: ingredientcolor)[*#ingredient*] }}"
    )?;
    writeln!(
        w,
        r"#let cookware(cookware) = {{ text(fill: cookwarecolor)[*#cookware*] }}"
    )?;
    writeln!(
        w,
        r"#let timer(timer) = {{ text(fill: timercolor)[*#timer*] }}"
    )?;

    Ok(())
}

fn write_document_footer(w: &mut impl io::Write) -> io::Result<()> {
    writeln!(w)?;
    writeln!(w, r"#v(1fr)")?;
    writeln!(w, r"#set align(center)")?;
    writeln!(w, r"#set text(10pt)")?;
    writeln!(w, r"_Created with CookCLI_")?;

    Ok(())
}

fn write_title(w: &mut impl io::Write, name: &str, scale: f64) -> io::Result<()> {
    writeln!(w)?;
    writeln!(w, "// BEGIN_TITLE")?;
    let escaped_name = escape_typst(name);
    writeln!(w, r"#set align(center)")?;
    if scale != 1.0 {
        writeln!(w, r"= {escaped_name} @ {scale}")?;
    } else {
        writeln!(w, r"= {escaped_name}")?;
    }
    writeln!(w, r"#set align(left)")?;
    writeln!(w, r"#v(0.5cm)")?;
    writeln!(w, "// END_TITLE")?;
    writeln!(w)?;
    Ok(())
}

fn write_description(w: &mut impl io::Write, description: &str) -> io::Result<()> {
    comment(w, "DESCRIPTION", description)?;
    writeln!(w, r#"#quote[_"{}"_]"#, escape_typst(description))?;
    writeln!(w)?;
    Ok(())
}

fn write_tags(w: &mut impl io::Write, tags: &[String]) -> io::Result<()> {
    if !tags.is_empty() {
        comment(w, "TAGS", &tags.join(", "))?;
        write!(w, r"*Tags:* ")?;
        for (i, tag) in tags.iter().enumerate() {
            // `#raw("…")`, not a `…` raw span: raw text has no escapes, so
            // the markup map would render `gluten-free` as `gluten\-free`,
            // and a backtick in a tag would end the span. A newline in one
            // is flattened like any other metadata value (#704).
            write!(w, r#"#raw("{}");"#, escape_typst_string(&single_line(tag)))?;
            if i < tags.len() - 1 {
                write!(w, ", ")?;
            }
        }
        writeln!(w)?;
        writeln!(w)?;
    }
    Ok(())
}

fn write_metadata(w: &mut impl io::Write, recipe: &Recipe, labels: &Labels) -> io::Result<()> {
    let mut metadata_items = Vec::new();

    if let Some(servings) = recipe.metadata.servings() {
        let servings = single_line(&servings.to_string());
        comment(w, "SERVINGS", &servings)?;
        metadata_items.push(format!("{}: {servings}", capitalized(&labels.servings)));
    }

    // Get prep time from metadata
    if let Some(prep_time_val) = recipe.metadata.get("prep time") {
        if let Some(prep_time_str) = prep_time_val.as_str() {
            let prep_time_str = single_line(prep_time_str);
            comment(w, "PREP_TIME", &prep_time_str)?;
            metadata_items.push(format!(
                "{}: {prep_time_str}",
                capitalized(&labels.prep_time)
            ));
        }
    }

    // Get cook time from metadata
    if let Some(cook_time_val) = recipe.metadata.get("cook time") {
        if let Some(cook_time_str) = cook_time_val.as_str() {
            let cook_time_str = single_line(cook_time_str);
            comment(w, "COOK_TIME", &cook_time_str)?;
            metadata_items.push(format!(
                "{}: {cook_time_str}",
                capitalized(&labels.cook_time)
            ));
        }
    }

    // Add author if present
    if let Some(author) = recipe.metadata.author() {
        if let Some(author_name) = author.name() {
            comment(w, "AUTHOR", author_name)?;
        }
    }

    // Add source if present
    if let Some(source) = recipe.metadata.source() {
        if let Some(url) = source.url() {
            comment(w, "SOURCE", url)?;
        } else if let Some(name) = source.name() {
            comment(w, "SOURCE", name)?;
        }
    }

    if !metadata_items.is_empty() {
        writeln!(w, "// BEGIN_METADATA")?;
        writeln!(w, r"#set align(center)")?;
        for (i, item) in metadata_items.iter().enumerate() {
            write!(w, "{}", escape_typst(item))?;
            if i < metadata_items.len() - 1 {
                write!(w, r" #h(1em) ")?;
            }
        }
        writeln!(w)?;
        writeln!(w, r"#set align(left)")?;
        writeln!(w, "// END_METADATA")?;
        writeln!(w)?;
    }

    Ok(())
}

fn write_ingredients(
    w: &mut impl io::Write,
    recipe: &Recipe,
    converter: &Converter,
    labels: &Labels,
) -> io::Result<()> {
    if recipe.ingredients.is_empty() {
        return Ok(());
    }

    writeln!(w, "== {}", escape_typst(&labels.ingredients))?;
    writeln!(w)?;

    //Typst does offer a column element, but ut does not balance the element height, instead it fills the parent container height. Balancing is planned for the future now. I think it's best to omit multiple columns for now.
    //writeln!(w, r"\begin{{multicols}}{{2}}")?;

    for entry in recipe.group_ingredients(converter) {
        let ingredient = entry.ingredient;

        if !ingredient.modifiers().should_be_listed() {
            continue;
        }

        write!(w, r"- ")?;

        if !entry.quantity.is_empty() {
            write!(
                w,
                r"*{}* ",
                escape_typst(&grouped_quantity_fmt(&entry.quantity))
            )?;
        }

        if let Some(reference) = &ingredient.reference {
            let sep = crate::REFERENCE_SEPARATOR;
            let path = reference.components.join(sep);
            write!(
                w,
                r#"#ingredient("{}");"#,
                escape_typst_string(&ingredient.display_name())
            )?;
            write!(
                w,
                r" _(see recipe: {}{}{})_",
                escape_typst(&path),
                sep,
                escape_typst(&ingredient.name)
            )?;
        } else {
            write!(
                w,
                r#"#ingredient("{}");"#,
                escape_typst_string(&ingredient.display_name())
            )?;
        }

        if ingredient.modifiers().is_optional() {
            write!(w, " _({})_", escape_typst(&labels.optional))?;
        }

        if let Some(note) = &ingredient.note {
            write!(w, r" --- {}", escape_typst(note))?;
        }

        writeln!(w)?;
    }

    writeln!(w)?;

    Ok(())
}

fn write_cookware(
    w: &mut impl io::Write,
    recipe: &Recipe,
    converter: &Converter,
    labels: &Labels,
) -> io::Result<()> {
    if recipe.cookware.is_empty() {
        return Ok(());
    }

    writeln!(w, "== {}", escape_typst(&labels.cookware))?;
    writeln!(w)?;

    for item in recipe.group_cookware(converter) {
        let cw = item.cookware;

        write!(w, r"- ")?;

        if !item.quantity.is_empty() {
            write!(
                w,
                r"*{}* ",
                escape_typst(&grouped_quantity_fmt(&item.quantity))
            )?;
        }

        write!(
            w,
            r#"#cookware("{}");"#,
            escape_typst_string(cw.display_name())
        )?;

        if cw.modifiers().is_optional() {
            write!(w, " _({})_", escape_typst(&labels.optional))?;
        }

        if let Some(note) = &cw.note {
            write!(w, r" --- {}", escape_typst(note))?;
        }

        writeln!(w)?;
    }

    writeln!(w)?;

    Ok(())
}

fn write_instructions(w: &mut impl io::Write, recipe: &Recipe, labels: &Labels) -> io::Result<()> {
    writeln!(w, "== {}", escape_typst(&labels.instructions))?;
    writeln!(w)?;

    for (idx, section) in recipe.sections.iter().enumerate() {
        write_section(w, section, recipe, idx + 1, labels)?;
    }

    Ok(())
}

fn write_section(
    w: &mut impl io::Write,
    section: &Section,
    recipe: &Recipe,
    num: usize,
    labels: &Labels,
) -> io::Result<()> {
    if section.name.is_some() || recipe.sections.len() > 1 {
        if let Some(name) = &section.name {
            writeln!(w, r"=== {}", escape_typst(name))?;
        } else {
            writeln!(w, "=== {}", escape_typst(&labels.section(num)))?;
        }
        writeln!(w)?;
    }

    for content in &section.content {
        match content {
            cooklang::Content::Step(step) => {
                write_step(w, step, recipe)?;
            }
            cooklang::Content::Text(text) => {
                if text.trim() != "-" {
                    writeln!(w)?;
                    writeln!(
                        w,
                        "_{}: {}_",
                        escape_typst(&labels.note),
                        escape_typst(text.trim())
                    )?;
                    writeln!(w)?;
                }
            }
        }
    }

    writeln!(w)?;

    Ok(())
}

fn write_step(w: &mut impl io::Write, step: &Step, recipe: &Recipe) -> io::Result<()> {
    write!(w, r"+ ")?;

    for item in &step.items {
        match item {
            Item::Text { value } => {
                write!(w, "{}", escape_typst(value))?;
            }
            &Item::Ingredient { index } => {
                let igr = &recipe.ingredients[index];
                write!(
                    w,
                    r#"#ingredient("{}");"#,
                    escape_typst_string(&igr.display_name())
                )?;
            }
            &Item::Cookware { index } => {
                let cw = &recipe.cookware[index];
                write!(w, r#"#cookware("{}");"#, escape_typst_string(&cw.name))?;
            }
            &Item::Timer { index } => {
                let t = &recipe.timers[index];
                let timer_text = match (&t.name, &t.quantity) {
                    (Some(name), Some(quantity)) => {
                        format!("{name}: {}", format_quantity_with_unit(quantity))
                    }
                    (Some(name), None) => name.clone(),
                    (None, Some(quantity)) => format_quantity_with_unit(quantity),
                    (None, None) => String::new(),
                };
                write!(w, r#"#timer("{}");"#, escape_typst_string(&timer_text))?;
            }
            &Item::InlineQuantity { index } => {
                let q = &recipe.inline_quantities[index];
                write!(w, r"*{}*", escape_typst(&format_quantity_with_unit(q)))?;
            }
        }
    }

    writeln!(w)?;

    Ok(())
}

fn escape_typst(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\\' => r"\\".to_string(),
            '{' => r"\{".to_string(),
            '}' => r"\}".to_string(),
            '$' => r"\$".to_string(),
            '&' => r"\&".to_string(),
            '#' => r"\#".to_string(),
            '^' => r"\^".to_string(),
            '_' => r"\_".to_string(),
            '~' => r"\~".to_string(),
            '%' => r"\%".to_string(),
            '<' => r"\<".to_string(),
            '>' => r"\>".to_string(),
            '`' => r"\`".to_string(),
            '@' => r"\@".to_string(),
            '=' => r"\=".to_string(),
            '-' => r"\-".to_string(),
            '+' => r"\+".to_string(),
            '/' => r"\/".to_string(),
            '*' => r"\*".to_string(),
            // A `[` after a call is read as its content argument, and a
            // `]` closes one early — `#quote[_"…"_]` included.
            '[' => r"\[".to_string(),
            ']' => r"\]".to_string(),
            _ => c.to_string(),
        })
        .collect()
}

/// Write `// KEY: value` with the value flattened to a single line.
///
/// Every comment that carries metadata text goes through here, so a
/// newline in a value cannot slip a line past the `//` and be typeset as
/// arbitrary Typst.
fn comment(w: &mut impl io::Write, key: &str, value: &str) -> io::Result<()> {
    writeln!(w, "// {key}: {}", single_line(value))
}

/// Flatten a metadata value to a single line.
///
/// Metadata comes from YAML frontmatter, where a block scalar carries
/// newlines — and double-quoted YAML scalars can carry `\v`, `\f`, `\N`,
/// `\L` and `\P` too. Typst's lexer ends a `//` comment on every one of
/// them (any control character, plus U+2028 and U+2029), so all become a
/// space here.
fn single_line(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || c == '\u{2028}' || c == '\u{2029}' {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// Escape for a Typst *string literal* (`#name("...")`).
///
/// Strings are not markup: `\` and `"` are the only characters with an
/// escape, so the markup map produced invalid input on two fronts — `\-`
/// for a hyphen is not a valid string escape, and a bare `"` terminated
/// the literal early enough to inject arbitrary Typst.
fn escape_typst_string(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\\' => r"\\".to_string(),
            '"' => r#"\""#.to_string(),
            _ => c.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::parse_recipe;
    use cooklang::Converter;

    fn rendered(frontmatter: &str) -> String {
        let recipe = parse_recipe(frontmatter, "t", 1.0).unwrap().value;
        let mut out = Vec::new();
        print_typst(
            &recipe,
            "t",
            1.0,
            &Converter::default(),
            &mut out,
            PaperSize::A4,
            2.5,
        )
        .unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn multiline_metadata_stays_in_the_comment() {
        let out = rendered("---\nprep time: |\n  10\n  #emph[evil]\n---\n\nMix @flour{2%cups}.\n");
        // Outside a `//` comment the payload may only appear escaped
        // (`\#emph[evil]`); a bare `#emph[evil]` would run as markup.
        for line in out.lines() {
            assert!(
                line.starts_with("//")
                    || !line.replace(r"\#emph[evil]", "").contains("#emph[evil]"),
                "escaped comment: {line}"
            );
        }
    }

    /// `Servings::Text` accepts any non-numeric string, so a block scalar
    /// under `servings` reached `// SERVINGS:` raw before (#704).
    #[test]
    fn multiline_servings_stays_in_the_comment() {
        let out =
            rendered("---\nservings: |\n  4\n  #read(\"evil\")\n---\n\nMix @flour{2%cups}.\n");
        for line in out.lines() {
            assert!(
                line.starts_with("//") || !line.replace(r"\#read(", "").contains("#read("),
                "escaped comment: {line}"
            );
        }
    }

    /// Typst's lexer ends a `//` comment on more than `\r` and `\n`:
    /// vertical tab, form feed, NEL, line separator and paragraph
    /// separator all do. YAML double-quoted scalars carry them as
    /// `\v \f \N \L \P` (#704).
    #[test]
    fn every_typst_line_terminator_stays_in_the_comment() {
        for (escape, name) in [
            ('\r', "CR"),
            ('\u{b}', "VT"),
            ('\u{c}', "FF"),
            ('\u{85}', "NEL"),
            ('\u{2028}', "LS"),
            ('\u{2029}', "PS"),
        ] {
            let mut w = Vec::new();
            comment(&mut w, "KEY", &format!("before{escape}#read(\"evil\")")).unwrap();
            let line = String::from_utf8(w).unwrap();
            assert_eq!(
                line.trim_end_matches(['\r', '\n']),
                "// KEY: before #read(\"evil\")",
                "{name} must flatten"
            );
        }
    }

    /// The other metadata comments — author, source, tags — take the same
    /// helper; one multiline source exercises all of them through the
    /// document (#704).
    #[test]
    fn multiline_source_author_and_tags_stay_in_comments() {
        let out = rendered(
            "---\nsource: |\n  a\n  #read(\"s\")\nauthor: |\n  b\n  #read(\"a\")\ntags:\n  - \"c\\v#read(\\\"t\\\")\"\n---\n\nMix @flour{2%cups}.\n",
        );
        for line in out.lines() {
            // `#read(` inside a `#raw("…")` string is text — its `"` is
            // escaped — so only a bare `#read("` is a call.
            assert!(
                line.starts_with("//") || !line.replace(r#"\#read(""#, "").contains(r#"#read(""#),
                "escaped comment: {line}"
            );
        }
    }

    /// `"` and `\` must not terminate a `#name("…")` string early — markup
    /// escaping left `"` raw and wrote `\-` for a hyphen, which is not a
    /// valid string escape (#703).
    #[test]
    fn string_escapes_stay_inside_the_literal() {
        let out =
            rendered("Season with @mom's \"special\" salt{1%tsp} and @all-purpose flour{2%cups}.");
        assert!(
            out.contains(r#"#ingredient("mom's \"special\" salt");"#),
            "{out}"
        );
        // Hyphens are not markup inside a string: `all\-purpose` would be an
        // invalid escape there.
        assert!(
            out.contains(r#"#ingredient("all-purpose flour");"#),
            "{out}"
        );
    }

    /// The same rule at the other string call sites: cookware and timer
    /// names with a `"` or a `\` must not terminate `#cookware("…")` /
    /// `#timer("…")` early.
    #[test]
    fn cookware_and_timer_strings_stay_escaped() {
        let out = rendered("Use the #mom's \"big\" pan{} and wait ~rest\\\\ now{10%min}.");
        assert!(out.contains(r#"#cookware("mom's \"big\" pan");"#), "{out}");
        assert!(out.contains(r#"#timer("rest\\ now: 10 min");"#), "{out}");
    }

    /// A timer can have only a name, and then nothing follows it.
    #[test]
    fn timer_without_quantity_is_just_its_name() {
        let out = rendered("Then ~rest until cool, about ~resting{5%min}.");
        assert!(out.contains(r#"#timer("rest");"#), "{out}");
        assert!(out.contains(r#"#timer("resting: 5 min");"#), "{out}");
    }

    /// `[` right after a call is its content argument to Typst, so a step
    /// written `@salt{}[to taste]` did not compile; a `]` in a description
    /// closed `#quote[_"…"_]` early. Both are escaped now.
    #[test]
    fn markup_brackets_are_escaped() {
        let out = rendered("---\ndescription: \"a ] b\"\n---\n\nSalt @salt{}[to taste].");
        assert!(out.contains(r"\[to taste\]"), "{out}");
        assert!(out.contains(r"a \] b"), "{out}");
    }

    /// A call in markup keeps reading while `(`, `[` or `.ident` follows it:
    /// `~{5%min}.at("zz", default: panic(read("f")))` evaluated the argument.
    /// Every emitted call is terminated with `;`, which Typst consumes, so
    /// what follows is text again (#703).
    #[test]
    fn calls_are_terminated_before_text() {
        let out = rendered("Wait ~{5%min}.at(\"zz\") and @salt{1%g}(n)(x) then #pan{}.Then.\n");
        assert!(out.contains(r#"#timer("5 min");.at("zz")"#), "{out}");
        assert!(out.contains(r#"#ingredient("salt");(x)"#), "{out}");
        assert!(out.contains(r#"#cookware("pan");.Then."#), "{out}");
    }

    /// Tags render through `#raw("…")`: raw text has no escapes, so markup
    /// escaping printed `gluten\-free`, and a backtick ended the span.
    #[test]
    fn tags_render_as_raw_strings() {
        let out = rendered("---\ntags:\n  - gluten-free\n  - \"it`s\"\n---\n\nMix @flour{2%cups}.");
        assert!(out.contains(r#"#raw("gluten-free");"#), "{out}");
        assert!(out.contains(r#"#raw("it`s");"#), "{out}");
    }

    #[test]
    fn string_escape_covers_backslash_and_quote_only() {
        assert_eq!(escape_typst_string("a\\b\"c"), r#"a\\b\"c"#);
        assert_eq!(escape_typst("a[b]c"), r"a\[b\]c");
    }
}
