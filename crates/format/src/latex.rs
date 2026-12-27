//! Format a recipe as a standalone LaTeX document.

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

/// Write a complete LaTeX document for `recipe`.
///
/// `margin` is in centimetres and is applied to all four sides.
///
/// The headings and labels are English; [`print_latex_with_labels`] takes others.
pub fn print_latex(
    recipe: &Recipe,
    name: &str,
    scale: f64,
    converter: &Converter,
    writer: impl io::Write,
    paper_size: PaperSize,
    margin: f64,
) -> io::Result<()> {
    print_latex_with_labels(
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

/// [`print_latex`] with the headings and labels taken from `labels`.
#[allow(clippy::too_many_arguments)]
pub fn print_latex_with_labels(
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

    writeln!(writer, "% BEGIN_RECIPE_CONTENT")?;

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

    writeln!(writer, "% END_RECIPE_CONTENT")?;

    write_document_footer(&mut writer)?;

    Ok(())
}

fn write_document_header(
    w: &mut impl io::Write,
    paper_size: PaperSize,
    margin: f64,
) -> io::Result<()> {
    let paper_size = paper_size.latex_name();
    writeln!(w, r"\documentclass[11pt,{paper_size}]{{article}}")?;
    writeln!(w, r"\usepackage[utf8]{{inputenc}}")?;
    writeln!(w, r"\usepackage[T1]{{fontenc}}")?;
    writeln!(w, r"\usepackage{{lmodern}}")?;
    writeln!(w, r"\usepackage{{textcomp}}")?;
    writeln!(w, r"\usepackage{{microtype}}")?;
    writeln!(w, r"\usepackage{{enumitem}}")?;
    writeln!(w, r"\usepackage{{multicol}}")?;
    writeln!(w, r"\usepackage{{graphicx}}")?;
    writeln!(w, r"\usepackage{{xcolor}}")?;
    writeln!(w, r"\usepackage{{titlesec}}")?;
    writeln!(w, r"\usepackage{{geometry}}")?;
    writeln!(w, r"\usepackage{{hyperref}}")?;
    writeln!(w)?;
    writeln!(
        w,
        r"\geometry{{left={margin}cm,right={margin}cm,top={margin}cm,bottom={margin}cm}}"
    )?;
    writeln!(w)?;
    writeln!(w, r"% Define colors for recipe elements")?;
    writeln!(w, r"\definecolor{{ingredientcolor}}{{RGB}}{{204, 85, 0}}")?;
    writeln!(w, r"\definecolor{{cookwarecolor}}{{RGB}}{{34, 139, 34}}")?;
    writeln!(w, r"\definecolor{{timercolor}}{{RGB}}{{220, 20, 60}}")?;
    writeln!(w)?;
    writeln!(w, r"% Custom commands for recipe elements")?;
    writeln!(
        w,
        r"\newcommand{{\ingredient}}[1]{{\textcolor{{ingredientcolor}}{{\textbf{{#1}}}}}}"
    )?;
    writeln!(
        w,
        r"\newcommand{{\cookware}}[1]{{\textcolor{{cookwarecolor}}{{\textbf{{#1}}}}}}"
    )?;
    writeln!(
        w,
        r"\newcommand{{\timer}}[1]{{\textcolor{{timercolor}}{{\textbf{{#1}}}}}}"
    )?;
    writeln!(w)?;
    writeln!(w, r"% Customize section headers")?;
    writeln!(
        w,
        r"\titleformat{{\section}}{{\Large\bfseries}}{{}}{{0em}}{{}}"
    )?;
    writeln!(
        w,
        r"\titleformat{{\subsection}}{{\large\bfseries}}{{}}{{0em}}{{}}"
    )?;
    writeln!(w)?;
    writeln!(w, r"\begin{{document}}")?;
    writeln!(w)?;
    writeln!(w, r"\pagestyle{{empty}}")?;
    writeln!(w)?;
    Ok(())
}

fn write_document_footer(w: &mut impl io::Write) -> io::Result<()> {
    writeln!(w)?;
    writeln!(w, r"\vfill")?;
    writeln!(w, r"\begin{{center}}")?;
    writeln!(w, r"\small\textit{{Created with CookCLI}}")?;
    writeln!(w, r"\end{{center}}")?;
    writeln!(w)?;
    writeln!(w, r"\end{{document}}")?;
    Ok(())
}

fn write_title(w: &mut impl io::Write, name: &str, scale: f64) -> io::Result<()> {
    writeln!(w, "% BEGIN_TITLE")?;
    let escaped_name = escape_latex(name);
    if scale != 1.0 {
        writeln!(w, r"\begin{{center}}")?;
        writeln!(w, r"\huge\textbf{{{escaped_name} @ {scale}}}")?;
        writeln!(w, r"\end{{center}}")?;
    } else {
        writeln!(w, r"\begin{{center}}")?;
        writeln!(w, r"\huge\textbf{{{escaped_name}}}")?;
        writeln!(w, r"\end{{center}}")?;
    }
    writeln!(w, r"\vspace{{0.5cm}}")?;
    writeln!(w, "% END_TITLE")?;
    writeln!(w)?;
    Ok(())
}

fn write_description(w: &mut impl io::Write, description: &str) -> io::Result<()> {
    comment(w, "DESCRIPTION", description)?;
    writeln!(w, r"\begin{{quote}}")?;
    writeln!(w, r"\textit{{{}}}", escape_latex(description))?;
    writeln!(w, r"\end{{quote}}")?;
    writeln!(w)?;
    Ok(())
}

fn write_tags(w: &mut impl io::Write, tags: &[String]) -> io::Result<()> {
    if !tags.is_empty() {
        comment(w, "TAGS", &tags.join(", "))?;
        write!(w, r"\textbf{{Tags:}} ")?;
        for (i, tag) in tags.iter().enumerate() {
            write!(w, r"\texttt{{{}}}", escape_latex(&single_line(tag)))?;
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
        writeln!(w, "% BEGIN_METADATA")?;
        writeln!(w, r"\begin{{center}}")?;
        for (i, item) in metadata_items.iter().enumerate() {
            write!(w, "{}", escape_latex(item))?;
            if i < metadata_items.len() - 1 {
                write!(w, r" \quad ")?;
            }
        }
        writeln!(w)?;
        writeln!(w, r"\end{{center}}")?;
        writeln!(w, "% END_METADATA")?;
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

    writeln!(w, r"\section*{{{}}}", escape_latex(&labels.ingredients))?;
    writeln!(w)?;

    writeln!(w, r"\begin{{multicols}}{{2}}")?;
    writeln!(w, r"\begin{{itemize}}[leftmargin=*]")?;

    for entry in recipe.group_ingredients(converter) {
        let ingredient = entry.ingredient;

        if !ingredient.modifiers().should_be_listed() {
            continue;
        }

        write!(w, r"\item ")?;

        if !entry.quantity.is_empty() {
            write!(
                w,
                r"\textbf{{{}}} ",
                escape_latex(&grouped_quantity_fmt(&entry.quantity))
            )?;
        }

        if let Some(reference) = &ingredient.reference {
            let sep = crate::REFERENCE_SEPARATOR;
            let path = reference.components.join(sep);
            write!(
                w,
                r"\ingredient{{{}}}",
                escape_latex(&ingredient.display_name())
            )?;
            write!(
                w,
                r" \textit{{(see recipe: {}{}{})}}",
                escape_latex(&path),
                sep,
                escape_latex(&ingredient.name)
            )?;
        } else {
            write!(
                w,
                r"\ingredient{{{}}}",
                escape_latex(&ingredient.display_name())
            )?;
        }

        if ingredient.modifiers().is_optional() {
            write!(w, r" \textit{{({})}}", escape_latex(&labels.optional))?;
        }

        if let Some(note) = &ingredient.note {
            write!(w, r" --- {}", escape_latex(note))?;
        }

        writeln!(w)?;
    }

    writeln!(w, r"\end{{itemize}}")?;
    writeln!(w, r"\end{{multicols}}")?;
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

    writeln!(w, r"\section*{{{}}}", escape_latex(&labels.cookware))?;
    writeln!(w)?;

    writeln!(w, r"\begin{{itemize}}[leftmargin=*]")?;

    for item in recipe.group_cookware(converter) {
        let cw = item.cookware;

        write!(w, r"\item ")?;

        if !item.quantity.is_empty() {
            write!(
                w,
                r"\textbf{{{}}} ",
                escape_latex(&grouped_quantity_fmt(&item.quantity))
            )?;
        }

        write!(w, r"\cookware{{{}}}", escape_latex(cw.display_name()))?;

        if cw.modifiers().is_optional() {
            write!(w, r" \textit{{({})}}", escape_latex(&labels.optional))?;
        }

        if let Some(note) = &cw.note {
            write!(w, r" --- {}", escape_latex(note))?;
        }

        writeln!(w)?;
    }

    writeln!(w, r"\end{{itemize}}")?;
    writeln!(w)?;

    Ok(())
}

fn write_instructions(w: &mut impl io::Write, recipe: &Recipe, labels: &Labels) -> io::Result<()> {
    writeln!(w, r"\section*{{{}}}", escape_latex(&labels.instructions))?;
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
            writeln!(w, r"\subsection*{{{}}}", escape_latex(name))?;
        } else {
            writeln!(w, r"\subsection*{{{}}}", escape_latex(&labels.section(num)))?;
        }
        writeln!(w)?;
    }

    // The list starts at the first step: LaTeX stops at text before the first
    // `\item`, and at a list without one.
    let mut in_list = false;

    for content in &section.content {
        match content {
            cooklang::Content::Step(step) => {
                if !in_list {
                    writeln!(w, r"\begin{{enumerate}}")?;
                    in_list = true;
                }
                write_step(w, step, recipe)?;
            }
            cooklang::Content::Text(text) => {
                if text.trim() != "-" {
                    writeln!(w)?;
                    writeln!(
                        w,
                        r"\textit{{{}: {}}}",
                        escape_latex(&labels.note),
                        escape_latex(text.trim())
                    )?;
                    writeln!(w)?;
                }
            }
        }
    }

    if in_list {
        writeln!(w, r"\end{{enumerate}}")?;
    }
    writeln!(w)?;

    Ok(())
}

fn write_step(w: &mut impl io::Write, step: &Step, recipe: &Recipe) -> io::Result<()> {
    write!(w, r"\item ")?;

    for item in &step.items {
        match item {
            Item::Text { value } => {
                write!(w, "{}", escape_latex(value))?;
            }
            &Item::Ingredient { index } => {
                let igr = &recipe.ingredients[index];
                write!(w, r"\ingredient{{{}}}", escape_latex(&igr.display_name()))?;
            }
            &Item::Cookware { index } => {
                let cw = &recipe.cookware[index];
                write!(w, r"\cookware{{{}}}", escape_latex(&cw.name))?;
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
                write!(w, r"\timer{{{}}}", escape_latex(&timer_text))?;
            }
            &Item::InlineQuantity { index } => {
                let q = &recipe.inline_quantities[index];
                write!(
                    w,
                    r"\textbf{{{}}}",
                    escape_latex(&format_quantity_with_unit(q))
                )?;
            }
        }
    }

    writeln!(w)?;

    Ok(())
}

fn escape_latex(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\\' => r"\textbackslash{}".to_string(),
            '{' => r"\{".to_string(),
            '}' => r"\}".to_string(),
            '$' => r"\$".to_string(),
            '&' => r"\&".to_string(),
            '#' => r"\#".to_string(),
            '^' => r"\^{}".to_string(),
            '_' => r"\_".to_string(),
            '~' => r"\~{}".to_string(),
            '%' => r"\%".to_string(),
            '<' => r"\textless{}".to_string(),
            '>' => r"\textgreater{}".to_string(),
            // Right after `\item`, a `[` starts the label of the item.
            '[' => "{[}".to_string(),
            '|' => r"\textbar{}".to_string(),
            '°' => r"\textdegree{}".to_string(),
            '½' => r"\textonehalf{}".to_string(),
            '¼' => r"\textonequarter{}".to_string(),
            '¾' => r"\textthreequarters{}".to_string(),
            // The other fractions have no command of their own.
            '⅓' => fraction(1, 3),
            '⅔' => fraction(2, 3),
            '⅕' => fraction(1, 5),
            '⅖' => fraction(2, 5),
            '⅗' => fraction(3, 5),
            '⅘' => fraction(4, 5),
            '⅙' => fraction(1, 6),
            '⅚' => fraction(5, 6),
            '⅛' => fraction(1, 8),
            '⅜' => fraction(3, 8),
            '⅝' => fraction(5, 8),
            '⅞' => fraction(7, 8),
            '×' => r"\texttimes{}".to_string(),
            '÷' => r"\textdiv{}".to_string(),
            '–' => r"\textendash{}".to_string(),
            '—' => r"\textemdash{}".to_string(),
            '€' => r"\texteuro{}".to_string(),
            '£' => r"\textsterling{}".to_string(),
            '™' => r"\texttrademark{}".to_string(),
            '®' => r"\textregistered{}".to_string(),
            '©' => r"\textcopyright{}".to_string(),
            _ => c.to_string(),
        })
        .collect()
}

fn fraction(numerator: u8, denominator: u8) -> String {
    format!(r"$\frac{{{numerator}}}{{{denominator}}}$")
}

/// Write `% KEY: value` with the value flattened to a single line.
///
/// Every comment that carries metadata text goes through here, so a
/// newline in a value cannot slip a line past the `%` and be typeset as
/// arbitrary LaTeX.
fn comment(w: &mut impl io::Write, key: &str, value: &str) -> io::Result<()> {
    writeln!(w, "% {key}: {}", single_line(value))
}

/// Flatten a metadata value to a single line.
///
/// Metadata comes from YAML frontmatter, where a block scalar carries
/// newlines. Written into a `%` comment — or anywhere else a newline
/// reaches the document — the tail of the value leaves the comment and is
/// typeset as arbitrary LaTeX.
fn single_line(text: &str) -> String {
    text.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::parse_recipe;
    use cooklang::Converter;

    fn rendered(frontmatter: &str) -> String {
        let recipe = parse_recipe(frontmatter, "t", 1.0).unwrap().value;
        let mut out = Vec::new();
        print_latex(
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
        let out =
            rendered("---\nprep time: |\n  10\n  \\textbf{injected}\n---\n\nMix @flour{2%cups}.\n");
        // Outside a `%` comment the payload may only appear escaped; a bare
        // `\textbf{injected}` line would run as markup.
        for line in out.lines() {
            assert!(
                line.starts_with('%') || !line.contains(r"\textbf{injected}"),
                "escaped comment: {line}"
            );
        }
    }

    /// `Servings::Text` accepts any non-numeric string, so a block scalar
    /// under `servings` reached `% SERVINGS:` raw before (#704).
    #[test]
    fn multiline_servings_stays_in_the_comment() {
        let out = rendered("---\nservings: |\n  4\n  \\input{evil}\n---\n\nMix @flour{2%cups}.\n");
        for line in out.lines() {
            assert!(
                line.starts_with('%') || !line.contains(r"\input{evil}"),
                "escaped comment: {line}"
            );
        }
    }

    /// A lone `\r` ends a LaTeX input line just like `\n` does.
    #[test]
    fn carriage_return_in_metadata_stays_in_the_comment() {
        let out = rendered("---\nauthor: \"me\\revil\"\n---\n\nMix @flour{2%cups}.\n");
        assert!(out.lines().any(|l| l == "% AUTHOR: me evil"), "{out}");
    }

    #[test]
    fn a_literal_backslash_escapes_as_textbackslash() {
        // `\\` is a LaTeX line break, not a backslash: the name would lose
        // the character and gain an unwanted line break.
        assert_eq!(
            escape_latex(r"Special 100% \chars"),
            r"Special 100\% \textbackslash{}chars"
        );
    }

    /// A timer can have only a name, and then nothing follows it.
    #[test]
    fn timer_without_quantity_is_just_its_name() {
        let out = rendered("Then ~rest until cool, about ~resting{5%min}.\n");
        assert!(out.contains(r"\timer{rest} until"), "{out}");
        assert!(out.contains(r"\timer{resting: 5 min}"), "{out}");
    }

    /// The lines from the first list on, without the blank ones.
    fn instructions(recipe: &str) -> Vec<String> {
        rendered(recipe)
            .lines()
            .skip_while(|line| !line.starts_with(r"\section*{Instructions}"))
            .skip(1)
            .take_while(|line| !line.starts_with('%'))
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// LaTeX stops with "perhaps a missing \item" at text before the first step.
    #[test]
    fn a_note_before_the_first_step_is_outside_the_list() {
        assert_eq!(
            instructions("> Start a day ahead.\n\nMix it.\n\n> Cover it.\n\nBake it.\n"),
            [
                r"\textit{Note: Start a day ahead.}",
                r"\begin{enumerate}",
                r"\item Mix it.",
                r"\textit{Note: Cover it.}",
                r"\item Bake it.",
                r"\end{enumerate}",
            ]
        );
    }

    #[test]
    fn a_section_without_steps_has_no_list() {
        assert_eq!(
            instructions("== Tips ==\n\n> Serve it cold.\n"),
            [r"\subsection*{Tips}", r"\textit{Note: Serve it cold.}"]
        );
    }

    #[test]
    fn a_step_can_start_with_a_bracket() {
        assert_eq!(
            instructions("[Optional] Toast it.\n")[1],
            r"\item {[}Optional] Toast it."
        );
    }

    #[test]
    fn fractions_use_commands_that_exist() {
        assert_eq!(
            escape_latex("½, 1⅓ or ⅞ cup"),
            r"\textonehalf{}, 1$\frac{1}{3}$ or $\frac{7}{8}$ cup"
        );
    }
}
