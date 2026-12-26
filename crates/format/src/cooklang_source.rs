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

//! Format a recipe as cooklang
//!
//! Named `cooklang_source` rather than `cooklang`: at this crate's root that
//! name belongs to the re-exported `cooklang` parser crate, and the two cannot
//! share a scope. `cookcli-core` aliases it back to `format::cooklang`.

use std::{fmt::Write, io};

use cooklang::{
    metadata::Metadata,
    model::{Item, Section, Step},
    parser::Modifiers,
    quantity::{Number, Quantity, Value},
    Recipe,
};
use regex::Regex;

/// Write `recipe` back out as Cooklang source.
///
/// Metadata is emitted as YAML front-matter; steps are re-wrapped to the
/// terminal width without breaking a component across lines.
///
/// Errors before writing anything when a quantity cannot be expressed in the
/// grammar: a negative or non-finite number — a recipe can only hold one by
/// being scaled by a negative or degenerate factor — would parse back as
/// text, silently unscaling the recipe (#722). Fractions and ranges are core
/// syntax and round-trip fine, so they pass as long as their value is finite
/// and non-negative.
pub fn print_cooklang(recipe: &Recipe, mut writer: impl io::Write) -> io::Result<()> {
    let w = &mut writer;

    fn writable(number: &cooklang::quantity::Number) -> bool {
        let value = number.value();
        // `Number`'s Display rounds with `(n * 1000.0).round() / 1000.0`,
        // which overflows to `inf` above ~1.8e305 — a finite value that
        // still writes a non-numeric quantity.
        value.is_finite() && value >= 0.0 && (value * 1000.0).is_finite()
    }

    for q in recipe
        .ingredients
        .iter()
        .flat_map(|i| &i.quantity)
        .chain(recipe.cookware.iter().flat_map(|c| &c.quantity))
        .chain(recipe.timers.iter().flat_map(|t| &t.quantity))
    {
        let writable = match q.value() {
            cooklang::Value::Number(n) => writable(n),
            cooklang::Value::Range { start, end } => writable(start) && writable(end),
            cooklang::Value::Text(_) => true,
        };
        if !writable {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "cannot write a quantity of {q} as cooklang: \
                     it would read back as text, not a scalable amount"
                ),
            ));
        }
    }

    metadata(w, &recipe.metadata)?;
    writeln!(w)?;
    sections(w, recipe)?;

    Ok(())
}

fn metadata(w: &mut impl io::Write, metadata: &Metadata) -> io::Result<()> {
    // TODO if the recipe has been scaled and multiple servings are defined
    // it can lead to the recipe not parsing.
    if metadata.map.is_empty() {
        return Ok(());
    }

    let map = metadata.map.clone();

    const FRONTMATTER_FENCE: &str = "---";
    writeln!(w, "{FRONTMATTER_FENCE}")?;
    serde_yaml::to_writer(&mut *w, &map)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    writeln!(w, "{FRONTMATTER_FENCE}\n")?;
    Ok(())
}

fn sections(w: &mut impl io::Write, recipe: &Recipe) -> io::Result<()> {
    for (index, section) in recipe.sections.iter().enumerate() {
        w_section(w, section, recipe, index)?;
    }
    Ok(())
}

fn w_section(
    w: &mut impl io::Write,
    section: &Section,
    recipe: &Recipe,
    index: usize,
) -> io::Result<()> {
    if let Some(name) = &section.name {
        writeln!(w, "== {name} ==")?;
    } else if index > 0 {
        writeln!(w, "====")?;
    }
    for content in &section.content {
        match content {
            cooklang::Content::Step(step) => w_step(w, step, recipe)?,
            cooklang::Content::Text(text) => w_text_block(w, text)?,
        }
        writeln!(w)?;
    }
    Ok(())
}

fn w_step(w: &mut impl io::Write, step: &Step, recipe: &Recipe) -> io::Result<()> {
    let mut step_str = String::new();
    for item in &step.items {
        match item {
            Item::Text { value } => step_str.push_str(value),
            &Item::Ingredient { index } => {
                let igr = &recipe.ingredients[index];

                let name = if let Some(reference) = &igr.reference {
                    // `path` already carries the leading `.` — a reference's
                    // components always begin with one, because `@./sauce{}`
                    // parses as components `["."]`. Prepending another `./`
                    // here, as this used to, made the formatter emit
                    // `@././sub/sauce{}`; that reparses as components
                    // `[".", ".", "sub"]`, so the next pass prepended one more
                    // and the prefix grew without bound on every rewrite.
                    reference.path(crate::REFERENCE_SEPARATOR)
                } else {
                    igr.name.clone()
                };

                ComponentFormatter {
                    kind: ComponentKind::Ingredient,
                    modifiers: igr.modifiers(),
                    name: Some(&name),
                    alias: igr.alias.as_deref(),
                    quantity: igr.quantity.as_ref(),
                    note: igr.note.as_deref(),
                }
                .format(&mut step_str)
            }
            &Item::Cookware { index } => {
                let cw = &recipe.cookware[index];
                ComponentFormatter {
                    kind: ComponentKind::Cookware,
                    modifiers: cw.modifiers(),
                    name: Some(&cw.name),
                    alias: cw.alias.as_deref(),
                    quantity: cw.quantity.as_ref(),
                    note: cw.note.as_deref(),
                }
                .format(&mut step_str)
            }
            &Item::Timer { index } => {
                let t = &recipe.timers[index];
                ComponentFormatter {
                    kind: ComponentKind::Timer,
                    modifiers: Modifiers::empty(),
                    name: t.name.as_deref(),
                    alias: None,
                    quantity: t.quantity.as_ref(),
                    note: None,
                }
                .format(&mut step_str)
            }
            &Item::InlineQuantity { index } => {
                let q = &recipe.inline_quantities[index];
                write!(&mut step_str, "{}", q.value()).expect("writing to a String is infallible");
                if let Some(u) = q.unit() {
                    step_str.push_str(u);
                }
            }
        }
    }
    let width = textwrap::termwidth().min(80);
    let options = textwrap::Options::new(width)
        .word_separator(textwrap::WordSeparator::Custom(component_word_separator))
        // The default HyphenSplitter breaks "extra-virgin" at the dash —
        // inside a component name that corrupts the recipe on reparse
        // (`@extra-\nvirgin olive oil` reads back as a different
        // ingredient), and plain text like "well-known" gets a space it
        // never had.
        .word_splitter(textwrap::WordSplitter::NoHyphenation)
        // And a word wider than the wrap must not be cut mid-word either:
        // a long component name split at an arbitrary character reads back
        // as two.
        .break_words(false);
    let lines = textwrap::wrap(step_str.trim(), options);
    for line in lines {
        writeln!(w, "{line}")?;
    }
    Ok(())
}

fn w_text_block(w: &mut impl io::Write, text: &str) -> io::Result<()> {
    let width = textwrap::termwidth().min(80);
    let indent = "> ";
    let options = textwrap::Options::new(width)
        .initial_indent(indent)
        .subsequent_indent(indent)
        .word_separator(textwrap::WordSeparator::AsciiSpace)
        .word_splitter(textwrap::WordSplitter::NoHyphenation)
        .break_words(false);
    let lines = textwrap::wrap(text.trim(), options);
    for line in lines {
        writeln!(w, "{line}")?;
    }
    Ok(())
}

// This prevents spliting a multi word component in two lines, because that's
// invalid.
fn component_word_separator<'a>(
    line: &'a str,
) -> Box<dyn Iterator<Item = textwrap::core::Word<'a>> + 'a> {
    use textwrap::core::Word;

    let re = {
        static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        // The note is part of the component: a break between `}` and `(`
        // would write the note on its own line, where it reparses as
        // ordinary step text. The quantity is the first `{...}`, not one in
        // the note, and a `\)` does not end the note.
        RE.get_or_init(|| {
            regex::Regex::new(r"[@#~][^@#~{]*\{[^\}]*\}(\((\\.|[^)\\])*\))?").unwrap()
        })
    };

    let mut words = vec![];
    let mut last_added = 0;
    // AsciiSpace, not the Unicode line-break rules: `/`, em and en dashes
    // and the rest are not safe to break at — `foo/bar` or `stir—gently`
    // broken apart reparse as two words where the source had one.
    let default_separator = textwrap::WordSeparator::AsciiSpace;

    for component in re.find_iter(line) {
        if last_added < component.start() {
            words.extend(default_separator.find_words(&line[last_added..component.start()]));
        }

        // Take the whitespace that follows the component along with it.
        //
        // A `textwrap::Word` carries the whitespace that *trails* it, and that
        // trailing whitespace is what gets dropped when the line breaks there.
        // Emitting the component on its own left it with none, so the space
        // after it fell to the following word instead — as an empty word whose
        // whitespace is that space — and when the break landed at exactly that
        // point the space moved to the start of the wrapped line. Reparsed, a
        // leading space is ordinary step text, so the next format pass added
        // another, and another: the formatter was not idempotent, and
        // rewriting a collection through it corrupted every step that happened
        // to wrap just after a component
        // (<https://github.com/cooklang/cookcli/issues/414>).
        //
        // `Word::from` splits trailing whitespace off into the `whitespace`
        // field for us, so extending the slice is the whole fix.
        let trailing = line[component.end()..]
            .find(|c: char| !c.is_whitespace())
            .map_or(line.len(), |offset| component.end() + offset);
        words.push(Word::from(&line[component.start()..trailing]));
        last_added = trailing;
    }
    if last_added < line.len() {
        words.extend(default_separator.find_words(&line[last_added..]));
    }
    Box::new(words.into_iter())
}

struct ComponentFormatter<'a> {
    kind: ComponentKind,
    modifiers: Modifiers,
    name: Option<&'a str>,
    alias: Option<&'a str>,
    quantity: Option<&'a Quantity>,
    note: Option<&'a str>,
}

enum ComponentKind {
    Ingredient,
    Cookware,
    Timer,
}

/// Write a quantity value exactly as source.
///
/// `Value`'s own `Display` rounds every number to 3 decimal places — the
/// right summary for a person, wrong for a file that will be read back:
/// `0.0005%g` of saffron came out as `0.001`. Numbers keep enough of
/// their value to reparse to it; ranges keep their display form.
fn write_value(w: &mut String, value: &Value) {
    match value {
        Value::Number(n) => write_number(w, *n),
        Value::Range { start, end } => {
            write_number(w, *start);
            w.push('-');
            write_number(w, *end);
        }
        Value::Text(t) => w.push_str(t),
    }
}

fn write_number(w: &mut String, n: Number) {
    match n {
        Number::Regular(v) => w.push_str(&shortest(v)),
        // A fraction whose `err` is zero displays exactly (`1/2`,
        // `2 1/2`). One carrying an error — a lossy conversion can attach
        // it — would lose the error to `Display`, so write its full value
        // instead.
        n @ Number::Fraction { err, .. } => {
            if err == 0.0 {
                write!(w, "{n}").unwrap()
            } else {
                w.push_str(&shortest(n.value()))
            }
        }
    }
}

/// `v` written the shortest way that reparses to it — `f64`'s `Display` —
/// except when that carries float noise from scaling: `0.1` scaled by 3
/// prints `0.30000000000000004`, `1/3` scaled by 2 `0.6666666666666666`.
/// Ten decimals with the zeros trimmed snaps those back to `0.3` and
/// `0.6666666667` while `0.0005` and `1e-7` still print exactly. Anything
/// it would collapse to `0` — a real value below ~1e-10 — keeps the long
/// form. And `-0` writes as `0`: it means the same amount, and `-0` would
/// reparse as text.
fn shortest(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    let exact = v.to_string();
    let rounded = format!("{v:.10}");
    let rounded = rounded.trim_end_matches('0').trim_end_matches('.');
    if !matches!(rounded, "0" | "-0") && rounded.len() < exact.len() {
        rounded.to_string()
    } else {
        exact
    }
}

/// Write a note so that it reads back as the same note.
///
/// The parser has already taken the backslashes off. A bare `)` would end the
/// note early, and `--` and `[-` would start a comment.
fn write_note(w: &mut String, note: &str) {
    let mut previous = None;
    for c in note.chars() {
        let starts_comment = c == '-' && matches!(previous, Some('-' | '['));
        if starts_comment || matches!(c, '\\' | ')') {
            w.push('\\');
        }
        w.push(c);
        previous = Some(c);
    }
}

impl ComponentFormatter<'_> {
    fn format(self, w: &mut String) {
        w.push(match self.kind {
            ComponentKind::Ingredient => '@',
            ComponentKind::Cookware => '#',
            ComponentKind::Timer => '~',
        });
        for m in self.modifiers {
            w.push(match m {
                Modifiers::RECIPE => '@',
                Modifiers::HIDDEN => '-',
                Modifiers::OPT => '?',
                Modifiers::REF => '&',
                Modifiers::NEW => '+',
                _ => panic!("Unknown modifier: {m:?}"),
            });
        }
        let mut multi_word = false;
        if let Some(name) = self.name {
            if name.chars().any(|c| !c.is_alphanumeric()) {
                multi_word = true;
            }
            w.push_str(name);
            if let Some(alias) = self.alias {
                multi_word = true;
                w.push('|');
                w.push_str(alias);
            }
        }
        if let Some(q) = self.quantity {
            w.push('{');
            // The `=` scaling lock has to be re-emitted or the quantity
            // silently becomes scalable on reparse (`@egg{=2}` read back as
            // `@egg{2}` scales ×10 to 20 eggs). Only an ingredient with a
            // non-text value may carry it: on cookware, timers or text the
            // parser warns the lock has no effect.
            if matches!(self.kind, ComponentKind::Ingredient)
                && !q.scalable()
                && !q.value().is_text()
            {
                w.push('=');
            }
            match q.value() {
                // `-0.0` passes the non-negative check but spells as `-0`,
                // which reparses as text — write it as `0` (#722).
                cooklang::Value::Number(n) if n.value() == 0.0 => w.push('0'),
                value => write_value(w, value),
            }
            if let Some(unit) = q.unit() {
                write!(w, "%{unit}").unwrap();
            }
            w.push('}');
        } else if multi_word || self.note.is_some_and(|note| note.contains('{')) {
            // Without its own `{}` the name would run on to a `{` in the
            // note: `#pan(holds {2} l)` is a `pan(holds`.
            w.push_str("{}");
        }
        if let Some(note) = self.note {
            w.push('(');
            write_note(w, note);
            w.push(')');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `super::*` already brings `std::fmt::Write` into scope for `write!`.
    use crate::test_support::parse_recipe;

    /// Exercises the things this formatter can get wrong: multi-word names
    /// (which need `{}` to stay one component), a note, an aliased name, an
    /// ingredient with no quantity, cookware with and without an amount,
    /// named and unnamed timers, several steps, a text block, and both an
    /// unnamed and a named section.
    ///
    /// The long step is deliberate: it must wrap, and it places a multi-word
    /// component near the wrap point, which is exactly what
    /// [`component_word_separator`] exists to protect. Splitting
    /// `@caster sugar{2%tbsp}` across two lines produces text that no longer
    /// parses as one ingredient.
    const FIXTURE: &str = "\
---
title: Round Trip
servings: 4
---

Mix @plain flour{200%g} with @whole milk{250%ml} in a #large mixing bowl{} \
and beat until the batter is completely smooth, then fold in @caster \
sugar{2%tbsp} and a pinch of @fine sea salt{}.

Simmer ~gently{10%minutes} in a #pan{2}, then rest ~{5%minutes}.

> Rest the dough somewhere warm, covered.

== Finishing ==

Dust with @icing sugar{1%tbsp}(sifted) using a #fine sieve.
";

    /// A structural summary of everything this formatter has to preserve.
    /// Comparing summaries rather than `Recipe` values keeps the failure
    /// message readable and ignores spans, which legitimately move.
    fn shape(recipe: &Recipe) -> String {
        let mut s = String::new();
        for i in &recipe.ingredients {
            writeln!(
                s,
                "ingredient name={:?} alias={:?} qty={:?} note={:?} modifiers={:?}",
                i.name,
                i.alias,
                i.quantity.as_ref().map(ToString::to_string),
                i.note,
                i.modifiers()
            )
            .unwrap();
        }
        for c in &recipe.cookware {
            writeln!(
                s,
                "cookware name={:?} qty={:?} note={:?}",
                c.name,
                c.quantity.as_ref().map(ToString::to_string),
                c.note
            )
            .unwrap();
        }
        for t in &recipe.timers {
            writeln!(
                s,
                "timer name={:?} qty={:?}",
                t.name,
                t.quantity.as_ref().map(ToString::to_string)
            )
            .unwrap();
        }
        for section in &recipe.sections {
            writeln!(s, "section name={:?}", section.name).unwrap();
            for content in &section.content {
                match content {
                    cooklang::Content::Step(step) => writeln!(
                        s,
                        "  step {} text={:?}",
                        step.number,
                        step_text(recipe, step)
                    )
                    .unwrap(),
                    cooklang::Content::Text(t) => writeln!(s, "  text {:?}", t.trim()).unwrap(),
                }
            }
        }
        s
    }

    /// The step as a reader sees it, with components replaced by their names.
    /// Whitespace is collapsed because the formatter re-wraps steps, so line
    /// breaks legitimately land in different places.
    fn step_text(recipe: &Recipe, step: &Step) -> String {
        let mut s = String::new();
        for item in &step.items {
            match item {
                Item::Text { value } => s.push_str(value),
                &Item::Ingredient { index } => {
                    s.push_str(recipe.ingredients[index].display_name().as_ref())
                }
                &Item::Cookware { index } => s.push_str(&recipe.cookware[index].name),
                &Item::Timer { index } => {
                    let t = &recipe.timers[index];
                    if let Some(name) = &t.name {
                        s.push_str(name);
                    }
                    if let Some(q) = &t.quantity {
                        write!(s, "{q}").unwrap();
                    }
                }
                &Item::InlineQuantity { index } => {
                    write!(s, "{}", recipe.inline_quantities[index]).unwrap()
                }
            }
        }
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn format_to_string(recipe: &Recipe) -> String {
        let mut buf = Vec::new();
        print_cooklang(recipe, &mut buf).expect("formats");
        String::from_utf8(buf).expect("utf-8")
    }

    /// A negative scale leaves a negative quantity in the recipe, and
    /// cooklang has no spelling for one: `{-400%g}` reparses as *text*, so
    /// the amount silently stops scaling and aggregating. The same holds for
    /// `inf`/`NaN` from a degenerate factor. Writing the recipe would
    /// corrupt it, so the format refuses instead (#722). The values are
    /// planted by hand: the CLI also refuses a negative scale up front, but
    /// the format crate must not depend on that to stay safe.
    #[test]
    fn an_unwritable_quantity_is_refused_not_written_as_text() {
        // `1e308` is finite but `Number`'s Display rounds it through
        // `n * 1000.0`, which overflows — it would spell `inf`.
        for value in [-400.0, f64::INFINITY, f64::NAN, 1e308] {
            let mut recipe = parse_recipe("Mix @flour{400%g}.\n", "r", 1.0)
                .expect("parses")
                .value;
            recipe.ingredients[0].quantity = Some(Quantity::new(
                cooklang::Value::Number(value.into()),
                Some("g".to_string()),
            ));

            let mut out = Vec::new();
            let error = print_cooklang(&recipe, &mut out).expect_err("must refuse");
            assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{value}");
            assert!(out.is_empty(), "{value}: nothing may be written first");
        }
    }

    /// Fractions are core quantity grammar — `1/2` and `1 1/2` reparse under
    /// `Extensions::empty()` — so they must keep formatting, including in
    /// timers and cookware and behind a scaling lock (#722, #737).
    #[test]
    fn fraction_quantities_still_format() {
        let text = "Mix @flour{1/2%cup} in a #pan{1/2}, rest ~{1/2%hour}, \
                    knead @dough{=1 1/2%ball}.\n";
        let recipe = parse_recipe(text, "r", 1.0).expect("parses").value;

        let mut out = Vec::new();
        print_cooklang(&recipe, &mut out).expect("fractions are writable");
        let printed = String::from_utf8(out).expect("utf-8");
        assert!(printed.contains("1/2"), "{printed}");

        // Everything written must read back as a quantity, not text.
        let reparsed = parse_recipe(&printed, "r", 1.0).expect("reparses").value;
        for quantity in reparsed
            .ingredients
            .iter()
            .flat_map(|i| &i.quantity)
            .chain(reparsed.cookware.iter().flat_map(|c| &c.quantity))
            .chain(reparsed.timers.iter().flat_map(|t| &t.quantity))
        {
            assert!(!quantity.value().is_text(), "{printed}");
        }
    }

    /// `-0.0` is `>= 0.0`, so the check passes it — but `-0` reparses as
    /// text. It must be written as `0` (#722).
    #[test]
    fn negative_zero_is_written_as_zero() {
        let mut recipe = parse_recipe("Mix @flour{1%g}.\n", "r", 1.0)
            .expect("parses")
            .value;
        recipe.ingredients[0].quantity = Some(Quantity::new(
            cooklang::Value::Number(cooklang::quantity::Number::Regular(-0.0)),
            Some("g".to_string()),
        ));

        let mut out = Vec::new();
        print_cooklang(&recipe, &mut out).expect("writable");
        let printed = String::from_utf8(out).expect("utf-8");
        // `Quantity::new` is non-scalable, so the value carries the `=` lock;
        // what matters is `0` in it, not `-0`.
        assert!(printed.contains("{=0%g}"), "{printed}");

        let reparsed = parse_recipe(&printed, "r", 1.0).expect("reparses").value;
        assert!(!reparsed.ingredients[0]
            .quantity
            .as_ref()
            .unwrap()
            .value()
            .is_text());
    }

    /// The formatter's whole contract: what it writes must parse back into
    /// the same recipe. This catches escaping, `{}` placement and wrapping
    /// regressions in one assertion.
    #[test]
    fn output_reparses_into_an_equivalent_recipe() {
        let original = parse_recipe(FIXTURE, "round trip", 1.0).expect("fixture parses");
        assert!(
            original.diagnostics.is_empty(),
            "fixture should parse cleanly: {:?}",
            original.diagnostics
        );

        let rendered = format_to_string(&original.value);
        let reparsed = parse_recipe(&rendered, "round trip", 1.0)
            .unwrap_or_else(|e| panic!("formatter emitted unparseable cooklang:\n{rendered}\n{e}"));
        assert!(
            reparsed.diagnostics.is_empty(),
            "reparse warned: {:?}\n--- rendered ---\n{rendered}",
            reparsed.diagnostics
        );

        assert_eq!(
            shape(&original.value),
            shape(&reparsed.value),
            "round trip changed the recipe\n--- rendered ---\n{rendered}"
        );
    }

    /// Formatting is idempotent, so that rewriting a stored `.cook` file does
    /// not churn it.
    ///
    /// It was not: a step whose wrap fell just after a component came out with
    /// a leading space, that space reparsed as ordinary step text, and the next
    /// pass added another — one space after pass 1, two after pass 2, three
    /// after pass 3, without bound. Any workflow that rewrites recipes through
    /// the formatter — normalising a collection, an editor's "format document",
    /// a pre-commit hook — degraded the source a little more on each run
    /// (<https://github.com/cooklang/cookcli/issues/414>).
    ///
    /// `FIXTURE`'s long step is built to reach this: it wraps, and it puts a
    /// multi-word component near the wrap point.
    #[test]
    fn formatting_is_idempotent() {
        let once = format_to_string(&parse_recipe(FIXTURE, "r", 1.0).unwrap().value);
        let twice = format_to_string(&parse_recipe(&once, "r", 1.0).unwrap().value);
        assert_eq!(once, twice, "second format pass differed");
    }

    /// The defect this guards grew by one space per pass, so two passes is the
    /// smallest case that shows it and proves nothing about the fourth. Run it
    /// out far enough that an accumulating change cannot hide.
    #[test]
    fn formatting_is_stable_over_many_passes() {
        let first = format_to_string(&parse_recipe(FIXTURE, "r", 1.0).unwrap().value);
        let mut current = first.clone();
        for pass in 2..=6 {
            current = format_to_string(&parse_recipe(&current, "r", 1.0).unwrap().value);
            assert_eq!(first, current, "pass {pass} differed from the first");
        }
    }

    /// The specific shape that broke: a step that wraps immediately after a
    /// component must not start the next line with a space.
    #[test]
    fn a_wrap_just_after_a_component_leaves_no_leading_space() {
        let rendered = format_to_string(&parse_recipe(FIXTURE, "r", 1.0).unwrap().value);
        assert!(
            rendered.lines().count() > 1,
            "fixture must wrap for this to mean anything: {rendered}"
        );
        for line in rendered.lines() {
            assert!(
                !line.starts_with(' '),
                "step lines must not be indented: {line:?}\n--- rendered ---\n{rendered}"
            );
        }
    }

    /// Cookware takes a note just like an ingredient does. It was dropped, so
    /// `#pan{}(cast iron)` came back as a plain `#pan`.
    #[test]
    fn a_cookware_note_is_kept() {
        let source = "Heat a #pan{}(cast iron), then line #baking trays{2}(rimmed) with paper.\n";
        let original = parse_recipe(source, "r", 1.0).unwrap().value;
        assert_eq!(original.cookware[0].note.as_deref(), Some("cast iron"));

        let rendered = format_to_string(&original);
        assert!(rendered.contains("#pan(cast iron)"), "got: {rendered}");
        assert!(
            rendered.contains("#baking trays{2}(rimmed)"),
            "got: {rendered}"
        );

        let reparsed = parse_recipe(&rendered, "r", 1.0).unwrap().value;
        assert_eq!(shape(&original), shape(&reparsed), "got: {rendered}");
    }

    /// Some characters need care for a note to read back whole: an escaped `)`
    /// has to be escaped again, or the rest of the note lands in the step. The
    /// notes are swept across the wrap column, because a line must not break
    /// after a `\)` or a `}` inside the note either.
    #[test]
    fn a_note_keeps_its_special_characters() {
        for note in [
            r"24 cm (9 in\) wide",
            r"24 cm (9 in\), oven-safe",
            r"holds {2} l",
            r"the {3}-piece set",
            r"lid \-- if any",
            r"steel [\- or iron",
            r"a \\ b",
        ] {
            for pad in 0..40 {
                let source = format!(
                    "{}Heat a #pan{{}}({note}) and add @sea salt{{1%tsp}}({note}) to it.\n",
                    "x ".repeat(pad)
                );
                let original = parse_recipe(&source, "r", 1.0).unwrap().value;
                let rendered = format_to_string(&original);
                let reparsed = parse_recipe(&rendered, "r", 1.0).unwrap().value;
                assert_eq!(shape(&original), shape(&reparsed), "got: {rendered}");
            }
        }
    }

    /// The `=` lock marks a quantity that must not scale. Dropping it made
    /// the reparse scalable, so `@egg{=2}` at ×10 became 20 eggs
    /// (<https://github.com/cooklang/cookcli/issues/702>).
    #[test]
    fn a_locked_quantity_keeps_its_lock() {
        let source = "Add @egg{=2} and @milk{100%ml}.\n";
        let rendered = format_to_string(&parse_recipe(source, "r", 1.0).unwrap().value);
        assert!(rendered.contains("@egg{=2}"), "got: {rendered}");

        let reparsed = parse_recipe(&rendered, "r", 1.0).unwrap().value;
        assert!(
            !reparsed.ingredients[0]
                .quantity
                .as_ref()
                .unwrap()
                .scalable(),
            "the lock was lost on reparse: {rendered}"
        );
    }

    /// Scaling first does not drop the lock either: `@egg{=2}` at ×10 is
    /// still `=2`, while an unlocked quantity has already grown.
    #[test]
    fn a_locked_quantity_survives_scaling() {
        let source = "Add @egg{=2} and @milk{100%ml}.\n";
        let scaled = parse_recipe(source, "r", 10.0).unwrap().value;
        let rendered = format_to_string(&scaled);
        assert!(rendered.contains("@egg{=2}"), "got: {rendered}");
        assert!(rendered.contains("@milk{1000%ml}"), "got: {rendered}");
    }

    /// Quantities are written for reparse, not display: rounding to 3
    /// decimal places silently doubled a 0.0005g saffron measure
    /// (<https://github.com/cooklang/cookcli/issues/701>).
    #[test]
    fn quantities_keep_their_full_precision() {
        let source =
            "Add @saffron{0.0005%g} and @water{12.3456%ml} with #spray bottle{0.0000001%l}.\n";
        let rendered = format_to_string(&parse_recipe(source, "r", 1.0).unwrap().value);
        assert!(rendered.contains("@saffron{0.0005%g}"), "got: {rendered}");
        assert!(rendered.contains("@water{12.3456%ml}"), "got: {rendered}");
        assert!(
            rendered.contains("#spray bottle{0.0000001%l}"),
            "got: {rendered}"
        );
        // And the rendered text reparses to the same quantities.
        let reparsed = parse_recipe(&rendered, "r", 1.0).unwrap().value;
        let original = parse_recipe(source, "r", 1.0).unwrap().value;
        let value = |recipe: &cooklang::Recipe, name: &str| {
            recipe
                .ingredients
                .iter()
                .find(|i| i.name == name)
                .and_then(|i| i.quantity.as_ref())
                .map(|q| q.value().clone())
        };
        for name in ["saffron", "water"] {
            assert_eq!(value(&reparsed, name), value(&original, name), "{name}");
        }
    }

    /// Precision does not mean printing float noise: `0.1` scaled by 3 is
    /// `0.30000000000000004` and `1/3` scaled by 2 `0.6666666666666666`,
    /// and writing either verbatim is lossless but unreadable (#701).
    #[test]
    fn scaled_quantities_do_not_print_float_noise() {
        let rendered =
            format_to_string(&parse_recipe("Add @salt{0.1%g}.\n", "r", 3.0).unwrap().value);
        assert!(rendered.contains("@salt{0.3%g}"), "got: {rendered}");

        let rendered = format_to_string(
            &parse_recipe("Add @water{1/3%cup}.\n", "r", 2.0)
                .unwrap()
                .value,
        );
        assert!(
            rendered.contains("@water{0.6666666667%cup}"),
            "got: {rendered}"
        );
    }

    /// A fraction whose `err` is zero displays exactly; one carrying an
    /// error would lose it to `Display`, so its full value is written
    /// instead.
    #[test]
    fn a_fractions_error_is_written_into_its_value() {
        let mut s = String::new();
        write_number(
            &mut s,
            Number::Fraction {
                whole: 0,
                num: 1,
                den: 3,
                err: 0.001,
            },
        );
        let written: f64 = s.parse().expect("writes a readable number");
        assert!(
            (written - (1.0 / 3.0 + 0.001)).abs() < 1e-10,
            "the error must reach the output: {s}"
        );

        let mut s = String::new();
        write_number(
            &mut s,
            Number::Fraction {
                whole: 2,
                num: 1,
                den: 2,
                err: 0.0,
            },
        );
        assert_eq!(s, "2 1/2", "an exact fraction keeps its display form");
    }

    /// Hyphenated component names must reach the next line whole: the
    /// default word splitter breaks "extra-virgin" at the dash, and the
    /// reparse then sees a different ingredient
    /// (<https://github.com/cooklang/cookcli/issues/700>).
    #[test]
    fn a_hyphenated_name_survives_wrapping() {
        let source = "Mix @all-purpose flour{1%cup} with @super-fine caster \
                      sugar{2%tbsp} and @extra-virgin olive oil{1%tbsp} in a bowl.\n";
        let recipe = parse_recipe(source, "r", 1.0).unwrap().value;
        let rendered = format_to_string(&recipe);

        let reparsed = parse_recipe(&rendered, "r", 1.0)
            .unwrap_or_else(|e| panic!("reparse failed:\n{rendered}\n{e}"))
            .value;
        let names: Vec<String> = reparsed
            .ingredients
            .iter()
            .map(|i| i.name.to_string())
            .collect();
        assert!(
            names.contains(&"extra-virgin olive oil".to_string()),
            "the hyphenated name changed\nnames: {names:?}\n--- rendered ---\n{rendered}"
        );
    }

    /// Unicode line-breaking also allows breaks after `/`, em dash and en
    /// dash — all of which split a word the source wrote as one (#700). The
    /// token has to reach the wrap column for a splitter to matter, so each
    /// one is swept across the whole line.
    #[test]
    fn wrapping_only_breaks_at_spaces() {
        // No spaces in a token — a space break is a legitimate wrap.
        for token in ["stir—gently", "foo/bar", "1–2", "well-known"] {
            for pad in 0..80 {
                let source = format!(
                    "{}{token} then keep going on and on and on for a while longer.\n",
                    "x ".repeat(pad)
                );
                let rendered = format_to_string(&parse_recipe(&source, "r", 1.0).unwrap().value);
                assert!(
                    rendered.lines().any(|line| line.contains(token)),
                    "{token} at column {} split\n--- rendered ---\n{rendered}",
                    pad * 2
                );
            }
        }
    }

    /// A note is part of its component: broken off at `}(`, it lands on
    /// its own line and reparses as ordinary step text (#700). The break has
    /// to land between `}` and `(` to detach it, so the component is swept
    /// across the wrap column.
    #[test]
    fn a_note_stays_attached_to_its_component() {
        for pad in 0..80 {
            let source = format!(
                "{}@salt{{a big pinch}}(or two or more if you like) then stir well.\n",
                "x ".repeat(pad)
            );
            let rendered = format_to_string(&parse_recipe(&source, "r", 1.0).unwrap().value);
            assert!(
                rendered
                    .lines()
                    .any(|line| line.contains("@salt{a big pinch}(or two or more if you like)")),
                "pad {pad}: the note detached\n--- rendered ---\n{rendered}"
            );
            let reparsed = parse_recipe(&rendered, "r", 1.0)
                .unwrap_or_else(|e| panic!("pad {pad}: reparse failed:\n{rendered}\n{e}"))
                .value;
            assert_eq!(
                reparsed.ingredients[0].note.as_deref(),
                Some("or two or more if you like"),
                "pad {pad}: the note must still be the ingredient's note"
            );
        }
    }

    /// `break_words` would cut a word wider than the wrap at an arbitrary
    /// character — a long component name would reparse as two (#700). The
    /// word has to be wider than the wrap for `break_words` to run at all,
    /// and the check is on the rendered line: splitting `@name` and `{}`
    /// apart reparses to the same name either way, so it only shows if the
    /// whole component is required on one line.
    #[test]
    fn a_word_wider_than_the_wrap_is_not_split() {
        let name =
            "averyverylongingredientnamethatneverendsandkeepsongoingforaverylongreasonindeed";
        assert!(name.len() > 78, "must not fit under the 80-column wrap");
        let source = format!("Add @{name}{{2%kg}} to the bowl and mix it in thoroughly.\n");
        let rendered = format_to_string(&parse_recipe(&source, "r", 1.0).unwrap().value);
        assert!(
            rendered
                .lines()
                .any(|line| line.contains(&format!("@{name}{{2%kg}}"))),
            "the component was split\n--- rendered ---\n{rendered}"
        );
        let reparsed = parse_recipe(&rendered, "r", 1.0)
            .unwrap_or_else(|e| panic!("reparse failed:\n{rendered}\n{e}"))
            .value;
        assert_eq!(reparsed.ingredients[0].name, name, "{rendered}");

        // A plain-text word with no break opportunities at all exercises
        // `break_words` itself: it must overflow, not split mid-word.
        let word = "x".repeat(100);
        let source = format!("Stir in the {word} until smooth.\n");
        let rendered = format_to_string(&parse_recipe(&source, "r", 1.0).unwrap().value);
        assert!(
            rendered.lines().any(|line| line.contains(&word)),
            "the word was cut\n--- rendered ---\n{rendered}"
        );
    }

    /// A `>` text block takes the same options: it wraps only at spaces,
    /// keeps every line quoted, and reparses to the same text (#700). The
    /// risky token is swept across the wrap column.
    #[test]
    fn a_text_block_wraps_intact() {
        for pad in 0..40 {
            let source = format!(
                "> {}covered—draft-free if your kitchen runs cold for the best possible rise.\n\n\
                 Mix @flour{{2%cups}}.\n",
                "x ".repeat(pad)
            );
            let rendered = format_to_string(&parse_recipe(&source, "r", 1.0).unwrap().value);
            let note_lines: Vec<&str> = rendered
                .lines()
                .skip_while(|l| l.is_empty())
                .take_while(|l| l.starts_with('>'))
                .collect();
            assert!(
                note_lines.iter().all(|l| l.starts_with("> ")),
                "pad {pad}: every wrapped line keeps the quote: {note_lines:?}"
            );
            assert!(
                rendered.contains("covered—draft-free"),
                "pad {pad}: the em dash must not split: {rendered}"
            );
        }
    }

    /// A recipe reference is re-emitted with `/` between its components on
    /// every platform.
    ///
    /// This writer produces Cooklang *source*, so the separator is syntax, not
    /// presentation: joining with `std::path::MAIN_SEPARATOR` wrote
    /// `@.\sub\sauce{}` on Windows, which does not parse back as the same
    /// reference (<https://github.com/cooklang/cookcli/issues/442>). The
    /// assertion holds trivially on Unix, where the platform separator was
    /// already `/`; it is the Windows leg of the CI matrix that it guards.
    #[test]
    fn a_reference_is_written_with_forward_slashes() {
        let source = "Make @./sub/sauce{200%ml} and stir.\n";
        let recipe = parse_recipe(source, "r", 1.0)
            .expect("fixture parses")
            .value;
        let rendered = format_to_string(&recipe);

        assert!(
            rendered.contains("@./sub/sauce{"),
            "expected a forward-slash reference, got: {rendered}"
        );
        assert!(
            !rendered.contains('\\'),
            "a reference path must never carry a backslash: {rendered}"
        );

        // And it still means the same thing when read back.
        let reparsed = parse_recipe(&rendered, "r", 1.0).expect("re-parses").value;
        let reference = reparsed.ingredients[0]
            .reference
            .as_ref()
            .expect("still a recipe reference");
        assert_eq!(reference.path(crate::REFERENCE_SEPARATOR), "./sub/sauce");
    }

    /// A reference survives repeated rewrites unchanged.
    ///
    /// It did not: a reference's components already begin with `.`, and the
    /// writer prepended a second `./` on top, so each pass added one more —
    /// `@./sub/sauce{}`, `@././sub/sauce{}`, `@./././sub/sauce{}`. Every pass
    /// still resolved to the same file, so nothing failed; the source just got
    /// steadily uglier each time a collection was reformatted.
    ///
    /// Unlike [`formatting_is_idempotent`], which covers the wrapping defect,
    /// this holds for every pass and is not ignored.
    #[test]
    fn a_reference_does_not_accumulate_a_prefix_across_passes() {
        let mut source = "Make @./sub/sauce{200%ml} and stir.\n".to_string();
        for pass in 1..=4 {
            let recipe = parse_recipe(&source, "r", 1.0).expect("parses").value;
            let rendered = format_to_string(&recipe);
            assert!(
                rendered.contains("@./sub/sauce{"),
                "pass {pass} changed the reference: {rendered}"
            );
            source = rendered;
        }
    }

    /// Metadata survives as YAML front-matter, not as the deprecated `>>`
    /// syntax that would warn on reparse.
    #[test]
    fn metadata_round_trips_as_front_matter() {
        let rendered = format_to_string(&parse_recipe(FIXTURE, "r", 1.0).unwrap().value);
        assert!(
            rendered.starts_with("---\n"),
            "expected YAML front-matter, got: {rendered}"
        );
        assert!(!rendered.contains(">> "), "must not emit `>>` metadata");

        let reparsed = parse_recipe(&rendered, "r", 1.0).unwrap().value;
        assert_eq!(
            reparsed.metadata.get("title").and_then(|v| v.as_str()),
            Some("Round Trip")
        );
        assert_eq!(
            reparsed.metadata.get("servings").and_then(|v| v.as_u64()),
            Some(4)
        );
    }

    /// A recipe with no metadata must not emit an empty front-matter block,
    /// which would reparse as a stray text step.
    #[test]
    fn a_recipe_without_metadata_emits_no_front_matter() {
        let rendered =
            format_to_string(&parse_recipe("Boil @water{1%l}.\n", "r", 1.0).unwrap().value);
        assert!(
            !rendered.contains("---"),
            "expected no front-matter fence: {rendered:?}"
        );
        assert_eq!(rendered.trim(), "Boil @water{1%l}.");
    }
}
