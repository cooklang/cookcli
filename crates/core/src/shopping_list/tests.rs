use super::*;
use crate::{ConfigSource, DiagnosticKind, Severity, UnscalableCause};
use camino::Utf8Path;

const AISLE: &str = "\
[produce]
tomatoes
lettuce

[dairy]
milk
";

fn dir_with(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::TempDir::new().unwrap();
    for (name, text) in files {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dir
}

fn base(dir: &tempfile::TempDir) -> Utf8PathBuf {
    Utf8PathBuf::from_path_buf(dir.path().to_path_buf()).unwrap()
}

/// A context that reads nothing ambient: `Context::new` leaves both
/// configurations unset, so these tests cannot pick up the developer's
/// `~/.config/cook/aisle.conf`.
fn ctx(dir: &tempfile::TempDir) -> Context {
    Context::new(base(dir))
}

/// A path-backed recipe at its authored scale — the form the CLI builds.
fn at_path(name: &str) -> ScaledRecipe {
    ScaledRecipe::new(RecipeSource::Path(name.into()))
}

fn request(names: &[&str]) -> GenerateRequest {
    GenerateRequest {
        recipes: names.iter().map(|n| at_path(n)).collect(),
        ignore_references: false,
        extra_items: Vec::new(),
        include_optional: false,
    }
}

/// The rendered quantities of one ingredient, or `None` if it is not listed.
fn quantities(list: &AggregatedList, name: &str) -> Option<Vec<String>> {
    list.items
        .iter()
        .find(|i| i.name == name)
        .map(|i| i.quantities.clone())
}

// ---------------------------------------------------------------------------
// Aggregation
// ---------------------------------------------------------------------------

/// The core of the command: the same ingredient named by two recipes becomes
/// one line with the amounts added together.
#[test]
fn duplicate_ingredients_are_merged_into_one_item() {
    let dir = dir_with(&[
        ("a.cook", "Add @tomatoes{3} and @salt{1%tsp}.\n"),
        ("b.cook", "Add @tomatoes{2} and @salt{2%tsp}.\n"),
    ]);

    let list = generate(&ctx(&dir), request(&["a.cook", "b.cook"]))
        .expect("generates")
        .value;

    assert_eq!(
        list.items.len(),
        2,
        "two ingredients across two recipes, merged: {:?}",
        list.items
    );
    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["5".to_string()]));
    // Merging adds the values and keeps the unit; unlike scaling, it does not
    // re-fit `3 tsp` up to `1 tbsp`.
    assert_eq!(quantities(&list, "salt"), Some(vec!["3 tsp".to_string()]));
}

/// Quantities that add up are summed into one; quantities that do not are kept
/// side by side rather than silently added, ordered by unit name.
///
/// `cooklang`'s unit database is off, so quantities keep the unit they were
/// authored in and only *identical* units add up: `ml` and `l` now stay apart
/// just as `g` and `cup` always did.
#[test]
fn same_unit_quantities_combine_and_others_stay_separate() {
    let dir = dir_with(&[
        ("a.cook", "Pour @milk{500%ml} and @flour{200%g}.\n"),
        ("b.cook", "Pour @milk{250%ml} and @flour{1%cup}.\n"),
    ]);

    let list = generate(&ctx(&dir), request(&["a.cook", "b.cook"]))
        .expect("generates")
        .value;

    assert_eq!(quantities(&list, "milk"), Some(vec!["750 ml".to_string()]));
    // Two entries rather than one, because grams and cups do not convert, in
    // unit-name order — not the order the recipes were written in, which the
    // grouping has already lost. See `format::quantity::ordered_components`.
    assert_eq!(
        quantities(&list, "flour"),
        Some(vec!["1 cup".to_string(), "200 g".to_string()])
    );
}

/// The same ingredient measured two ways renders in one fixed order, whichever
/// recipe is read first.
///
/// Without this, the order comes out of a `HashMap` and changes from run to
/// run. Asserting the exact string rather than "one of two orders" is the
/// point: a single run of a weaker assertion passes by luck.
#[test]
fn inconvertible_quantities_render_in_the_same_order_either_way_round() {
    let cup_first = dir_with(&[
        ("a.cook", "Mix @flour{1%cup}.\n"),
        ("b.cook", "Mix @flour{100%g}.\n"),
    ]);
    let gram_first = dir_with(&[
        ("a.cook", "Mix @flour{100%g}.\n"),
        ("b.cook", "Mix @flour{1%cup}.\n"),
    ]);

    for dir in [&cup_first, &gram_first] {
        let list = generate(&ctx(dir), request(&["a.cook", "b.cook"]))
            .expect("generates")
            .value;
        assert_eq!(
            quantities(&list, "flour"),
            Some(vec!["1 cup".to_string(), "100 g".to_string()])
        );
    }
}

#[test]
fn the_request_scale_is_applied_per_recipe() {
    let dir = dir_with(&[
        ("a.cook", "Add @tomatoes{3}.\n"),
        ("b.cook", "Add @tomatoes{2}.\n"),
    ]);

    let list = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![
                ScaledRecipe::scaled(RecipeSource::Path("a.cook".into()), 2.0),
                ScaledRecipe::scaled(RecipeSource::Path("b.cook".into()), 10.0),
            ],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("generates")
    .value;

    // 3 * 2 + 2 * 10, not (3 + 2) * anything.
    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["26".to_string()]));
}

// ---------------------------------------------------------------------------
// Aisle configuration
// ---------------------------------------------------------------------------

/// Categories follow the configuration's order, not the alphabet, and
/// ingredients it does not mention fall into a trailing `other`.
#[test]
fn ingredients_are_categorised_by_the_aisle_configuration() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{3}, @milk{1%l} and @sand{1%kg}.\n")]);
    let ctx = ctx(&dir).with_aisle(ConfigSource::Inline(AISLE.to_string()));

    let list = generate(&ctx, request(&["a.cook"]))
        .expect("generates")
        .value;

    let names: Vec<&str> = list.categories.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["produce", "dairy", "other"]);
    assert_eq!(list.categories[0].items[0].name, "tomatoes");
    assert_eq!(list.categories[2].items[0].name, "sand");
}

/// Names that differ only by case are one ingredient: their amounts merge
/// under the first spelling seen, in both the flat and categorised views.
/// Upstream's categoriser used to keep only the last variant.
/// <https://github.com/cooklang/cookcli/issues/694>
#[test]
fn ingredients_differing_only_by_case_are_merged() {
    let dir = dir_with(&[("a.cook", "Add @sugar{1%cup} and @Sugar{2%cup}.\n")]);

    let list = generate(&ctx(&dir), request(&["a.cook"]))
        .expect("generates")
        .value;

    assert_eq!(quantities(&list, "sugar"), Some(vec!["3 cup".to_string()]));
    assert_eq!(quantities(&list, "Sugar"), None);

    let names: Vec<&str> = list.items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, vec!["sugar"]);
}

/// The pantry matches case-insensitively, so two variants would each be
/// charged the same stock: `sugar 100 g` + `Sugar 200 g` with `100 g` in the
/// pantry used to show 100 g left to buy instead of 200 g (#694).
#[test]
fn merged_case_variants_subtract_the_pantry_once() {
    let dir = dir_with(&[("a.cook", "Add @sugar{100%g} and @Sugar{200%g}.\n")]);
    let ctx = ctx(&dir).with_pantry(ConfigSource::Inline(
        "[cupboard]\nsugar = \"100%g\"\n".to_string(),
    ));

    let list = generate(&ctx, request(&["a.cook"]))
        .expect("generates")
        .value;

    assert_eq!(quantities(&list, "sugar"), Some(vec!["200 g".to_string()]));
}

/// Without an aisle configuration everything lands in `other`, and the caller
/// is told why rather than being left to wonder.
#[test]
fn a_missing_aisle_configuration_warns_and_leaves_everything_uncategorised() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{3}.\n")]);

    let outcome = generate(&ctx(&dir), request(&["a.cook"])).expect("generates");

    let names: Vec<&str> = outcome
        .value
        .categories
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, vec!["other"]);

    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|d| d.message.contains("no aisle configuration"))
        .unwrap_or_else(|| panic!("expected a warning, got {:?}", outcome.diagnostics));
    assert_eq!(diagnostic.severity, Severity::Warning);
    assert!(
        diagnostic.hints.iter().any(|h| h.contains("cooklang.org")),
        "the warning should say where the format is documented: {diagnostic:?}"
    );
}

/// Aisle synonyms are folded onto the configuration's first spelling, so two
/// recipes naming the same thing differently still merge.
#[test]
fn aisle_synonyms_fold_onto_one_name() {
    let dir = dir_with(&[
        ("a.cook", "Add @olive oil{2%tbsp}.\n"),
        ("b.cook", "Add @olive_oil{1%tbsp}.\n"),
    ]);
    let ctx = ctx(&dir).with_aisle(ConfigSource::Inline(
        "[condiments]\nolive oil | olive_oil\n".to_string(),
    ));

    let list = generate(&ctx, request(&["a.cook", "b.cook"]))
        .expect("generates")
        .value;

    assert_eq!(list.items.len(), 1, "{:?}", list.items);
    assert_eq!(list.items[0].name, "olive oil");
    assert_eq!(list.items[0].quantities, vec!["3 tbsp".to_string()]);
}

/// Records today's silent fallback, which
/// <https://github.com/cooklang/cookcli/issues/416> changes later: an
/// unparseable aisle file is a warning, not a failure.
#[test]
fn a_malformed_aisle_configuration_warns_and_falls_back() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{3}.\n")]);
    let path = base(&dir).join("aisle.conf");
    std::fs::write(&path, "this is not [ a valid ((( aisle config\n===\n%%%\n").unwrap();
    let ctx = ctx(&dir).with_aisle(ConfigSource::Path(path.clone()));

    let outcome = generate(&ctx, request(&["a.cook"])).expect("must not fail");

    assert_eq!(
        outcome
            .value
            .categories
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        vec!["other"]
    );
    let diagnostic = outcome
        .diagnostics
        .first()
        .unwrap_or_else(|| panic!("expected a warning about the aisle file"));
    assert_eq!(diagnostic.severity, Severity::Warning);
    assert!(
        diagnostic.message.contains("aisle configuration"),
        "{diagnostic:?}"
    );
    assert_eq!(
        diagnostic.location.as_ref().and_then(|l| l.file.as_deref()),
        Some(path.as_path()),
        "a configuration warning must name the file it came from"
    );
}

#[test]
fn an_unreadable_aisle_file_is_an_io_error_naming_it() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{3}.\n")]);
    let missing = Utf8PathBuf::from("/nonexistent/aisle.conf");
    let ctx = ctx(&dir).with_aisle(ConfigSource::Path(missing.clone()));

    match generate(&ctx, request(&["a.cook"])) {
        Err(CoreError::Io { path, .. }) => assert_eq!(path, missing),
        other => panic!("expected CoreError::Io, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Pantry
// ---------------------------------------------------------------------------

/// What the pantry already holds is taken off the list, and an ingredient it
/// fully covers disappears.
#[test]
fn pantry_quantities_are_subtracted() {
    let dir = dir_with(&[(
        "a.cook",
        "Add @tomatoes{5}, @salt{1%tsp} and @rice{300%g}.\n",
    )]);
    let ctx = ctx(&dir).with_pantry(ConfigSource::Inline(
        "[cupboard]\ntomatoes = \"2\"\nsalt = \"2%tsp\"\n".to_string(),
    ));

    let list = generate(&ctx, request(&["a.cook"]))
        .expect("generates")
        .value;

    assert_eq!(
        quantities(&list, "tomatoes"),
        Some(vec!["3".to_string()]),
        "a partially stocked ingredient is reduced"
    );
    assert_eq!(
        quantities(&list, "salt"),
        None,
        "a fully stocked ingredient drops off the list entirely"
    );
    assert_eq!(
        quantities(&list, "rice"),
        Some(vec!["300 g".to_string()]),
        "an ingredient the pantry does not mention is untouched"
    );
}

/// The pantry is only consulted when one is configured — this is how
/// `--ignore-pantry` works.
#[test]
fn no_pantry_source_means_nothing_is_subtracted() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{5}.\n")]);

    let list = generate(&ctx(&dir), request(&["a.cook"]))
        .expect("generates")
        .value;
    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["5".to_string()]));
}

#[test]
fn an_unreadable_pantry_file_is_an_io_error_naming_it() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{3}.\n")]);
    let missing = Utf8PathBuf::from("/nonexistent/pantry.conf");
    let ctx = ctx(&dir).with_pantry(ConfigSource::Path(missing.clone()));

    match generate(&ctx, request(&["a.cook"])) {
        Err(CoreError::Io { path, .. }) => assert_eq!(path, missing),
        other => panic!("expected CoreError::Io, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Recipe references
// ---------------------------------------------------------------------------

fn referencing_fixture() -> tempfile::TempDir {
    dir_with(&[
        (
            "sauce.cook",
            "Simmer @tomatoes{4} with @garlic{3%cloves}.\n",
        ),
        (
            "main.cook",
            "Prepare @./sauce{}.\nServe with @rice{300%g}.\n",
        ),
    ])
}

#[test]
fn references_are_expanded_into_their_ingredients() {
    let dir = referencing_fixture();

    let list = generate(&ctx(&dir), request(&["main.cook"]))
        .expect("generates")
        .value;

    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["4".to_string()]));
    assert_eq!(
        quantities(&list, "garlic"),
        Some(vec!["3 cloves".to_string()])
    );
    assert_eq!(quantities(&list, "rice"), Some(vec!["300 g".to_string()]));
    assert_eq!(
        quantities(&list, "sauce"),
        None,
        "an expanded reference must not also appear as an item"
    );
}

/// `./` means the recipe directory, whatever depth the recipe writing it sits
/// at. The shipped seed depends on this: `Breakfast/Mexican Style Burrito.cook`
/// writes `@./Shared/Red Beans` and means the one at the root.
#[test]
fn a_reference_that_does_not_step_up_is_read_from_the_recipe_directory() {
    let dir = dir_with(&[
        (
            "Breakfast/Burrito.cook",
            "Fill with @./Shared/Beans{}.
",
        ),
        (
            "Shared/Beans.cook",
            "Soak @beans{200%g}.
",
        ),
    ]);

    let outcome = generate(&ctx(&dir), request(&["Breakfast/Burrito.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "beans"),
        Some(vec!["200 g".to_string()]),
        "{:?}",
        outcome.value.items
    );
}

/// A `..` steps up from the directory of the recipe writing it, so a reference
/// that lands back inside the recipe directory is followed like any other.
///
/// It was not: every reference was resolved from the recipe directory itself,
/// so `../Shared/Vinaigrette` was looked for *beside* that directory — outside
/// the collection, where on Windows a `\\host\share` spelling of it would have
/// handed the host the user's NTLM hash to go and look.
#[test]
fn a_reference_that_steps_up_is_resolved_from_the_recipe_writing_it() {
    let dir = dir_with(&[
        (
            "Salads/Caprese.cook",
            "Dress with @../Shared/Vinaigrette{}.
",
        ),
        (
            "Shared/Vinaigrette.cook",
            "Whisk @oil{3%tbsp}.
",
        ),
    ]);

    let outcome = generate(&ctx(&dir), request(&["Salads/Caprese.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "oil"),
        Some(vec!["3 tbsp".to_string()]),
        "{:?}",
        outcome.value.items
    );
}

/// A reference that climbs past the recipe directory names nothing in the
/// collection. It is skipped with a warning rather than followed, and the rest
/// of the recipe still makes a list — the same shape as a reference that
/// points at a file which is not there.
#[test]
fn a_reference_climbing_out_of_the_recipe_directory_is_skipped_and_reported() {
    let dir = dir_with(&[(
        "menu.cook",
        "Serve @../Secret{} with @rice{100%g}.
",
    )]);
    // The file it would reach, one level up from the recipe directory.
    std::fs::write(
        dir.path().parent().unwrap().join("Secret.cook"),
        "Add @leaked-marker{1}.
",
    )
    .ok();

    let outcome = generate(&ctx(&dir), request(&["menu.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "leaked-marker"),
        None,
        "a reference outside the recipe directory must not be followed: {:?}",
        outcome.value.items
    );
    assert_eq!(
        quantities(&outcome.value, "rice"),
        Some(vec!["100 g".to_string()]),
        "the rest of the recipe still makes a list: {:?}",
        outcome.value.items
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| { d.severity == Severity::Warning && d.message.contains("points outside") }),
        "the skip must be reported: {:?}",
        outcome.diagnostics
    );
}

/// `included_references` names the references of one recipe, and is matched
/// against them resolved rather than as spelled. A caller that stored the
/// resolved path of a `../` reference still selects it — which is what the
/// web UI stores now — and one that stored the authored spelling, with or
/// without the `./`, goes on selecting it too.
#[test]
fn included_references_are_matched_resolved_however_they_were_spelled() {
    let files = &[
        (
            "Salads/Caprese.cook",
            "Dress with @../Shared/Vinaigrette{} and @./Shared/Pesto{}.
",
        ),
        (
            "Shared/Vinaigrette.cook",
            "Whisk @oil{3%tbsp}.
",
        ),
        (
            "Shared/Pesto.cook",
            "Blend @basil{50%g}.
",
        ),
    ];

    for spelling in ["Shared/Vinaigrette", "../Shared/Vinaigrette"] {
        let dir = dir_with(files);
        let mut list = ShoppingIngredients::default();
        extract_ingredients(
            &ctx(&dir),
            &at_path("Salads/Caprese.cook"),
            &ExtractOptions {
                ignore_references: false,
                included_references: Some(&[spelling.to_string()]),
                include_optional: false,
                confined: false,
                within: None,
                reads: None,
            },
            &mut list,
        )
        .unwrap_or_else(|e| panic!("{spelling}: {e}"));

        let names: Vec<&String> = list.required.iter().map(|(name, _)| name).collect();
        assert!(
            names.iter().any(|n| n.as_str() == "oil"),
            "{spelling} must select the reference it names: {names:?}"
        );
        assert!(
            !names.iter().any(|n| n.as_str() == "basil"),
            "{spelling} must not select the one it does not: {names:?}"
        );
    }
}

/// Expansion follows a chain of references all the way down. It used to stop
/// three files in — the named recipe, what it references, and what *those*
/// reference — and anything deeper fell off the list with no warning and a
/// clean exit (<https://github.com/cooklang/cookcli/issues/509>).
///
/// `paprika`, four files down, is the one that was missing.
#[test]
fn references_are_expanded_however_deep_the_chain_runs() {
    let dir = dir_with(&[
        ("a.cook", "Make @./b{} and add @salt{1%tsp}.\n"),
        ("b.cook", "Make @./c{} and add @pepper{1%tsp}.\n"),
        ("c.cook", "Make @./d{} and add @cumin{1%tsp}.\n"),
        ("d.cook", "Add @paprika{1%tsp}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["a.cook"])).expect("generates");

    for name in ["salt", "pepper", "cumin", "paprika"] {
        assert_eq!(
            quantities(&outcome.value, name),
            Some(vec!["1 tsp".to_string()]),
            "{name} is declared once somewhere down the chain: {:?}",
            outcome.value.items
        );
    }
}

/// The scale asked for on the command line reaches the bottom of the chain,
/// not just the first recipe under it. A reference carrying no quantity of its
/// own is "some of this recipe", so doubling the menu doubles it too.
#[test]
fn the_request_scale_reaches_every_recipe_down_the_chain() {
    let dir = dir_with(&[
        ("menu.cook", "Serve @./dinner{}.\n"),
        ("dinner.cook", "Prepare @./sauce{} with @rice{100%g}.\n"),
        ("sauce.cook", "Simmer @tomatoes{4}.\n"),
    ]);

    let list = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![ScaledRecipe::scaled(
                RecipeSource::Path("menu.cook".into()),
                2.0,
            )],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "rice"), Some(vec!["200 g".to_string()]));
    assert_eq!(
        quantities(&list, "tomatoes"),
        Some(vec!["8".to_string()]),
        "the recipe two levels down is scaled like the one above it"
    );
}

/// A reference that names a target does not take the caller's factor — but the
/// factor it *reaches* carries on down to what it references in turn.
#[test]
fn a_scaled_reference_passes_the_factor_it_reached_further_down() {
    let dir = dir_with(&[
        ("main.cook", "Prepare @./dinner{6%servings}.\n"),
        (
            "dinner.cook",
            "---\nservings: 2\n---\n\nPrepare @./sauce{} with @rice{100%g}.\n",
        ),
        ("sauce.cook", "Simmer @tomatoes{4}.\n"),
    ]);

    let list = generate(&ctx(&dir), request(&["main.cook"]))
        .expect("generates")
        .value;

    // 6 servings of a recipe that makes 2 is three times as much of everything.
    assert_eq!(quantities(&list, "rice"), Some(vec!["300 g".to_string()]));
    assert_eq!(
        quantities(&list, "tomatoes"),
        Some(vec!["12".to_string()]),
        "the sauce the dinner calls for is needed three times over too"
    );
}

/// The other half of `target_factor`: a target measured against the recipe's
/// `yield` rather than its servings, which is its own arithmetic.
#[test]
fn a_yield_target_passes_the_factor_it_reached_further_down() {
    let dir = dir_with(&[
        ("main.cook", "Prepare @./sauce{500%g}.\n"),
        (
            "sauce.cook",
            "---\nyield: 1000%g\n---\n\nSimmer @tomatoes{4} with @./stock{}.\n",
        ),
        ("stock.cook", "Simmer @bones{200%g}.\n"),
    ]);

    let list = generate(&ctx(&dir), request(&["main.cook"]))
        .expect("generates")
        .value;

    // Half of what the sauce yields is half of everything it asks for.
    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["2".to_string()]));
    assert_eq!(
        quantities(&list, "bones"),
        Some(vec!["100 g".to_string()]),
        "the stock the sauce calls for is halved too"
    );
}

/// `cooklang`'s `scale_to_yield` compares the yield's unit to the target's as
/// plain strings — the converter it is handed only refits quantities once the
/// factor is known, and never reconciles `kg` with `g`. So a target in another
/// unit is refused rather than converted, and the reference is listed as
/// written.
///
/// Pinned because `target_factor` compares the two the same way, and a
/// `cooklang` that started converting would make it quietly answer `None` — and
/// a `None` is a factor of 1 for everything below the reference. This test
/// fails first if that ever changes.
#[test]
fn a_yield_target_in_another_unit_is_listed_as_written() {
    let dir = dir_with(&[
        ("main.cook", "Prepare @./sauce{500%g}.\n"),
        (
            "sauce.cook",
            "---\nyield: 1%kg\n---\n\nSimmer @tomatoes{4}.\n",
        ),
    ]);

    let outcome = generate(&ctx(&dir), request(&["main.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "sauce"),
        Some(vec!["500 g".to_string()])
    );
    assert_eq!(quantities(&outcome.value, "tomatoes"), None);
    let warning = unexpanded_warning(&outcome.diagnostics);
    assert!(
        warning.message.contains("its yield is in kg"),
        "{warning:?}"
    );
    assert_eq!(
        warning.kind,
        Some(DiagnosticKind::UnscalableReference {
            reference: "sauce".to_string(),
            amount: "500 g".to_string(),
            cause: UnscalableCause::YieldInOtherUnit {
                unit: "kg".to_string()
            },
        })
    );
}

/// A servings target is scaled as asked, not rounded to whole servings the way
/// `cooklang`'s `scale_to_target` would (#680, cooklang-rs#133), and the factor
/// passed down is the same one. On whole targets that would hold whatever
/// either did, so this asks for 6.4 servings: the sauce below the reference
/// comes out at 3.2 times its amounts.
#[test]
fn a_fractional_servings_target_scales_exactly_all_the_way_down() {
    let dir = dir_with(&[
        ("main.cook", "Prepare @./dinner{6.4%servings}.\n"),
        (
            "dinner.cook",
            "---\nservings: 2\n---\n\nPrepare @./sauce{} with @rice{100%g}.\n",
        ),
        ("sauce.cook", "Simmer @tomatoes{4}.\n"),
    ]);

    let list = generate(&ctx(&dir), request(&["main.cook"]))
        .expect("generates")
        .value;

    // 6.4 servings is 3.2 times what the dinner makes.
    assert_eq!(quantities(&list, "rice"), Some(vec!["320 g".to_string()]));
    assert_eq!(
        quantities(&list, "tomatoes"),
        Some(vec!["12.8".to_string()]),
        "the factor passed down is the one applied"
    );
}

/// The case in #680: a menu planning 2.5 servings of a recipe for one.
#[test]
fn half_servings_in_a_menu_are_not_rounded_up() {
    let dir = dir_with(&[
        (
            "week.menu",
            "== Monday ==\n\nDinner: \\\n- @./stew{2.5%servings}\n",
        ),
        (
            "stew.cook",
            "---\nservings: 1\n---\n\nSimmer @beans{100%g}.\n",
        ),
    ]);

    let list = generate(&ctx(&dir), request(&["week.menu"]))
        .expect("generates")
        .value;

    assert_eq!(quantities(&list, "beans"), Some(vec!["250 g".to_string()]));
}

/// The third case where `target_factor` declines: a recipe whose servings are
/// not a whole number. `cooklang` exposes servings as a `u32`, so `1.5` reaches
/// `as_number()` as `None` exactly as a missing value would.
///
/// Worth its own test rather than folding into the one below, because the
/// recipe *has* servings metadata here — the question is whether `cooklang`
/// refuses a base it cannot represent as firmly as it refuses one that is not
/// there. If it ever started coping, the sauce under this reference would be
/// counted at a factor of one without a word said.
#[test]
fn a_servings_target_against_a_fractional_base_is_listed_as_written() {
    let dir = dir_with(&[
        ("main.cook", "Prepare @./dinner{6%servings}.\n"),
        (
            "dinner.cook",
            "---\nservings: 1.5\n---\n\nPrepare @./sauce{} with @rice{100%g}.\n",
        ),
        ("sauce.cook", "Simmer @tomatoes{4}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["main.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "dinner"),
        Some(vec!["6 servings".to_string()])
    );
    assert_eq!(quantities(&outcome.value, "rice"), None);
    assert_eq!(
        quantities(&outcome.value, "tomatoes"),
        None,
        "nothing below the reference is expanded, at a factor of one or any other"
    );
    let warning = unexpanded_warning(&outcome.diagnostics);
    assert!(
        warning.message.contains("whole number of servings"),
        "{warning:?}"
    );
    assert!(
        matches!(
            &warning.kind,
            Some(DiagnosticKind::UnscalableReference {
                cause: UnscalableCause::NoServings,
                ..
            })
        ),
        "{warning:?}"
    );
}

/// The other way `target_factor` can decline to answer: a servings target
/// against a recipe that declares no servings. `an_unscalable_reference_is_listed_as_written`
/// pins the yield half of this; this is the servings half.
///
/// The reference carries a sub-recipe below it deliberately. If `cooklang`
/// ever stopped refusing this, expansion would carry on with the
/// `unwrap_or(1.0)` fallback and the stock would be counted at the sauce's
/// authored amounts whatever was asked for — silently. Stopping at the
/// reference is what keeps that fallback unreachable, so that is what is
/// pinned.
#[test]
fn a_servings_target_on_a_recipe_without_servings_is_listed_as_written() {
    let dir = dir_with(&[
        // No `servings` metadata, so scaling to a servings target cannot work.
        ("sauce.cook", "Simmer @tomatoes{4} with @./stock{}.\n"),
        ("stock.cook", "Simmer @bones{200%g}.\n"),
        ("main.cook", "Prepare @./sauce{6%servings}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["main.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "sauce"),
        Some(vec!["6 servings".to_string()])
    );
    assert_eq!(quantities(&outcome.value, "tomatoes"), None);
    assert_eq!(quantities(&outcome.value, "bones"), None);
    unexpanded_warning(&outcome.diagnostics);
}

/// `servings: 0` is a whole number of servings, so `scale_to_target` does
/// not refuse it — it divides by zero, scales by infinity and answers `Ok`.
/// The reference is refused before that, as unscalable (#699).
#[test]
fn a_zero_servings_recipe_is_unscalable_not_scaled_by_infinity() {
    let dir = dir_with(&[
        (
            "sauce.cook",
            "---\nservings: 0\n---\n\nSimmer @tomatoes{4}.\n",
        ),
        ("main.cook", "Prepare @./sauce{6%servings}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["main.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "sauce"),
        Some(vec!["6 servings".to_string()])
    );
    assert_eq!(
        quantities(&outcome.value, "tomatoes"),
        None,
        "the recipe below the reference is not expanded, least of all by inf"
    );
    let warning = unexpanded_warning(&outcome.diagnostics);
    assert!(
        warning.message.contains("nothing to scale from"),
        "{warning:?}"
    );
    assert!(
        matches!(
            &warning.kind,
            Some(DiagnosticKind::UnscalableReference {
                cause: UnscalableCause::NonPositiveBase { declared },
                ..
            }) if declared == "servings: 0"
        ),
        "{warning:?}"
    );
}

/// The yield half of [`a_zero_servings_recipe_is_unscalable_not_scaled_by_infinity`]:
/// `yield: 0%g` divides by zero the same way.
#[test]
fn a_zero_yield_recipe_is_unscalable_not_scaled_by_infinity() {
    let dir = dir_with(&[
        (
            "sauce.cook",
            "---\nyield: 0%g\n---\n\nSimmer @tomatoes{4}.\n",
        ),
        ("main.cook", "Prepare @./sauce{500%g}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["main.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "sauce"),
        Some(vec!["500 g".to_string()])
    );
    assert_eq!(quantities(&outcome.value, "tomatoes"), None);
    let warning = unexpanded_warning(&outcome.diagnostics);
    assert!(
        warning.message.contains("nothing to scale from"),
        "{warning:?}"
    );
    assert!(
        matches!(
            &warning.kind,
            Some(DiagnosticKind::UnscalableReference {
                cause: UnscalableCause::NonPositiveBase { declared },
                ..
            }) if declared == "yield: 0%g"
        ),
        "{warning:?}"
    );
}

/// `nan` and `inf` are not numbers a yield can mean, but Rust's float parse
/// accepts them, so `yield: nan%g` passed the positive check and listed
/// `tomatoes NaN` — or `0`, dividing by `inf` — without a warning.
#[test]
fn a_non_finite_yield_is_unscalable_too() {
    for declared in ["nan", "inf"] {
        let dir = dir_with(&[
            (
                "sauce.cook",
                &format!("---\nyield: {declared}%g\n---\n\nSimmer @tomatoes{{4}}.\n"),
            ),
            ("main.cook", "Prepare @./sauce{500%g}.\n"),
        ]);

        let outcome = generate(&ctx(&dir), request(&["main.cook"])).expect("generates");

        assert_eq!(quantities(&outcome.value, "tomatoes"), None, "{declared}");
        let warning = unexpanded_warning(&outcome.diagnostics);
        assert!(
            matches!(
                &warning.kind,
                Some(DiagnosticKind::UnscalableReference {
                    cause: UnscalableCause::NonPositiveBase { declared: d },
                    ..
                }) if d == &format!("yield: {declared}%g")
            ),
            "{declared}: {warning:?}"
        );
    }
}

/// A negative base flips the sign too: `yield: -500%g` asked for `500%g`
/// divided to `-4` and listed `tomatoes -4` without a warning before
/// (#699). It is refused the same way.
#[test]
fn a_negative_yield_recipe_is_unscalable_not_sign_flipped() {
    let dir = dir_with(&[
        (
            "sauce.cook",
            "---\nyield: -500%g\n---\n\nSimmer @tomatoes{4}.\n",
        ),
        ("main.cook", "Prepare @./sauce{500%g}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["main.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "sauce"),
        Some(vec!["500 g".to_string()])
    );
    assert_eq!(quantities(&outcome.value, "tomatoes"), None);
    let warning = unexpanded_warning(&outcome.diagnostics);
    assert!(
        warning.message.contains("yield: -500%g"),
        "the warning names the declared base: {warning:?}"
    );
    assert!(
        warning.message.contains("nothing to scale from"),
        "{warning:?}"
    );
}

/// The recursion is bounded by the ancestor chain, not by a depth limit, so a
/// cycle that only closes further down is still caught — and still counted
/// once rather than looping.
#[test]
fn a_cycle_that_closes_three_recipes_down_is_still_refused() {
    let dir = dir_with(&[
        ("a.cook", "Make @./b{} and add @salt{1%tsp}.\n"),
        ("b.cook", "Make @./c{} and add @pepper{1%tsp}.\n"),
        ("c.cook", "Make @./a{} and add @cumin{1%tsp}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["a.cook"])).expect("a cycle must not fail");

    for name in ["salt", "pepper", "cumin"] {
        assert_eq!(
            quantities(&outcome.value, name),
            Some(vec!["1 tsp".to_string()]),
            "{name} is declared once: {:?}",
            outcome.value.items
        );
    }
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| d.message.contains("circular")),
        "expected a cycle warning: {:?}",
        outcome.diagnostics
    );
}

/// Records today's surprising behaviour: suppressing expansion does not drop
/// the reference, it leaves it on the list as a quantity-less item.
#[test]
fn ignore_references_leaves_the_reference_as_a_bare_item() {
    let dir = referencing_fixture();

    let list = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![at_path("main.cook")],
            ignore_references: true,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("generates")
    .value;

    assert_eq!(
        quantities(&list, "sauce"),
        Some(Vec::new()),
        "the reference stays, with no quantity: {:?}",
        list.items
    );
    assert_eq!(
        quantities(&list, "tomatoes"),
        None,
        "the referenced recipe's ingredients must not be expanded"
    );
    assert_eq!(quantities(&list, "rice"), Some(vec!["300 g".to_string()]));
}

/// A quantity on the reference scales the referenced recipe to that target
/// rather than multiplying the referring recipe's own factor into it.
#[test]
fn a_quantity_on_a_reference_scales_the_referenced_recipe_to_it() {
    let dir = dir_with(&[
        (
            "sauce.cook",
            "---\nservings: 2\n---\n\nSimmer @tomatoes{4}.\n",
        ),
        ("main.cook", "Prepare @./sauce{6%servings}.\n"),
    ]);

    let list = generate(&ctx(&dir), request(&["main.cook"]))
        .expect("generates")
        .value;

    // 2 servings makes 4 tomatoes, so 6 servings makes 12.
    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["12".to_string()]));
}

/// A reference to a recipe that is not there names the recipe that is missing,
/// not the one that asked for it.
#[test]
fn a_missing_referenced_recipe_is_not_found() {
    let dir = dir_with(&[("main.cook", "Prepare @./absent{}.\n")]);

    match generate(&ctx(&dir), request(&["main.cook"])) {
        Err(CoreError::RecipeNotFound { name }) => {
            // `@./absent{}` reaches the lookup spelled the way the platform
            // joins it: `./absent` on Unix, where `find::get_recipe` strips
            // the `./` off before reporting it, and `.\absent` on Windows,
            // where the strip does not match and the prefix survives into the
            // name. Both name the same missing recipe, so the assertion is on
            // the recipe named, with a leading `./` normalised away. Anything
            // else — the referring recipe, or a different name — still fails.
            let named = name.replace('\\', "/");
            let named = named.strip_prefix("./").unwrap_or(&named);
            assert_eq!(named, "absent", "got {name:?}");
        }
        other => panic!("expected RecipeNotFound, got {other:?}"),
    }
}

/// Two recipes referencing each other neither loop nor double-count: the
/// reference that leads back is refused, and each ingredient is counted once.
///
/// `salt` is the one that mattered. It is declared once, in `a`, and used to
/// come out as `2 tsp` — once as asked for, and once more when `b`'s reference
/// back to `a` was expanded a level down
/// (<https://github.com/cooklang/cookcli/issues/424>).
#[test]
fn mutually_referencing_recipes_are_counted_once() {
    let dir = dir_with(&[
        ("a.cook", "Prepare @./b{}.\nAdd @salt{1%tsp}.\n"),
        ("b.cook", "Prepare @./a{}.\nAdd @pepper{1%tsp}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["a.cook"])).expect("a cycle must not fail");

    assert_eq!(
        quantities(&outcome.value, "salt"),
        Some(vec!["1 tsp".to_string()])
    );
    assert_eq!(
        quantities(&outcome.value, "pepper"),
        Some(vec!["1 tsp".to_string()])
    );
}

/// Silence would be the worse failure: the list is right, but the collection
/// still has a structural problem the author should know about.
#[test]
fn a_reference_cycle_raises_a_warning_naming_it() {
    let dir = dir_with(&[
        ("a.cook", "Prepare @./b{}.\nAdd @salt{1%tsp}.\n"),
        ("b.cook", "Prepare @./a{}.\nAdd @pepper{1%tsp}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["a.cook"])).expect("a cycle must not fail");

    let cycles: Vec<&Diagnostic> = outcome
        .diagnostics
        .iter()
        .filter(|d| d.message.contains("circular"))
        .collect();
    assert_eq!(cycles.len(), 1, "expected one warning: {cycles:?}");
    assert_eq!(cycles[0].severity, Severity::Warning);
    assert!(
        cycles[0].message.contains("a.cook") && cycles[0].message.contains("b.cook"),
        "the warning must name the cycle, not just its end: {}",
        cycles[0].message
    );
}

/// A recipe that references itself is the one-step case of the same thing.
#[test]
fn a_self_referencing_recipe_is_counted_once() {
    let dir = dir_with(&[("solo.cook", "Prepare @./solo{}.\nAdd @sugar{1%tsp}.\n")]);

    let outcome = generate(&ctx(&dir), request(&["solo.cook"])).expect("a cycle must not fail");

    assert_eq!(
        quantities(&outcome.value, "sugar"),
        Some(vec!["1 tsp".to_string()])
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| d.message.contains("circular")),
        "expected a cycle warning: {:?}",
        outcome.diagnostics
    );
}

/// Cycle detection tracks the chain of ancestors, not every recipe seen, so a
/// sub-recipe two dishes both call for is still counted for each of them.
///
/// Getting this wrong in the other direction — deduplicating everything — would
/// under-count exactly as silently as the cycle over-counted.
#[test]
fn a_recipe_referenced_by_two_others_is_counted_for_both() {
    let dir = dir_with(&[
        ("dressing.cook", "Whisk @oil{50%ml}.\n"),
        ("pasta.cook", "Toss @./dressing{} with @pasta{200%g}.\n"),
        ("salad.cook", "Toss @./dressing{} with @leaves{100%g}.\n"),
        ("dinner.cook", "Serve @./pasta{} and @./salad{}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["dinner.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "oil"),
        Some(vec!["100 ml".to_string()]),
        "both dishes need the dressing"
    );
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|d| d.message.contains("circular")),
        "a shared sub-recipe is not a cycle: {:?}",
        outcome.diagnostics
    );
}

/// The ancestor chain bounds the recursion, but it bounds it at "every recipe
/// in the collection" — one file per level. Expanding that as native recursion
/// overflowed the stack and aborted at around two thousand levels, which
/// `cook server` and `cook sync` can both be pointed at.
///
/// So there is a depth limit as well, far above anything a real collection
/// reaches. It says so rather than truncating quietly.
#[test]
fn a_chain_deeper_than_any_real_collection_stops_and_says_so() {
    let depth = 150;
    let files: Vec<(String, String)> = (0..depth)
        .map(|i| {
            let next = if i + 1 < depth {
                format!("Make @./r{}{{}} and ", i + 1)
            } else {
                String::new()
            };
            (
                format!("r{i}.cook"),
                format!("{next}add @ing{i}{{1%tsp}}.\n"),
            )
        })
        .collect();
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    let dir = dir_with(&borrowed);

    let outcome = generate(&ctx(&dir), request(&["r0.cook"])).expect("a deep chain must not fail");

    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Warning && d.message.contains("deep")),
        "the shopper has to be told the list stops short: {:?}",
        outcome.diagnostics
    );
    assert!(
        quantities(&outcome.value, "ing0").is_some(),
        "everything above the limit is still on the list"
    );
    assert!(
        quantities(&outcome.value, &format!("ing{}", depth - 1)).is_none(),
        "and everything below it is not"
    );

    let stopped = outcome
        .diagnostics
        .iter()
        .find(|d| d.message.contains("deep"))
        .expect("checked above");
    assert!(
        stopped
            .location
            .as_ref()
            .and_then(|l| l.file.as_deref())
            .is_some(),
        "like the cycle warning, it names the recipe it concerns so a UI does \
         not have to read the file name back out of the message: {stopped:?}"
    );
}

/// `included_references` is what the web server uses to let a shopper drop one
/// sub-recipe from a menu without dropping the rest.
#[test]
fn included_references_selects_which_references_to_follow() {
    let dir = dir_with(&[
        ("sauce.cook", "Simmer @tomatoes{4}.\n"),
        ("stock.cook", "Simmer @bones{1%kg}.\n"),
        ("main.cook", "Prepare @./sauce{} and @./stock{}.\n"),
    ]);

    let mut list = ShoppingIngredients::default();
    let included = ["sauce".to_string()];
    extract_ingredients(
        &ctx(&dir),
        &at_path("main.cook"),
        &ExtractOptions {
            ignore_references: false,
            included_references: Some(&included),
            include_optional: false,
            confined: false,
            within: None,
            reads: None,
        },
        &mut list,
    )
    .expect("extracts");

    let names: Vec<&String> = list.required.iter().map(|(name, _)| name).collect();
    assert!(names.contains(&&"tomatoes".to_string()), "{names:?}");
    assert!(
        !names.contains(&&"bones".to_string()),
        "an excluded reference must not be expanded: {names:?}"
    );
}

/// `included_references` names the references of the recipe a shopper is
/// looking at, so it filters that level and nothing below it. A sub-recipe
/// reached *through* an included reference is followed whether or not it was
/// named — the shopper never saw it to tick it.
///
/// `stock` is the one that matters: excluded where `main` names it directly,
/// still counted where the sauce calls for it. One kilo, not two and not none.
#[test]
fn included_references_filter_the_top_level_only() {
    let dir = dir_with(&[
        ("main.cook", "Prepare @./sauce{} and @./stock{}.\n"),
        ("sauce.cook", "Simmer @tomatoes{4} with @./stock{}.\n"),
        ("stock.cook", "Simmer @bones{1%kg}.\n"),
    ]);

    let mut list = ShoppingIngredients::default();
    let included = ["sauce".to_string()];
    extract_ingredients(
        &ctx(&dir),
        &at_path("main.cook"),
        &ExtractOptions {
            ignore_references: false,
            included_references: Some(&included),
            include_optional: false,
            confined: false,
            within: None,
            reads: None,
        },
        &mut list,
    )
    .expect("extracts");

    let items: Vec<(&String, String)> = list
        .required
        .iter()
        .map(|(name, q)| {
            (
                name,
                q.iter().map(quantity_fmt).collect::<Vec<_>>().join(", "),
            )
        })
        .collect();
    assert!(
        items.iter().any(|(name, _)| *name == "tomatoes"),
        "{items:?}"
    );
    assert_eq!(
        items
            .iter()
            .find(|(name, _)| *name == "bones")
            .map(|(_, q)| q.as_str()),
        Some("1 kg"),
        "the stock the sauce calls for is counted, the one main names is not: {items:?}"
    );
}

/// `None` follows every reference — the difference from the test above.
#[test]
fn no_included_references_follows_all_of_them() {
    let dir = dir_with(&[
        ("sauce.cook", "Simmer @tomatoes{4}.\n"),
        ("stock.cook", "Simmer @bones{1%kg}.\n"),
        ("main.cook", "Prepare @./sauce{} and @./stock{}.\n"),
    ]);

    let mut list = ShoppingIngredients::default();
    extract_ingredients(
        &ctx(&dir),
        &at_path("main.cook"),
        &ExtractOptions::default(),
        &mut list,
    )
    .expect("extracts");

    let names: Vec<&String> = list.required.iter().map(|(name, _)| name).collect();
    assert!(names.contains(&&"tomatoes".to_string()), "{names:?}");
    assert!(names.contains(&&"bones".to_string()), "{names:?}");
}

/// Several calls accumulate into one list — the reason `extract_ingredients` is
/// public at all.
#[test]
fn extract_ingredients_accumulates_across_calls() {
    let dir = dir_with(&[
        ("a.cook", "Add @tomatoes{3}.\n"),
        ("b.cook", "Add @tomatoes{2}.\n"),
    ]);
    let ctx = ctx(&dir);

    let mut list = ShoppingIngredients::default();
    for name in ["a.cook", "b.cook"] {
        extract_ingredients(&ctx, &at_path(name), &ExtractOptions::default(), &mut list)
            .expect("extracts");
    }

    let items: Vec<(&String, String)> = list
        .required
        .iter()
        .map(|(name, q)| {
            (
                name,
                q.iter().map(quantity_fmt).collect::<Vec<_>>().join(", "),
            )
        })
        .collect();
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0].1, "5");
}

// ---------------------------------------------------------------------------
// Optional ingredients
// ---------------------------------------------------------------------------

const EGGS_ON_TOAST: &str = "\
Fry @eggs{2} in @butter{10%g}.

Serve on @toast{2%slices}, garnished with @?chives and @?chilli flakes{1%pinch}.
";

fn with_optional(names: &[&str]) -> GenerateRequest {
    GenerateRequest {
        include_optional: true,
        ..request(names)
    }
}

/// `(name, optional)` for every item on the uncategorised view, in order.
fn names_and_flags(list: &AggregatedList) -> Vec<(&str, bool)> {
    list.items
        .iter()
        .map(|i| (i.name.as_str(), i.optional))
        .collect()
}

/// A recipe contributes only what it needs unless optional ingredients are
/// asked for.
#[test]
fn optional_ingredients_are_left_out_by_default() {
    let dir = dir_with(&[("eggs.cook", EGGS_ON_TOAST)]);

    let list = generate(&ctx(&dir), request(&["eggs.cook"]))
        .expect("generates")
        .value;

    assert_eq!(
        names_and_flags(&list),
        vec![("eggs", false), ("butter", false), ("toast", false)]
    );
}

/// Asked for, they follow the required ingredients, marked optional.
#[test]
fn included_optional_ingredients_are_marked() {
    let dir = dir_with(&[("eggs.cook", EGGS_ON_TOAST)]);

    let list = generate(&ctx(&dir), with_optional(&["eggs.cook"]))
        .expect("generates")
        .value;

    assert_eq!(
        names_and_flags(&list),
        vec![
            ("eggs", false),
            ("butter", false),
            ("toast", false),
            ("chives", true),
            ("chilli flakes", true),
        ]
    );
    assert_eq!(
        quantities(&list, "chilli flakes"),
        Some(vec!["1 pinch".to_string()])
    );
}

/// Required and optional amounts of one ingredient are two items, across
/// recipes too, so the required total stays what the recipes cannot do
/// without.
#[test]
fn optional_amounts_are_not_merged_into_required_ones() {
    let dir = dir_with(&[
        (
            "risotto.cook",
            "Stir @parmesan{100%g} in.\n\nTop with @?parmesan{50%g}.\n",
        ),
        ("salad.cook", "Shave @parmesan{20%g} over.\n"),
    ]);

    let list = generate(&ctx(&dir), with_optional(&["risotto.cook", "salad.cook"]))
        .expect("generates")
        .value;

    let parmesan: Vec<(bool, Vec<String>)> = list
        .items
        .iter()
        .filter(|i| i.name == "parmesan")
        .map(|i| (i.optional, i.quantities.clone()))
        .collect();
    assert_eq!(
        parmesan,
        vec![
            (false, vec!["120 g".to_string()]),
            (true, vec!["50 g".to_string()]),
        ]
    );
}

/// An optional recipe reference is left out with everything it would add,
/// and included it makes all of that optional.
#[test]
fn an_optional_reference_makes_everything_it_adds_optional() {
    let dir = dir_with(&[
        (
            "steak.cook",
            "Grill @steak{1}. Serve with @?./sauces/chimichurri{}.\n",
        ),
        (
            "sauces/chimichurri.cook",
            "Blend @parsley{20%g} with @oil{50%ml}.\n",
        ),
    ]);

    let without = generate(&ctx(&dir), request(&["steak.cook"]))
        .expect("generates")
        .value;
    assert_eq!(names_and_flags(&without), vec![("steak", false)]);

    let with = generate(&ctx(&dir), with_optional(&["steak.cook"]))
        .expect("generates")
        .value;
    assert_eq!(
        names_and_flags(&with),
        vec![("steak", false), ("parsley", true), ("oil", true)]
    );
}

/// Optional items sit in their aisle category after the required ones, and a
/// category only optional items land in still keeps the configuration's
/// order.
#[test]
fn optional_items_are_categorised_after_required_ones() {
    let dir = dir_with(&[("a.cook", "Add @?lettuce, @milk{1%l} and @?milk{100%ml}.\n")]);
    let ctx = ctx(&dir).with_aisle(ConfigSource::Inline(AISLE.to_string()));

    let list = generate(&ctx, with_optional(&["a.cook"]))
        .expect("generates")
        .value;

    let categories: Vec<(&str, Vec<(&str, bool)>)> = list
        .categories
        .iter()
        .map(|c| {
            (
                c.name.as_str(),
                c.items
                    .iter()
                    .map(|i| (i.name.as_str(), i.optional))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        categories,
        vec![
            ("produce", vec![("lettuce", true)]),
            ("dairy", vec![("milk", false), ("milk", true)]),
        ]
    );
}

/// Pantry stock counts against the required amount. An optional ingredient
/// nothing requires is subtracted from as usual; one also required keeps its
/// whole optional amount rather than being subtracted from twice.
#[test]
fn the_pantry_is_not_subtracted_twice() {
    let dir = dir_with(&[(
        "a.cook",
        "Add @parmesan{100%g}, @?parmesan{50%g} and @?chives{10%g}.\n",
    )]);
    let ctx = ctx(&dir).with_pantry(ConfigSource::Inline(
        "[fridge]\nparmesan = \"120%g\"\nchives = \"4%g\"\n".to_string(),
    ));

    let list = generate(&ctx, with_optional(&["a.cook"]))
        .expect("generates")
        .value;

    let items: Vec<(&str, bool, Vec<String>)> = list
        .items
        .iter()
        .map(|i| (i.name.as_str(), i.optional, i.quantities.clone()))
        .collect();
    assert_eq!(
        items,
        vec![
            ("parmesan", true, vec!["50 g".to_string()]),
            ("chives", true, vec!["6 g".to_string()]),
        ]
    );
}

/// The amounts a selection line records are the recipe's optional amounts at
/// the recipe's scale, added up per ingredient, and split where they do not
/// add up.
#[test]
fn optional_selections_are_scaled_and_summed() {
    let dir = dir_with(&[(
        "risotto.cook",
        "Stir @parmesan{100%g} in.\n\n\
         Top with @?parmesan{50%g}, then @?parmesan{20%g}.\n\n\
         Add @?chilli{1%pinch} and @?chilli{2%g}, and @?basil.\n",
    )]);

    let selections = optional_selections(
        &ctx(&dir),
        &ScaledRecipe::scaled(RecipeSource::Path("risotto.cook".into()), 2.0),
        &[
            " Parmesan".to_string(),
            "chilli".to_string(),
            "basil".to_string(),
        ],
        false,
    )
    .expect("reads the recipe")
    .value;

    let got: Vec<(&str, Option<&str>)> = selections
        .iter()
        .map(|s| (s.name.as_str(), s.quantity.as_deref()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("parmesan", Some("140%g")),
            ("chilli", Some("4%g")),
            ("chilli", Some("2%pinch")),
            ("basil", None),
        ]
    );
}

/// A selection line holds the exact amount, written as the iOS and Android
/// apps write it: a third is `1/3`, never the `0.333` shown on screen, a half
/// is `0.5`, and the noise of scaling (`0.1` × 3) is gone.
#[test]
fn optional_selections_are_exact() {
    let dir = dir_with(&[(
        "a.cook",
        "Add @?chilli flakes{1/3-1/2%tsp}, @?pepper{1/3%tsp} and @?lemon zest{0.1%tbsp}.\n",
    )]);

    for (scale, expected) in [
        (1.0, ["1/3-0.5%tsp", "1/3%tsp", "0.1%tbsp"]),
        (2.0, ["2/3-1%tsp", "2/3%tsp", "0.2%tbsp"]),
        (3.0, ["1-1.5%tsp", "1%tsp", "0.3%tbsp"]),
        (4.0, ["1 1/3-2%tsp", "1 1/3%tsp", "0.4%tbsp"]),
    ] {
        let selections = optional_selections(
            &ctx(&dir),
            &ScaledRecipe::scaled(RecipeSource::Path("a.cook".into()), scale),
            &[
                "chilli flakes".to_string(),
                "lemon zest".to_string(),
                "pepper".to_string(),
            ],
            false,
        )
        .expect("reads the recipe")
        .value;

        let got: Vec<&str> = selections
            .iter()
            .map(|s| s.quantity.as_deref().unwrap())
            .collect();
        assert_eq!(got, expected, "at ×{scale}");
    }
}

/// The rule [`stored_number`] shares with the apps, on the cases the
/// bindings test (`amounts_in_cooklang_syntax`) and on noise only rounding
/// removes.
#[test]
fn stored_numbers_match_the_apps() {
    let written =
        |value: f64| Quantity::new(Value::Number(stored_number(value)), None).to_cooklang();
    assert_eq!(written(2.0), "2");
    assert_eq!(written(0.5), "0.5");
    assert_eq!(written(1.0 / 3.0), "1/3");
    assert_eq!(written(2.0 / 3.0 * 2.0), "1 1/3");
    assert_eq!(written(0.1 + 0.2), "0.3");
    // 21/100 is no fraction the writer uses, so only rounding cleans it.
    assert_eq!(written(0.07 * 3.0), "0.21");
    // A seventh is no fraction the writer uses either: twelve decimals.
    assert_eq!(written(1.0 / 7.0), "0.142857142857");
}

/// A range selection goes through the `.shopping-list` file and back into
/// the list as the same range.
#[test]
fn a_range_selection_reads_back_as_the_same_range() {
    let dir = dir_with(&[("a.cook", "Add @?chilli flakes{1/3-1/2%tsp}.\n")]);
    let selections = optional_selections(
        &ctx(&dir),
        &at_path("a.cook"),
        &["chilli flakes".to_string()],
        false,
    )
    .expect("reads the recipe")
    .value;

    let store = ShoppingListStore::new(&base(&dir));
    store
        .add(StoredEntry {
            name: "a".to_string(),
            path: "a.cook".to_string(),
            scale: 1.0,
            included_references: None,
            included_reference_names: None,
            included_reference_scales: None,
            recipes: None,
            optional_ingredients: selections,
            optional_references: Vec::new(),
        })
        .unwrap();
    let file = std::fs::read_to_string(base(&dir).join(".shopping-list").as_std_path()).unwrap();
    assert_eq!(file, "./a.cook\n  ? chilli flakes{1/3-0.5%tsp}\n");

    let stored = store.load().unwrap().remove(0).optional_ingredients;
    let mut list = ShoppingIngredients::default();
    let diagnostics = add_optional_selections(&mut list, &stored);

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let (name, quantity) = list.optional.iter().next().unwrap();
    let component = quantity.iter().next().unwrap();
    assert_eq!(name, "chilli flakes");
    assert_eq!(component.unit(), Some("tsp"));
    assert_eq!(
        component.value(),
        &Value::Range {
            start: Number::Fraction {
                whole: 0,
                num: 1,
                den: 3,
                err: 0.0
            },
            end: Number::Regular(0.5),
        }
    );
}

/// Only optional ingredients can be selected, and only by a name the recipe
/// has.
#[test]
fn optional_selections_ignore_required_and_unknown_names() {
    let dir = dir_with(&[("a.cook", "Add @salt{1%tsp} and @?chives.\n")]);

    let selections = optional_selections(
        &ctx(&dir),
        &at_path("a.cook"),
        &["salt".to_string(), "nutmeg".to_string()],
        false,
    )
    .expect("reads the recipe")
    .value;

    assert!(selections.is_empty(), "{selections:?}");
}

/// Stored selections join the optional list as written, not scaled again,
/// and several lines for one name add up.
#[test]
fn stored_selections_are_added_as_optional_amounts() {
    let mut list = ShoppingIngredients::default();
    let diagnostics = add_optional_selections(
        &mut list,
        &[
            OptionalSelection {
                name: "parmesan".to_string(),
                quantity: Some("50%g".to_string()),
            },
            OptionalSelection {
                name: "parmesan".to_string(),
                quantity: Some("20%g".to_string()),
            },
            OptionalSelection {
                name: "chives".to_string(),
                quantity: None,
            },
        ],
    );

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert!(list.required.is_empty());
    let got: Vec<(String, String)> = list
        .optional
        .iter()
        .map(|(name, q)| (name.clone(), q.to_string()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("parmesan".to_string(), "70 g".to_string()),
            ("chives".to_string(), String::new()),
        ]
    );
}

// ---------------------------------------------------------------------------
// Diagnostics and errors
// ---------------------------------------------------------------------------

/// With several recipes going into one list, a warning that does not say which
/// recipe it came from is useless.
#[test]
fn warnings_are_attributed_to_the_recipe_that_raised_them() {
    let dir = dir_with(&[
        ("clean.cook", "Add @tomatoes{3}.\n"),
        // Deprecated `>>` metadata parses, but warns.
        ("old.cook", ">> title: Old Style\n\nAdd @salt{1%tsp}.\n"),
    ]);

    let ctx = ctx(&dir).with_aisle(ConfigSource::Inline(AISLE.to_string()));
    let outcome =
        generate(&ctx, request(&["clean.cook", "old.cook"])).expect("parses despite warning");

    assert!(!outcome.diagnostics.is_empty(), "expected a diagnostic");
    for diagnostic in &outcome.diagnostics {
        assert_eq!(diagnostic.severity, Severity::Warning, "{diagnostic:?}");
        assert_eq!(
            diagnostic
                .location
                .as_ref()
                .and_then(|l| l.file.as_deref())
                .and_then(Utf8Path::file_name),
            Some("old.cook"),
            "every warning must name the recipe it came from, and only the \
             recipe that raised it: {diagnostic:?}"
        );
    }
}

#[test]
fn a_missing_recipe_is_not_found() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{3}.\n")]);

    match generate(&ctx(&dir), request(&["absent.cook"])) {
        Err(CoreError::RecipeNotFound { name }) => assert_eq!(name, "absent.cook"),
        other => panic!("expected RecipeNotFound, got {other:?}"),
    }
}

#[test]
fn a_recipe_that_does_not_parse_is_a_parse_error_naming_its_file() {
    let dir = dir_with(&[("broken.cook", "Add @{1%tsp}.\n")]);

    match generate(&ctx(&dir), request(&["broken.cook"])) {
        Err(CoreError::Parse {
            name, diagnostics, ..
        }) => {
            assert!(name.ends_with("broken.cook"), "{name}");
            assert_eq!(diagnostics.len(), 1);
            assert_eq!(diagnostics[0].severity, Severity::Error);
        }
        other => panic!("expected CoreError::Parse, got {other:?}"),
    }
}

/// The one warning a reference that could not be scaled raises, checked for
/// what every such warning must say: that it is a warning, and which recipe
/// wrote the reference.
fn unexpanded_warning(diagnostics: &[Diagnostic]) -> &Diagnostic {
    let found: Vec<&Diagnostic> = diagnostics
        .iter()
        .filter(|d| d.message.contains("Could not scale recipe reference"))
        .collect();
    assert_eq!(found.len(), 1, "{diagnostics:?}");
    let warning = found[0];
    assert_eq!(warning.severity, Severity::Warning, "{warning:?}");
    assert!(
        warning.message.contains("on the list as written"),
        "{warning:?}"
    );
    assert!(
        file_name(warning).is_some(),
        "the warning names the recipe holding the reference: {warning:?}"
    );
    warning
}

/// The file a diagnostic is attributed to, by name.
fn file_name(diagnostic: &Diagnostic) -> Option<&str> {
    diagnostic
        .location
        .as_ref()
        .and_then(|l| l.file.as_deref())
        .and_then(Utf8Path::file_name)
}

/// A reference its recipe cannot be scaled for is wrong, but only the
/// reference is: everything else still makes the list, and the reference is on
/// it as written (<https://github.com/cooklang/cookcli/issues/682>). It used to
/// fail the whole list.
#[test]
fn an_unscalable_reference_is_listed_as_written() {
    let dir = dir_with(&[
        // No `yield` metadata, so scaling to a yield target cannot work.
        ("sauce.cook", "Simmer @tomatoes{4}.\n"),
        (
            "main.cook",
            "Prepare @./sauce{500%ml} with @pasta{200%g}.\n",
        ),
        ("salad.cook", "Toss @lettuce{1}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["main.cook", "salad.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "sauce"),
        Some(vec!["500 ml".to_string()])
    );
    assert_eq!(quantities(&outcome.value, "tomatoes"), None);
    assert_eq!(
        quantities(&outcome.value, "pasta"),
        Some(vec!["200 g".to_string()])
    );
    assert_eq!(
        quantities(&outcome.value, "lettuce"),
        Some(vec!["1".to_string()])
    );

    let warning = unexpanded_warning(&outcome.diagnostics);
    assert_eq!(file_name(warning), Some("main.cook"));
    assert!(warning.message.contains("'sauce'"), "{warning:?}");
    assert!(
        warning.message.contains("`yield: 500%ml`"),
        "the warning says what to write, in the unit asked for: {warning:?}"
    );
    assert_eq!(
        warning.kind,
        Some(DiagnosticKind::UnscalableReference {
            reference: "sauce".to_string(),
            amount: "500 ml".to_string(),
            cause: UnscalableCause::NoYield {
                unit: "ml".to_string()
            },
        }),
        "the parts a caller words the warning from, in another language say"
    );
}

/// What is listed is the amount the reference asks for once the recipe holding
/// it was scaled — the 300 g a carbonara for two asks of its fresh pasta, not
/// the 600 g it is written with.
#[test]
fn an_unscalable_reference_is_listed_at_its_holders_scale() {
    let dir = dir_with(&[
        (
            "pasta.cook",
            "---\nservings: 4\n---\n\nKnead @flour{400%g}.\n",
        ),
        ("carbonara.cook", "Boil @./pasta{600%g}.\n"),
    ]);

    let outcome = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![ScaledRecipe::scaled(
                RecipeSource::Path("carbonara.cook".into()),
                0.5,
            )],
            ..request(&[])
        },
    )
    .expect("generates");

    assert_eq!(
        quantities(&outcome.value, "pasta"),
        Some(vec!["300 g".to_string()])
    );
    assert_eq!(quantities(&outcome.value, "flour"), None);
    unexpanded_warning(&outcome.diagnostics);
}

/// A reference deeper down is attributed to the recipe that wrote it, not to
/// the one the list was asked for.
#[test]
fn an_unscalable_reference_deeper_down_names_the_recipe_holding_it() {
    let dir = dir_with(&[
        ("menu.cook", "Make @./dinner{} and buy @bread{1}.\n"),
        ("dinner.cook", "Prepare @./sauce{500%ml}.\n"),
        ("sauce.cook", "Simmer @tomatoes{4}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["menu.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "bread"),
        Some(vec!["1".to_string()])
    );
    assert_eq!(
        quantities(&outcome.value, "sauce"),
        Some(vec!["500 ml".to_string()])
    );
    assert_eq!(
        file_name(unexpanded_warning(&outcome.diagnostics)),
        Some("dinner.cook")
    );
}

/// An amount that is not a number cannot be a target at all. Listed as
/// written too, rather than failing the list.
#[test]
fn a_reference_whose_amount_is_not_a_number_is_listed_as_written() {
    let dir = dir_with(&[
        (
            "sauce.cook",
            "---\nyield: 500%ml\n---\n\nSimmer @tomatoes{4}.\n",
        ),
        ("main.cook", "Prepare @./sauce{a splash}.\n"),
    ]);

    let outcome = generate(&ctx(&dir), request(&["main.cook"])).expect("generates");

    assert_eq!(
        quantities(&outcome.value, "sauce"),
        Some(vec!["a splash".to_string()])
    );
    assert_eq!(quantities(&outcome.value, "tomatoes"), None);
    let warning = unexpanded_warning(&outcome.diagnostics);
    assert!(warning.message.contains("not a number"), "{warning:?}");
    assert!(
        matches!(
            &warning.kind,
            Some(DiagnosticKind::UnscalableReference {
                cause: UnscalableCause::NotANumber,
                ..
            })
        ),
        "{warning:?}"
    );
}

/// An optional reference stays optional when it is listed as written.
#[test]
fn an_unscalable_optional_reference_is_listed_as_optional() {
    let dir = dir_with(&[
        ("sauce.cook", "Simmer @tomatoes{4}.\n"),
        ("main.cook", "Serve with @?./sauce{500%ml}.\n"),
    ]);

    let list = generate(&ctx(&dir), with_optional(&["main.cook"]))
        .expect("generates")
        .value;
    assert_eq!(names_and_flags(&list), vec![("sauce", true)]);

    let list = generate(&ctx(&dir), request(&["main.cook"]))
        .expect("generates")
        .value;
    assert!(list.items.is_empty(), "{:?}", list.items);
}

// ---------------------------------------------------------------------------
// The two views of the result
// ---------------------------------------------------------------------------

/// `items` and `categories` must describe the same list, or `--plain` and the
/// default output would disagree about what to buy.
#[test]
fn both_views_hold_the_same_ingredients() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{3}, @milk{1%l} and @sand{1%kg}.\n")]);
    let ctx = ctx(&dir).with_aisle(ConfigSource::Inline(AISLE.to_string()));

    let list = generate(&ctx, request(&["a.cook"]))
        .expect("generates")
        .value;

    let mut flat: Vec<&ListItem> = list.items.iter().collect();
    let mut grouped: Vec<&ListItem> = list.categories.iter().flat_map(|c| &c.items).collect();
    flat.sort_by(|a, b| a.name.cmp(&b.name));
    grouped.sort_by(|a, b| a.name.cmp(&b.name));
    assert_eq!(flat, grouped);
    assert!(!list.is_empty());
}

#[test]
fn no_recipes_gives_an_empty_list() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{3}.\n")]);

    let list = generate(&ctx(&dir), request(&[])).expect("generates").value;
    assert!(list.is_empty());
    assert!(list.categories.is_empty());
}

/// `items` keeps the order the recipes introduced the ingredients in, which is
/// what `--plain` shows.
#[test]
fn items_keep_recipe_order() {
    let dir = dir_with(&[
        ("a.cook", "Add @zucchini{1} then @apple{1}.\n"),
        ("b.cook", "Add @banana{1}.\n"),
    ]);

    let list = generate(&ctx(&dir), request(&["a.cook", "b.cook"]))
        .expect("generates")
        .value;

    let names: Vec<&str> = list.items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, vec!["zucchini", "apple", "banana"]);
}

// ---------------------------------------------------------------------------
// In-memory recipes
//
// The case a path-only API cannot serve: an editor putting the buffer someone
// is typing into onto a shopping list, before it has ever been saved.
// ---------------------------------------------------------------------------

/// Recipe text with no file behind it at all — the directory is empty, so a
/// lookup could not have found anything even if one happened.
#[test]
fn in_memory_recipe_text_reaches_the_list() {
    let dir = dir_with(&[]);

    let list = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![ScaledRecipe::new(RecipeSource::Content {
                text: "Add @tomatoes{3} and @salt{1%tsp}.\n".to_string(),
                name: "unsaved buffer".to_string(),
            })],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["3".to_string()]));
    assert_eq!(quantities(&list, "salt"), Some(vec!["1 tsp".to_string()]));
}

/// Two buffers merge into one list exactly as two files would. This is the
/// editor's `generateShoppingList`, which takes an array of recipe texts.
#[test]
fn two_in_memory_recipes_aggregate_into_one_list() {
    let dir = dir_with(&[]);

    let list = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![
                ScaledRecipe::new(RecipeSource::Content {
                    text: "Add @tomatoes{3} and @milk{500%ml}.\n".to_string(),
                    name: "first".to_string(),
                }),
                ScaledRecipe::new(RecipeSource::Content {
                    text: "Add @tomatoes{2} and @milk{1%l}.\n".to_string(),
                    name: "second".to_string(),
                }),
            ],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["5".to_string()]));
    // `ml` and `l` do not add up without a unit database, so both survive, in
    // unit-name order.
    assert_eq!(
        quantities(&list, "milk"),
        Some(vec!["1 l".to_string(), "500 ml".to_string()])
    );
}

/// A path recipe and a buffer in the same request, aggregating together —
/// nothing about `Content` puts it in a separate list.
#[test]
fn a_buffer_and_a_file_aggregate_together() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{3}.\n")]);

    let list = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![
                at_path("a.cook"),
                ScaledRecipe::new(RecipeSource::Content {
                    text: "Add @tomatoes{2}.\n".to_string(),
                    name: "buffer".to_string(),
                }),
            ],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["5".to_string()]));
}

/// The documented boundary: only the *starting* recipe comes from memory. A
/// buffer that references `@./sauce{}` still has that reference resolved from
/// disk under `base_path`, and the referenced recipe's ingredients land on the
/// list.
#[test]
fn an_in_memory_recipe_expands_references_from_disk() {
    let dir = dir_with(&[("sauce.cook", "Simmer @tomatoes{4} in @oil{1%tbsp}.\n")]);

    let list = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![ScaledRecipe::new(RecipeSource::Content {
                text: "Prepare @./sauce{} and add @basil{1}.\n".to_string(),
                name: "buffer".to_string(),
            })],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["4".to_string()]));
    assert_eq!(quantities(&list, "oil"), Some(vec!["1 tbsp".to_string()]));
    assert_eq!(quantities(&list, "basil"), Some(vec!["1".to_string()]));
    // Expanded, not listed: `sauce` itself is not something to buy. That is
    // the difference from `ignore_references`, and it must not depend on
    // whether the recipe came from a file or a buffer.
    assert_eq!(quantities(&list, "sauce"), None, "{:?}", list.items);
}

/// The other half of that boundary, stated as a failure: a buffer referencing
/// a recipe that exists only in another buffer cannot work, and says so in the
/// same words a path recipe would.
#[test]
fn a_reference_from_a_buffer_to_an_unsaved_recipe_is_not_found() {
    let dir = dir_with(&[]);

    match generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![ScaledRecipe::new(RecipeSource::Content {
                text: "Prepare @./sauce{}.\n".to_string(),
                name: "buffer".to_string(),
            })],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    ) {
        Err(CoreError::RecipeNotFound { name }) => assert!(name.contains("sauce"), "{name}"),
        other => panic!("expected RecipeNotFound, got {other:?}"),
    }
}

/// Mutation guard: `Content` must use the text it was handed and never look
/// its `name` up. `decoy.cook` exists on disk with entirely different
/// ingredients, so an implementation that resolved the name would be caught.
#[test]
fn in_memory_text_is_used_and_the_name_is_never_looked_up() {
    let dir = dir_with(&[("decoy.cook", "Simmer @bones{1%kg}.\n")]);

    let list = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![ScaledRecipe::new(RecipeSource::Content {
                text: "Add @tomatoes{3}.\n".to_string(),
                name: "decoy.cook".to_string(),
            })],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["3".to_string()]));
    assert_eq!(
        quantities(&list, "bones"),
        None,
        "the file named by `name` must not be read: {:?}",
        list.items
    );
}

#[test]
fn the_request_scale_applies_to_an_in_memory_recipe() {
    let dir = dir_with(&[]);

    let list = generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![ScaledRecipe::scaled(
                RecipeSource::Content {
                    text: "Add @tomatoes{3}.\n".to_string(),
                    name: "buffer".to_string(),
                },
                4.0,
            )],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["12".to_string()]));
}

/// Mutation guard: the supplied `name` is what identifies a buffer that will
/// not parse. Nothing else can — there is no file to name — so an
/// implementation that dropped it, or substituted a placeholder, would leave
/// the caller unable to say which of several buffers was at fault.
#[test]
fn a_broken_buffer_is_a_parse_error_naming_the_supplied_name() {
    let dir = dir_with(&[]);

    match generate(
        &ctx(&dir),
        GenerateRequest {
            recipes: vec![ScaledRecipe::new(RecipeSource::Content {
                text: "Add @{1%tsp}.\n".to_string(),
                name: "Untitled-1".to_string(),
            })],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    ) {
        Err(CoreError::Parse {
            name,
            diagnostics,
            rendered,
        }) => {
            assert_eq!(name, "Untitled-1");
            assert_eq!(diagnostics.len(), 1);
            assert_eq!(diagnostics[0].severity, Severity::Error);
            assert!(
                rendered.contains("Untitled-1"),
                "the rendered report should point at the buffer: {rendered}"
            );
        }
        other => panic!("expected CoreError::Parse, got {other:?}"),
    }
}

/// A warning from a buffer carries a span but no file, because there is no
/// file to open — the same shape `recipe::read` produces for `Content`. Pinned
/// so that a future change cannot quietly invent a path here.
#[test]
fn a_warning_from_a_buffer_carries_no_file() {
    let dir = dir_with(&[]);

    let outcome = generate(
        &ctx(&dir),
        GenerateRequest {
            // Deprecated `>>` metadata parses, but warns.
            recipes: vec![ScaledRecipe::new(RecipeSource::Content {
                text: ">> title: Old Style\n\nAdd @salt{1%tsp}.\n".to_string(),
                name: "buffer".to_string(),
            })],
            ignore_references: false,
            extra_items: Vec::new(),
            include_optional: false,
        },
    )
    .expect("parses despite warning");

    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|d| d.severity == Severity::Warning && d.location.is_some())
        .unwrap_or_else(|| panic!("expected a recipe warning, got {:?}", outcome.diagnostics));
    let location = diagnostic.location.as_ref().expect("filtered for Some");
    assert_eq!(location.file, None, "{diagnostic:?}");
    assert!(location.span.is_some(), "{diagnostic:?}");
}

// ---------------------------------------------------------------------------
// Extra items
// ---------------------------------------------------------------------------

/// Build a request for `recipes` that also carries some extra items.
fn request_with_extras(recipes: &[&str], extras: &[&str]) -> GenerateRequest {
    GenerateRequest {
        recipes: recipes.iter().map(|n| at_path(n)).collect(),
        ignore_references: false,
        extra_items: extras.iter().map(|s| s.to_string()).collect(),
        include_optional: false,
    }
}

/// The whole point of the feature: something no recipe mentions still reaches
/// the list. With no amount of its own it lands there unquantified, the same as
/// an ingredient a recipe named without braces.
#[test]
fn a_bare_extra_item_is_added_without_an_amount() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{2}.\n")]);

    let list = generate(
        &ctx(&dir),
        request_with_extras(&["a.cook"], &["paper towels"]),
    )
    .expect("generates")
    .value;

    assert_eq!(
        quantities(&list, "paper towels"),
        Some(vec![]),
        "the extra item is listed with no quantity"
    );
    // The recipe's own ingredient is untouched.
    assert_eq!(quantities(&list, "tomatoes"), Some(vec!["2".to_string()]));
}

/// A multi-word name survives whole. Cooklang reads `@paper towels` as `paper`
/// plus loose text, so the item is closed with `{}` before it is parsed; this
/// pins that the closing actually happens.
#[test]
fn a_multiword_extra_item_keeps_every_word() {
    let dir = dir_with(&[]);

    let list = generate(&ctx(&dir), request_with_extras(&[], &["kitchen roll"]))
        .expect("generates")
        .value;

    assert_eq!(
        list.items
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>(),
        vec!["kitchen roll"],
        "the whole name is one item, not two"
    );
}

/// An extra item may carry its own amount in the brace form, and it renders the
/// same way a recipe ingredient's amount would.
#[test]
fn an_extra_item_can_carry_its_own_amount() {
    let dir = dir_with(&[]);

    let list = generate(
        &ctx(&dir),
        request_with_extras(&[], &["eggs{12}", "flour{200%g}"]),
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "eggs"), Some(vec!["12".to_string()]));
    assert_eq!(quantities(&list, "flour"), Some(vec!["200 g".to_string()]));
}

/// An extra item is not kept apart from the recipes: one that shares a name
/// with an ingredient a recipe already asks for merges into it, adding the
/// amounts just as two recipes naming it would.
#[test]
fn an_extra_item_merges_with_a_matching_recipe_ingredient() {
    let dir = dir_with(&[("a.cook", "Pour @milk{500%ml}.\n")]);

    let list = generate(
        &ctx(&dir),
        request_with_extras(&["a.cook"], &["milk{250%ml}"]),
    )
    .expect("generates")
    .value;

    assert_eq!(
        list.items.len(),
        1,
        "the extra milk folds into the recipe's, not a second line: {:?}",
        list.items
    );
    assert_eq!(quantities(&list, "milk"), Some(vec!["750 ml".to_string()]));
}

/// Because it is a first-class ingredient, an extra item is grouped by the
/// aisle configuration like any other; one the configuration does not mention
/// falls to "other".
#[test]
fn an_extra_item_is_grouped_by_the_aisle_configuration() {
    let dir = dir_with(&[]);
    let ctx = ctx(&dir).with_aisle(ConfigSource::Inline(AISLE.to_string()));

    let list = generate(&ctx, request_with_extras(&[], &["milk{1%l}", "batteries"]))
        .expect("generates")
        .value;

    let dairy = list
        .categories
        .iter()
        .find(|c| c.name == "dairy")
        .expect("a dairy category");
    assert_eq!(dairy.items[0].name, "milk");

    let other = list
        .categories
        .iter()
        .find(|c| c.name == "other")
        .expect("an other category");
    assert_eq!(other.items[0].name, "batteries");
}

/// The pantry is subtracted from extra items too, so adding one already in
/// stock does not put it on the list.
#[test]
fn an_extra_item_the_pantry_already_holds_is_subtracted() {
    let dir = dir_with(&[]);
    let ctx = ctx(&dir).with_pantry(ConfigSource::Inline(
        "[cupboard]\nsugar = \"500%g\"\n".to_string(),
    ));

    let list = generate(&ctx, request_with_extras(&[], &["sugar{200%g}"]))
        .expect("generates")
        .value;

    assert_eq!(
        quantities(&list, "sugar"),
        None,
        "the pantry covers the extra sugar, so it never reaches the list"
    );
}

/// A stray `@` — the sigil a Cooklang user reaches for out of habit — is
/// tolerated rather than doubled into the name.
#[test]
fn a_leading_at_sign_on_an_extra_item_is_tolerated() {
    let dir = dir_with(&[]);

    let list = generate(&ctx(&dir), request_with_extras(&[], &["@napkins"]))
        .expect("generates")
        .value;

    assert_eq!(quantities(&list, "napkins"), Some(vec![]));
}

/// An entry that is not a valid ingredient is an error, named as the user
/// wrote it so the message points back at what they typed.
#[test]
fn an_empty_extra_item_is_an_error() {
    let dir = dir_with(&[("a.cook", "Add @tomatoes{2}.\n")]);

    let err = generate(&ctx(&dir), request_with_extras(&["a.cook"], &["   "]))
        .expect_err("an empty extra item cannot be an ingredient");

    match err {
        CoreError::Parse { name, .. } => assert_eq!(name, "   "),
        other => panic!("expected CoreError::Parse, got {other:?}"),
    }
}

/// An extra item's name is taken as written: a leading `#` or `~` is no tag
/// or timer here, so `#1 flour` and `~ramen` reach the list whole.
#[test]
fn extra_item_names_that_look_like_markup_are_kept() {
    let dir = dir_with(&[]);

    let list = generate(
        &ctx(&dir),
        request_with_extras(&[], &["#1 flour{2}", "~ramen", "@@milk{1%l}"]),
    )
    .expect("generates")
    .value;

    assert_eq!(
        list.items
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>(),
        vec!["#1 flour", "~ramen", "@milk"]
    );
    assert_eq!(quantities(&list, "#1 flour"), Some(vec!["2".to_string()]));
    assert_eq!(quantities(&list, "~ramen"), Some(vec![]));
    assert_eq!(quantities(&list, "@milk"), Some(vec!["1 l".to_string()]));
}

/// An entry that is not one ingredient line is an error naming it.
#[test]
fn an_extra_item_that_is_not_one_ingredient_is_an_error() {
    let dir = dir_with(&[]);
    for spec in ["{2}", "milk{2", "./Soup", "milk\neggs", "@", "salt [- open"] {
        match generate(&ctx(&dir), request_with_extras(&[], &[spec])) {
            Err(CoreError::Parse {
                name, diagnostics, ..
            }) => {
                assert_eq!(name, spec);
                assert!(!diagnostics.is_empty(), "{spec:?}");
            }
            other => panic!("{spec:?}: expected CoreError::Parse, got {other:?}"),
        }
    }
}

/// A free-hand item of the stored list joins the list under exactly its
/// name, `@` and all, and adds up with another line of that name.
#[test]
fn a_free_hand_item_is_listed_under_its_own_name() {
    let mut list = IngredientList::new();
    for (name, quantity) in [
        ("#1 flour", Some("2")),
        ("~ramen", None),
        ("@milk", Some("1%l")),
        ("@milk", Some("1%l")),
    ] {
        add_free_hand_item(
            &FreeHandItem {
                name: name.to_string(),
                quantity: quantity.map(String::from),
            },
            &mut list,
        );
    }

    let names: Vec<&str> = list.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["#1 flour", "~ramen", "@milk"]);
    let milk = list.iter().find(|(name, _)| *name == "@milk").unwrap().1;
    assert_eq!(milk.to_string(), "2 l");
}

// ---------------------------------------------------------------------------
// Some days of a menu
// ---------------------------------------------------------------------------

/// Two dated days, the same recipe on both and a free-hand ingredient each,
/// then an undated section.
const WEEK: &str = "\
== Monday (2026-10-05) ==

Dinner: \\
- @./stew{} \\
- @almonds{50%g}

== Tuesday (2026-10-06) ==

Dinner: \\
- @./stew{} \\
- @almonds{30%g} \\
- @bread{1}

== Leftovers ==

- @cheese{100%g}
";

const STEW: &str = "Simmer @beans{200%g} with @onion{1}.\n";

fn day(text: &str) -> chrono::NaiveDate {
    chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
}

fn on_days(name: &str, from: Option<&str>, to: Option<&str>) -> ScaledRecipe {
    at_path(name).on_days(DayRange {
        from: from.map(day),
        to: to.map(day),
    })
}

fn request_for(recipes: Vec<ScaledRecipe>) -> GenerateRequest {
    GenerateRequest {
        recipes,
        ignore_references: false,
        extra_items: Vec::new(),
        include_optional: false,
    }
}

#[test]
fn a_section_is_dated_by_the_first_date_in_its_name() {
    let date = |name| section_date(name).map(|(date, _)| date);
    assert_eq!(date("Wednesday (2026-10-07)"), Some(day("2026-10-07")));
    assert_eq!(date("2026-10-07 Dinner"), Some(day("2026-10-07")));
    assert_eq!(
        date("Day 1 (2026-03-04) (2026-03-05)"),
        Some(day("2026-03-04"))
    );
    assert_eq!(date("Lunch (12:30) (2026-03-04)"), Some(day("2026-03-04")));
    assert_eq!(date("Jour (é) (2026-03-04)"), Some(day("2026-03-04")));
    assert_eq!(
        section_date("2026-10-07 Dinner"),
        Some((day("2026-10-07"), " Dinner"))
    );
    for name in [
        "Day 1",
        "Day (2026-02-30)",
        "12026-10-07",
        "2026-10-071",
        "Week 2026-10",
    ] {
        assert_eq!(date(name), None, "{name}");
    }
}

#[test]
fn only_the_chosen_days_of_a_menu_go_on_the_list() {
    let dir = dir_with(&[("week.menu", WEEK), ("stew.cook", STEW)]);

    let list = generate(
        &ctx(&dir),
        request_for(vec![on_days(
            "week.menu",
            Some("2026-10-06"),
            Some("2026-10-06"),
        )]),
    )
    .expect("generates")
    .value;

    // Tuesday alone: one stew, its own almonds and bread, nothing undated.
    assert_eq!(quantities(&list, "beans"), Some(vec!["200 g".to_string()]));
    assert_eq!(quantities(&list, "almonds"), Some(vec!["30 g".to_string()]));
    assert_eq!(quantities(&list, "bread"), Some(vec!["1".to_string()]));
    assert_eq!(quantities(&list, "cheese"), None);
}

/// A plan's days may also be headed by their date, the meal named after it,
/// as the planner reads them.
#[test]
fn a_day_may_be_headed_by_its_date() {
    const PLAN: &str = "\
= 2026-10-05 Dinner

- @./stew{}

= 2026-10-06 Dinner

- @bread{1}
";
    let dir = dir_with(&[("plan.menu", PLAN), ("stew.cook", STEW)]);

    let list = generate(
        &ctx(&dir),
        request_for(vec![on_days("plan.menu", Some("2026-10-06"), None)]),
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "bread"), Some(vec!["1".to_string()]));
    assert_eq!(quantities(&list, "beans"), None);
}

/// Narrowing to some days still leaves optional ingredients out unless they
/// are asked for, and then marks them as optional.
#[test]
fn the_chosen_days_keep_optional_ingredients_apart() {
    const PLAN: &str = "\
== Monday (2026-10-05) ==

- @?chives{5%g}

== Tuesday (2026-10-06) ==

- @bread{1} \\
- @?chives{10%g}
";
    let dir = dir_with(&[("plan.menu", PLAN)]);
    let tuesday = || vec![on_days("plan.menu", Some("2026-10-06"), None)];

    let without = generate(&ctx(&dir), request_for(tuesday()))
        .expect("generates")
        .value;
    assert_eq!(names_and_flags(&without), vec![("bread", false)]);

    let with = generate(
        &ctx(&dir),
        GenerateRequest {
            include_optional: true,
            ..request_for(tuesday())
        },
    )
    .expect("generates")
    .value;
    assert_eq!(
        names_and_flags(&with),
        vec![("bread", false), ("chives", true)]
    );
    assert_eq!(quantities(&with, "chives"), Some(vec!["10 g".to_string()]));
}

#[test]
fn either_end_of_the_range_may_be_open() {
    let dir = dir_with(&[("week.menu", WEEK), ("stew.cook", STEW)]);

    let up_to_monday = generate(
        &ctx(&dir),
        request_for(vec![on_days("week.menu", None, Some("2026-10-05"))]),
    )
    .expect("generates")
    .value;
    assert_eq!(
        quantities(&up_to_monday, "almonds"),
        Some(vec!["50 g".to_string()])
    );
    assert_eq!(quantities(&up_to_monday, "bread"), None);

    let from_monday = generate(
        &ctx(&dir),
        request_for(vec![on_days("week.menu", Some("2026-10-05"), None)]),
    )
    .expect("generates")
    .value;
    assert_eq!(
        quantities(&from_monday, "beans"),
        Some(vec!["400 g".to_string()])
    );
    assert_eq!(
        quantities(&from_monday, "almonds"),
        Some(vec!["80 g".to_string()])
    );
    // Undated sections are not a day, so a range leaves them out.
    assert_eq!(quantities(&from_monday, "cheese"), None);
}

#[test]
fn the_chosen_days_scale_with_the_menu() {
    let dir = dir_with(&[("week.menu", WEEK), ("stew.cook", STEW)]);

    let list = generate(
        &ctx(&dir),
        request_for(vec![ScaledRecipe::scaled(
            RecipeSource::Path("week.menu".into()),
            2.0,
        )
        .on_days(DayRange {
            from: Some(day("2026-10-06")),
            to: None,
        })]),
    )
    .expect("generates")
    .value;

    assert_eq!(quantities(&list, "beans"), Some(vec!["400 g".to_string()]));
    assert_eq!(quantities(&list, "almonds"), Some(vec!["60 g".to_string()]));
}

#[test]
fn a_recipe_without_days_is_taken_whole_and_quietly() {
    let dir = dir_with(&[("week.menu", WEEK), ("stew.cook", STEW)]);

    let outcome = generate(
        &ctx(&dir),
        request_for(vec![on_days("stew.cook", Some("2026-10-06"), None)]),
    )
    .expect("generates");

    assert_eq!(
        quantities(&outcome.value, "beans"),
        Some(vec!["200 g".to_string()])
    );
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|d| d.message.contains("menu")),
        "{:?}",
        outcome.diagnostics
    );
}

#[test]
fn a_menu_without_dated_sections_is_taken_whole_with_a_warning() {
    let dir = dir_with(&[
        ("plain.menu", "== Day 1 ==\n\n- @./stew{} \\\n- @bread{2}\n"),
        ("stew.cook", STEW),
    ]);

    let outcome = generate(
        &ctx(&dir),
        request_for(vec![on_days("plain.menu", Some("2026-10-06"), None)]),
    )
    .expect("generates");

    assert_eq!(
        quantities(&outcome.value, "bread"),
        Some(vec!["2".to_string()])
    );
    assert_eq!(
        quantities(&outcome.value, "beans"),
        Some(vec!["200 g".to_string()])
    );
    let warning = outcome
        .diagnostics
        .iter()
        .find(|d| d.message.contains("No section of this menu is dated"))
        .unwrap_or_else(|| panic!("expected a warning, got {:?}", outcome.diagnostics));
    assert_eq!(warning.severity, Severity::Warning);
}

#[test]
fn a_menu_with_no_day_in_range_adds_nothing_and_says_so() {
    let dir = dir_with(&[("week.menu", WEEK), ("stew.cook", STEW)]);

    let outcome = generate(
        &ctx(&dir),
        request_for(vec![on_days("week.menu", Some("2027-01-01"), None)]),
    )
    .expect("generates");

    assert!(outcome.value.is_empty(), "{:?}", outcome.value.items);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| d.message.contains("(from 2027-01-01)")),
        "{:?}",
        outcome.diagnostics
    );
}

/// A stored shopping list keeps a menu's meals as entries of their own, and
/// a menu used as a meal (`B` in `A`) is expanded from there. With `A` → `B`
/// → `C` → `A`, that expansion went on through `C` into `A`, whose recipes
/// were already on the list: the rice was counted twice. Expanded `within`
/// `A`, the chain starts at `A` and the reference back to it is refused.
#[test]
fn a_menu_expanded_within_another_does_not_count_it_again() {
    let dir = dir_with(&[
        ("Rice.cook", "Cook @rice{100%g}.\n"),
        ("Beans.cook", "Cook @beans{100%g}.\n"),
        ("Corn.cook", "Cook @corn{100%g}.\n"),
        (
            "A.menu",
            "== Day 1 ==\n\nLunch:\n- @./Rice{}\n- @./B.menu{}\n",
        ),
        (
            "B.menu",
            "== Day 1 ==\n\nLunch:\n- @./Beans{}\n- @./C.menu{}\n",
        ),
        (
            "C.menu",
            "== Day 1 ==\n\nLunch:\n- @./Corn{}\n- @./A.menu{}\n",
        ),
    ]);

    // What the list holds for `A`: its own recipe, and `B` as a meal.
    let totals = |within: Option<&str>| {
        let mut list = ShoppingIngredients::default();
        let mut diagnostics = Vec::new();
        for entry in ["Rice", "B.menu"] {
            diagnostics.extend(
                extract_ingredients(
                    &ctx(&dir),
                    &at_path(entry),
                    &ExtractOptions {
                        ignore_references: false,
                        included_references: None,
                        include_optional: false,
                        confined: true,
                        within,
                        reads: None,
                    },
                    &mut list,
                )
                .expect("extracts"),
            );
        }
        let items: Vec<(String, String)> = list
            .required
            .iter()
            .map(|(name, q)| {
                let q = q.iter().map(quantity_fmt).collect::<Vec<_>>().join(", ");
                (name.clone(), q)
            })
            .collect();
        (items, diagnostics)
    };

    let (alone, _) = totals(None);
    assert!(
        alone.contains(&("rice".to_string(), "200 g".to_string())),
        "without `within` the cycle counts A's rice twice: {alone:?}"
    );

    let (within, diagnostics) = totals(Some("A.menu"));
    for name in ["rice", "beans", "corn"] {
        assert!(
            within.contains(&(name.to_string(), "100 g".to_string())),
            "{name} must be counted once: {within:?}"
        );
    }
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("A.menu → B.menu → C.menu → A.menu")),
        "the cycle is named: {diagnostics:?}"
    );
}

#[test]
fn add_optional_references_scales_keeps_optional_and_warns_when_missing() {
    let dir = dir_with(&[
        (
            "Sauces/Aioli.cook",
            "Mix @garlic{1%clove} and @mayonnaise{50%g}.\n",
        ),
        ("Dinner.cook", "Serve @?./Sauces/Aioli{1}.\n"),
    ]);
    let mut list = ShoppingIngredients::default();
    let diagnostics = add_optional_references(
        &ctx(&dir),
        &[
            OptionalReference {
                path: "./Sauces/Aioli".to_string(),
                scale: 3.0,
            },
            OptionalReference {
                path: "./Sauces/Missing".to_string(),
                scale: 1.0,
            },
        ],
        2.0,
        Some("Dinner.cook"),
        true,
        None,
        &mut list,
    );

    assert!(list.required.is_empty());
    let optional: Vec<(String, String)> = list
        .optional
        .iter()
        .map(|(name, q)| {
            let q = q.iter().map(quantity_fmt).collect::<Vec<_>>().join(", ");
            (name.clone(), q)
        })
        .collect();
    assert!(
        optional.contains(&("garlic".to_string(), "6 clove".to_string())),
        "entry scale 2 * reference scale 3 = 6 cloves: {optional:?}"
    );
    assert!(
        optional.contains(&("mayonnaise".to_string(), "300 g".to_string())),
        "{optional:?}"
    );
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert!(
        diagnostics[0].message.contains("Sauces/Missing"),
        "{diagnostics:?}"
    );
}

/// Every recipe read counts, however it is reached: two menus sharing a
/// recipe read it twice.
#[test]
fn a_read_budget_counts_every_recipe_and_stops_at_its_limit() {
    let dir = dir_with(&[
        ("Rice.cook", "Cook @rice{100%g}.\n"),
        ("Left.menu", "- @./Rice{}\n"),
        ("Right.menu", "- @./Rice{}\n"),
        ("Top.menu", "- @./Left.menu{}\n- @./Right.menu{}\n"),
    ]);
    let run = |limit: usize| {
        let reads = ReadBudget::new(limit);
        let mut list = ShoppingIngredients::default();
        extract_ingredients(
            &ctx(&dir),
            &at_path("Top.menu"),
            &ExtractOptions {
                confined: true,
                reads: Some(&reads),
                ..Default::default()
            },
            &mut list,
        )
    };

    run(5).expect("the menu, its two menus and the recipe twice");
    let error = run(4).expect_err("one read short");
    assert!(
        matches!(error, CoreError::TooManyRecipes { limit: 4 }),
        "{error:?}"
    );
}

/// A confined list reads recipes and menus only; a file of another kind
/// answers as a missing recipe does.
#[test]
fn a_confined_list_reads_only_recipe_files() {
    let dir = dir_with(&[
        ("notes.txt", "Mix @marker{1}.\n"),
        ("Soup.COOK", "Boil @water{1%l}.\n"),
        (".base/Stock.cook", "Simmer @bones{1%kg}.\n"),
        ("Stew.cook", "Add @./.base/Stock{}.\n"),
    ]);
    let read = |name: &str| {
        let mut list = ShoppingIngredients::default();
        extract_ingredients(
            &ctx(&dir),
            &at_path(name),
            &ExtractOptions {
                confined: true,
                ..Default::default()
            },
            &mut list,
        )
        .map(|_| {
            list.required
                .iter()
                .map(|(n, _)| n.clone())
                .collect::<Vec<_>>()
        })
    };

    assert!(matches!(
        read("notes.txt"),
        Err(CoreError::RecipeNotFound { .. })
    ));
    assert_eq!(read("Soup.COOK").unwrap(), ["water"]);
    // A recipe may keep what it builds on in a hidden folder.
    assert_eq!(read("Stew.cook").unwrap(), ["bones"]);
}

/// A request names optional references itself, so hidden ones are left out.
#[test]
fn a_confined_optional_reference_does_not_reach_hidden_files() {
    let dir = dir_with(&[(".base/Stock.cook", "Simmer @bones{1%kg}.\n")]);
    let mut list = ShoppingIngredients::default();
    let diagnostics = add_optional_references(
        &ctx(&dir),
        &[OptionalReference {
            path: "./.base/Stock".to_string(),
            scale: 1.0,
        }],
        1.0,
        None,
        true,
        None,
        &mut list,
    );
    assert!(list.optional.is_empty());
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
}

/// An amount no recipe would write is not parsed; the ingredient stays.
#[test]
fn an_oversized_selection_amount_is_left_out() {
    let mut list = ShoppingIngredients::default();
    let diagnostics = add_optional_selections(
        &mut list,
        &[OptionalSelection {
            name: "chives".to_string(),
            quantity: Some("1".repeat(201)),
        }],
    );
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    let optional: Vec<_> = list.optional.iter().collect();
    assert_eq!(optional.len(), 1);
    assert!(optional[0].1.is_empty());
}
