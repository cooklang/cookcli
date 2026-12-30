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

use anyhow::{Context as _, Result};
use clap::{Args, ValueEnum};
use std::io::Read;

use camino::Utf8PathBuf;
use fluent_templates::Loader;
use unic_langid::LanguageIdentifier;

use crate::{
    util::{
        format::{self, Style},
        split_recipe_name_and_scaling_factor, write_to_output, PARSER,
    },
    web::{
        i18n::LOCALES,
        language::{parse_lang_arg, system_language},
    },
    Context,
};

#[derive(Debug, Args)]
pub struct ReadArgs {
    #[command(flatten)]
    input: super::RecipeInputArgs,

    /// File to write output (stdout if not specified)
    ///
    /// The output format can be automatically inferred from the file
    /// extension (.json, .yaml, .md, .cook, .tex, .typ, .txt)
    #[arg(short, long, value_hint = clap::ValueHint::FilePath)]
    output: Option<Utf8PathBuf>,

    /// Output format for the recipe
    ///
    /// Available formats:
    ///   human    - Human-readable text with formatting (default)
    ///   json     - JSON representation of the recipe data
    ///   yaml     - YAML representation of the recipe data
    ///   cooklang - Regenerated Cooklang format
    ///   markdown - Markdown formatted recipe
    ///   latex    - LaTeX formatted recipe for creating cookbooks
    ///   typst    - Typst formatted recipe for creating cookbooks
    ///   schema   - Schema.org Recipe JSON-LD format
    ///
    /// If not specified, format is inferred from output file extension.
    #[arg(short, long, value_enum)]
    format: Option<OutputFormat>,

    /// Enable pretty formatting for structured output
    ///
    /// Adds indentation and formatting to JSON and YAML output.
    /// Has no effect on human, cooklang, or markdown formats.
    #[arg(long)]
    pretty: bool,

    /// Paper size for LaTeX and Typst output (default: a4)
    ///
    /// Has no effect on other formats.
    #[arg(short = 'p', long, value_enum)]
    paper_size: Option<PaperSizeArg>,

    /// Page margin in centimeters for LaTeX and Typst output (default: 2.5)
    ///
    /// Applied equally to all four sides. Has no effect on other formats.
    #[arg(short, long)]
    margin: Option<f64>,

    /// Language of the headings and labels
    ///
    /// Translates what CookCLI writes around the recipe (Ingredients,
    /// Steps, servings, ...) in human, Markdown, LaTeX and Typst output;
    /// the recipe text itself is printed as written.
    ///
    /// Defaults to the locale in LC_ALL, LC_MESSAGES or LANG (then the
    /// system locale), falling back to en-US. Accepts a BCP-47 tag like
    /// `de-DE`, or a bare language code like `de`. Supported: en-US, de-DE,
    /// nl-NL, fr-FR, es-ES, eu-ES, sv-SE, it-IT, ja-JP, el-GR,
    /// zh-CN, cs-CZ, ar-SA, tr-TR.
    #[arg(long, value_parser = parse_lang_arg)]
    lang: Option<LanguageIdentifier>,
}

/// The formatters' headings and labels in `lang`, from the Fluent messages.
fn labels(lang: &LanguageIdentifier) -> format::Labels {
    let t = |key: &str| LOCALES.lookup(lang, key);
    let mut labels = format::Labels::default();
    labels.ingredients = t("cli-recipe-ingredients");
    labels.cookware = t("cli-recipe-cookware");
    labels.steps = t("cli-recipe-steps");
    labels.instructions = t("cli-recipe-instructions");
    labels.description = t("cli-recipe-description");
    // The formatters number the section themselves, replacing `%n`.
    labels.section = LOCALES.lookup_with_args(
        lang,
        "cli-recipe-section",
        &std::collections::HashMap::from([(
            std::borrow::Cow::Borrowed("number"),
            fluent::FluentValue::from("%n"),
        )]),
    );
    labels.optional = t("cli-recipe-optional");
    labels.note = t("cli-recipe-note");
    labels.recipe = t("cli-recipe-recipe");
    labels.author = t("cli-recipe-author");
    labels.source = t("cli-recipe-source");
    labels.time = t("cli-recipe-time");
    labels.prep_time = t("cli-recipe-prep-time");
    labels.cook_time = t("cli-recipe-cook-time");
    labels.total_time = t("cli-recipe-total-time");
    labels.servings = t("cli-recipe-servings");
    labels
}

/// Clap's view of [`format::PaperSize`].
///
/// The paper names themselves live in `cookcli-core`, which must not depend on
/// clap; this enum exists only to derive [`ValueEnum`], and its variants must
/// stay in step with core's so that `--paper-size` keeps accepting the same
/// values.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum PaperSizeArg {
    A4,
    Letter,
    A5,
    Legal,
}

impl From<PaperSizeArg> for format::PaperSize {
    fn from(value: PaperSizeArg) -> Self {
        match value {
            PaperSizeArg::A4 => format::PaperSize::A4,
            PaperSizeArg::Letter => format::PaperSize::Letter,
            PaperSizeArg::A5 => format::PaperSize::A5,
            PaperSizeArg::Legal => format::PaperSize::Legal,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    Human,
    Json,
    #[value(alias("yml"))]
    Yaml,
    #[value(alias("cook"))]
    Cooklang,
    #[value(alias("md"))]
    Markdown,
    #[value(alias("tex"))]
    Latex,
    #[value(alias("typ"))]
    Typst,
    #[value(alias("jsonld"))]
    Schema,
}

pub fn run(ctx: &Context, args: ReadArgs) -> Result<()> {
    // `name:factor` is this CLI's argument spelling, so it is unpicked here
    // rather than in core, which takes the factor as its own field.
    let (source, scale) = match args.input.recipe {
        Some(query) => match split_recipe_name_and_scaling_factor(query.as_str()) {
            Some((name, factor)) => (
                cookcli_core::RecipeSource::Path(Utf8PathBuf::from(name)),
                factor,
            ),
            None => (cookcli_core::RecipeSource::Path(query), args.input.scale),
        },
        None => {
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .context("Failed to read stdin")?;
            (
                cookcli_core::RecipeSource::Content {
                    text: buf,
                    name: "stdin".to_string(),
                },
                args.input.scale,
            )
        }
    };

    let outcome = cookcli_core::recipe::read(
        // `cook recipe` reads neither aisle nor pantry, so it asks for no
        // configuration rather than making `Context` go looking for some.
        &cookcli_core::Context::new(ctx.base_path().to_path_buf()),
        cookcli_core::recipe::ReadRequest { source, scale },
    )
    .map_err(crate::util::cli_error)?;

    let recipe = outcome.value.recipe;
    let title = outcome.value.title;

    // Attribute each warning to the recipe it came from, as the shared parsing
    // helper used to. Core keeps diagnostics structured; naming them is the
    // CLI's job. `Diagnostic::location` also carries the file, which commands
    // reading many recipes at once may prefer.
    for diagnostic in &outcome.diagnostics {
        tracing::warn!("Recipe '{}': {}", title, diagnostic.message);
    }

    let format = args.format.unwrap_or_else(|| match &args.output {
        Some(p) => match p.extension() {
            Some("json") => OutputFormat::Json,
            Some("cook") => OutputFormat::Cooklang,
            Some("md") => OutputFormat::Markdown,
            Some("yaml") => OutputFormat::Yaml,
            Some("yml") => OutputFormat::Yaml,
            Some("tex") => OutputFormat::Latex,
            Some("latex") => OutputFormat::Latex,
            Some("typ") => OutputFormat::Typst,
            Some("jsonld") => OutputFormat::Schema,
            _ => OutputFormat::Human,
        },
        None => OutputFormat::Human,
    });

    if !matches!(format, OutputFormat::Latex | OutputFormat::Typst) {
        if args.paper_size.is_some() {
            eprintln!("warning: --paper-size has no effect with the selected output format");
        }
        if args.margin.is_some() {
            eprintln!("warning: --margin has no effect with the selected output format");
        }
    }

    let paper_size: format::PaperSize = args.paper_size.unwrap_or(PaperSizeArg::A4).into();
    let margin = args.margin.unwrap_or(2.5);
    // `--lang` first, then the locale environment, then en-US.
    let labels = labels(&args.lang.clone().unwrap_or_else(system_language));

    write_to_output(args.output.as_deref(), |mut writer| {
        match format {
            // `Style::Ansi` keeps the terminal colours the CLI has always
            // printed; `write_to_output` strips them again for file output.
            OutputFormat::Human => format::human::print_human_with_labels(
                &recipe,
                &title,
                scale,
                PARSER.converter(),
                Style::Ansi,
                &labels,
                &mut writer,
            )?,
            OutputFormat::Json => {
                if args.pretty {
                    serde_json::to_writer_pretty(writer, &recipe)?;
                } else {
                    serde_json::to_writer(writer, &recipe)?;
                }
            }
            OutputFormat::Cooklang => format::cooklang::print_cooklang(&recipe, writer)?,
            OutputFormat::Yaml => serde_yaml::to_writer(writer, &recipe)?,
            OutputFormat::Markdown => format::markdown::print_md_with_labels(
                &recipe,
                &title,
                scale,
                PARSER.converter(),
                &labels,
                writer,
            )?,
            OutputFormat::Latex => format::latex::print_latex_with_labels(
                &recipe,
                &title,
                scale,
                PARSER.converter(),
                writer,
                paper_size,
                margin,
                &labels,
            )?,
            OutputFormat::Typst => format::typst::print_typst_with_labels(
                &recipe,
                &title,
                scale,
                PARSER.converter(),
                writer,
                paper_size,
                margin,
                &labels,
            )?,
            OutputFormat::Schema => format::schema::print_schema(
                &recipe,
                &title,
                scale,
                PARSER.converter(),
                writer,
                args.pretty,
            )?,
        }

        Ok(())
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::labels;
    use crate::util::format::Labels;
    use crate::web::language::{EN_US, SUPPORTED_LANGUAGES};

    /// English output is what it was before the labels were translatable:
    /// the en-US messages spell exactly the formatters' own defaults.
    #[test]
    fn english_labels_are_the_formatters_defaults() {
        assert_eq!(labels(&EN_US), Labels::default());
    }

    /// A translation that drops `{ $number }` would print the same heading
    /// for every unnamed section.
    #[test]
    fn every_section_label_keeps_its_number() {
        for lang in SUPPORTED_LANGUAGES {
            let section = labels(lang).section;
            assert!(section.contains("%n"), "{lang}: {section:?}");
        }
    }
}
