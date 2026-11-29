//! Tag pages: every recipe and menu carrying a tag, whatever its folder.
//!
//! A folder gives a recipe one place; its `tags` give it as many as it has.
//! `/tags` lists the tags of the collection and `/tag/<slug>` the recipes
//! under one, and `cook build web` writes the same pages as `tags.html` and
//! `tag/<slug>.html`.

use crate::web::builders::{natural_cmp, prune_outside, prune_subtree, recipe_item};
use crate::web::language::FeatureFlags;
use crate::web::templates::{
    RecipeItem, TagCollection, TagLetter, TagSummary, TagTemplate, TagsTemplate, Tr,
};
use crate::web::viewer::Viewer;
use anyhow::Result;
use camino::Utf8Path;
use std::collections::{BTreeMap, HashSet};
use unic_langid::LanguageIdentifier;
use unicode_normalization::UnicodeNormalization;

/// The name of a tag in URLs and in the static site's file names.
///
/// Lowercase and trimmed, so `Dinner` and `dinner ` are one tag. Characters a
/// single path segment or a Windows file name cannot hold become `-`, and so
/// does a leading `.`, which would make `.` or `..` a tag page. Spellings that
/// share a slug are grouped as one tag on the server and the static site
/// alike, so the two always agree on which page a recipe is listed on.
pub fn tag_slug(tag: &str) -> String {
    let slug: String = tag
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*' | '#' | '%' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .collect();
    let slug = match slug.strip_prefix('.') {
        Some(rest) => format!("-{rest}"),
        None => slug,
    };
    // Windows drops trailing dots and spaces from a file name.
    slug.trim_end_matches(['.', ' ']).to_string()
}

/// One tag and the recipes and menus carrying it.
pub struct TagGroup {
    pub slug: String,
    /// The spelling most recipes use; the first in sort order on a tie.
    pub name: String,
    /// Sorted by name, then folder.
    pub items: Vec<RecipeItem>,
}

/// Every tag under `base_path`, sorted by name.
///
/// `static_mode` and `exclude` prune the tree the way the folder listings do:
/// the server leaves out whatever resolves outside the collection, and a
/// static build leaves out its own output directory.
pub fn collect_tags(
    base_path: &Utf8Path,
    url_prefix: &str,
    static_mode: bool,
    exclude: Option<&Utf8Path>,
) -> Result<Vec<TagGroup>> {
    let mut tree = cooklang_find::build_tree(base_path)
        .map_err(|e| anyhow::anyhow!("Failed to build recipe tree: {e}"))?;
    if let Some(dir) = exclude {
        prune_subtree(&mut tree, dir);
    }
    if !static_mode {
        prune_outside(&mut tree, base_path);
    }
    Ok(group_by_tag(&tree, base_path, url_prefix))
}

/// [`collect_tags`] on a tree that is already pruned.
pub fn group_by_tag(
    tree: &cooklang_find::RecipeTree,
    base_path: &Utf8Path,
    url_prefix: &str,
) -> Vec<TagGroup> {
    let mut found: BTreeMap<String, Found> = BTreeMap::new();
    collect(tree, base_path, url_prefix, "", &mut found);

    let mut groups: Vec<TagGroup> = found
        .into_iter()
        .map(|(slug, found)| {
            let name = found
                .spellings
                .into_iter()
                // Most used first; the BTreeMap order breaks ties.
                .fold(None::<(String, usize)>, |best, (spelling, n)| match best {
                    Some((_, best_n)) if best_n >= n => best,
                    _ => Some((spelling, n)),
                })
                .map(|(spelling, _)| spelling)
                .unwrap_or_else(|| slug.clone());
            let mut items = found.items;
            items.sort_by(|a, b| {
                natural_cmp(&a.name, &b.name).then_with(|| a.folder.cmp(&b.folder))
            });
            TagGroup { slug, name, items }
        })
        .collect();
    groups.sort_by(|a, b| natural_cmp(&a.name, &b.name));
    groups
}

#[derive(Default)]
struct Found {
    spellings: BTreeMap<String, usize>,
    items: Vec<RecipeItem>,
}

fn collect(
    tree: &cooklang_find::RecipeTree,
    base_path: &Utf8Path,
    url_prefix: &str,
    folder: &str,
    found: &mut BTreeMap<String, Found>,
) {
    for (name, child) in &tree.children {
        if !child.children.is_empty() {
            let sub = if folder.is_empty() {
                name.to_string()
            } else {
                format!("{folder}/{name}")
            };
            collect(child, base_path, url_prefix, &sub, found);
            continue;
        }
        let Some(recipe) = child.recipe.as_ref() else {
            continue;
        };
        // The URL uses the file stem, not the tree key (which may be a title).
        let stem = recipe
            .file_name()
            .map(|f| {
                f.trim_end_matches(".cook")
                    .trim_end_matches(".menu")
                    .to_string()
            })
            .unwrap_or_else(|| name.to_string());
        let path = if folder.is_empty() {
            stem
        } else {
            format!("{folder}/{stem}")
        };
        let mut item = recipe_item(base_path, url_prefix, name, path, recipe);
        item.folder = (!folder.is_empty()).then(|| folder.to_string());

        // `tags: [Dinner, dinner]` lists the recipe once.
        let mut seen = HashSet::new();
        for tag in &item.tags {
            let slug = tag_slug(tag);
            if slug.is_empty() || !seen.insert(slug.clone()) {
                continue;
            }
            let entry = found.entry(slug).or_default();
            *entry.spellings.entry(tag.trim().to_string()).or_default() += 1;
            entry.items.push(item.clone());
        }
    }
}

/// What the tag pages share with every other page.
pub struct TagsBuildInput<'a> {
    pub url_prefix: &'a str,
    pub lang: LanguageIdentifier,
    pub static_mode: bool,
    pub repo_url: Option<String>,
    pub features: FeatureFlags,
    pub viewer: Viewer,
}

/// How many tags `/tags` shows as cards, most used first.
const POPULAR: usize = 6;
/// How many pictures a tag's cover holds.
const COVER: usize = 4;
/// How many recipe names a tag's card lists.
const CARD_RECIPES: usize = 3;

/// The `/tags` page: the most used tags as cards, like collections, then,
/// when there are more, every tag A–Z, or most used first.
pub fn build_tags_template(input: TagsBuildInput<'_>, groups: &[TagGroup]) -> TagsTemplate {
    let mut by_count: Vec<&TagGroup> = groups.iter().collect();
    // `groups` is in name order, and the sort is stable.
    by_count.sort_by_key(|group| std::cmp::Reverse(group.items.len()));

    let popular = by_count
        .iter()
        .take(POPULAR)
        .map(|group| TagCollection {
            name: group.name.clone(),
            slug: group.slug.clone(),
            count: group.items.len(),
            pictures: pictures(&group.items),
            recipes: group
                .items
                .iter()
                .take(CARD_RECIPES)
                .map(|item| item.name.clone())
                .collect(),
            more: group.items.len().saturating_sub(CARD_RECIPES),
        })
        .collect();

    let (letters, by_count) = if groups.len() > POPULAR {
        (
            by_letter(groups),
            by_count.into_iter().map(summary).collect(),
        )
    } else {
        (Vec::new(), Vec::new())
    };

    TagsTemplate {
        active: "recipes".to_string(),
        count: groups.len(),
        popular,
        letters,
        by_count,
        tr: Tr::new(input.lang),
        prefix: input.url_prefix.to_string(),
        static_mode: input.static_mode,
        repo_url: input.repo_url,
        features: input.features,
        viewer: input.viewer,
    }
}

/// The `/tag/<slug>` page of the tag `requested` names, or its empty page
/// when no recipe carries it.
pub fn build_tag_template(
    input: TagsBuildInput<'_>,
    requested: &str,
    groups: &[TagGroup],
) -> TagTemplate {
    let slug = tag_slug(requested);
    let group = groups.iter().find(|group| group.slug == slug);
    let (name, items, pictures, related) = match group {
        Some(group) => {
            let items: Vec<RecipeItem> = group
                .items
                .iter()
                .cloned()
                .map(|mut item| {
                    // The page's own tag first, so a card always shows it.
                    item.tags.sort_by_key(|tag| tag_slug(tag) != group.slug);
                    item
                })
                .collect();
            (
                group.name.clone(),
                items,
                pictures(&group.items),
                related(group, groups),
            )
        }
        None => (requested.to_string(), Vec::new(), Vec::new(), Vec::new()),
    };
    TagTemplate {
        active: "recipes".to_string(),
        name,
        slug,
        count: items.len(),
        items,
        pictures,
        related,
        tr: Tr::new(input.lang),
        prefix: input.url_prefix.to_string(),
        static_mode: input.static_mode,
        repo_url: input.repo_url,
        features: input.features,
        viewer: input.viewer,
    }
}

fn summary(group: &TagGroup) -> TagSummary {
    TagSummary {
        name: group.name.clone(),
        slug: group.slug.clone(),
        count: group.items.len(),
    }
}

/// The first pictures of `items`, each once.
fn pictures(items: &[RecipeItem]) -> Vec<String> {
    let mut seen = HashSet::new();
    items
        .iter()
        .filter_map(|item| item.image_path.as_ref())
        .filter(|picture| seen.insert(*picture))
        .take(COVER)
        .cloned()
        .collect()
}

/// The other tags carried by the recipes of `group`, with how many of them
/// carry each: most shared first, then by name.
fn related(group: &TagGroup, groups: &[TagGroup]) -> Vec<TagSummary> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for item in &group.items {
        let mut seen = HashSet::new();
        for tag in &item.tags {
            let slug = tag_slug(tag);
            if slug.is_empty() || slug == group.slug || !seen.insert(slug.clone()) {
                continue;
            }
            *counts.entry(slug).or_default() += 1;
        }
    }
    // `groups` is in name order: keep it among tags shared as often.
    let mut related: Vec<TagSummary> = groups
        .iter()
        .filter_map(|other| {
            counts.get(&other.slug).map(|&count| TagSummary {
                name: other.name.clone(),
                slug: other.slug.clone(),
                count,
            })
        })
        .collect();
    related.sort_by_key(|tag| std::cmp::Reverse(tag.count));
    related
}

/// The first letter of a tag in the A–Z list: uppercase and without its
/// accents, so `Été` is listed under `E`. A tag that does not start with a
/// letter is listed under `#`.
pub fn tag_letter(name: &str) -> String {
    match name.trim().chars().next() {
        Some(first) if first.is_alphabetic() => {
            let base = std::iter::once(first).nfd().next().unwrap_or(first);
            base.to_uppercase().collect()
        }
        _ => "#".to_string(),
    }
}

/// `groups`, in name order, under their first letters, `#` last.
fn by_letter(groups: &[TagGroup]) -> Vec<TagLetter> {
    let mut letters: Vec<TagLetter> = Vec::new();
    for group in groups {
        let letter = tag_letter(&group.name);
        match letters.iter_mut().find(|l| l.letter == letter) {
            Some(l) => l.tags.push(summary(group)),
            None => letters.push(TagLetter {
                letter,
                tags: vec![summary(group)],
            }),
        }
    }
    letters.sort_by(|a, b| {
        (a.letter == "#")
            .cmp(&(b.letter == "#"))
            .then_with(|| natural_cmp(&a.letter, &b.letter))
    });
    letters
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slug_is_the_lowercase_trimmed_tag() {
        assert_eq!(tag_slug("Dinner"), "dinner");
        assert_eq!(tag_slug("  Comfort Food "), "comfort food");
        assert_eq!(tag_slug("Crème"), "crème");
    }

    #[test]
    fn a_slug_is_one_safe_path_segment() {
        assert_eq!(tag_slug("meal/dinner"), "meal-dinner");
        assert_eq!(tag_slug(r"a\b:c?d*e"), "a-b-c-d-e");
        assert_eq!(tag_slug("50%"), "50-");
        assert_eq!(tag_slug(".."), "-");
        assert_eq!(tag_slug(".hidden"), "-hidden");
        assert_eq!(tag_slug("etc."), "etc");
    }

    fn tree_of(files: &[(&str, &str)]) -> (tempfile::TempDir, Vec<TagGroup>) {
        let dir = tempfile::TempDir::new().unwrap();
        let base = Utf8Path::from_path(dir.path()).unwrap().to_path_buf();
        for (file, tags) in files {
            let path = base.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, format!("---\ntags: {tags}\n---\nMix @flour{{1}}.\n")).unwrap();
        }
        let groups = collect_tags(&base, "", false, None).unwrap();
        (dir, groups)
    }

    fn names(groups: &[TagGroup]) -> Vec<(&str, Vec<&str>)> {
        groups
            .iter()
            .map(|group| {
                (
                    group.name.as_str(),
                    group.items.iter().map(|item| item.path.as_str()).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn recipes_are_grouped_across_folders_by_tag() {
        let (_dir, groups) = tree_of(&[
            ("Soup.cook", "[dinner, quick]"),
            ("Mains/Stew.cook", "[dinner]"),
            ("Mains/Pasta/Carbonara.cook", "[pasta, dinner]"),
        ]);
        assert_eq!(
            names(&groups),
            [
                (
                    "dinner",
                    vec!["Mains/Pasta/Carbonara", "Soup", "Mains/Stew"]
                ),
                ("pasta", vec!["Mains/Pasta/Carbonara"]),
                ("quick", vec!["Soup"]),
            ]
        );
        let folders: Vec<_> = groups[0]
            .items
            .iter()
            .map(|item| item.folder.as_deref())
            .collect();
        assert_eq!(folders, [Some("Mains/Pasta"), None, Some("Mains")]);
    }

    #[test]
    fn spellings_of_one_tag_are_one_group_named_by_the_most_used() {
        let (_dir, groups) = tree_of(&[
            ("A.cook", "[Dinner]"),
            ("B.cook", "[dinner]"),
            ("C.cook", "[dinner, DINNER]"),
        ]);
        assert_eq!(names(&groups), [("dinner", vec!["A", "B", "C"])]);
        assert_eq!(groups[0].slug, "dinner");
    }

    #[test]
    fn menus_are_grouped_and_untagged_recipes_are_not() {
        let (dir, _) = tree_of(&[("Week.menu", "[plan]")]);
        let base = Utf8Path::from_path(dir.path()).unwrap();
        std::fs::write(base.join("Plain.cook"), "Mix @flour{1}.\n").unwrap();
        let groups = collect_tags(base, "", false, None).unwrap();
        assert_eq!(names(&groups), [("plan", vec!["Week"])]);
        assert!(groups[0].items[0].is_menu);
    }

    fn input() -> TagsBuildInput<'static> {
        TagsBuildInput {
            url_prefix: "",
            lang: "en-US".parse().unwrap(),
            static_mode: false,
            repo_url: None,
            features: FeatureFlags::default(),
            viewer: Viewer::default(),
        }
    }

    fn summaries(tags: &[TagSummary]) -> Vec<(&str, usize)> {
        tags.iter()
            .map(|tag| (tag.name.as_str(), tag.count))
            .collect()
    }

    #[test]
    fn a_tag_is_listed_under_its_letter_without_accents() {
        assert_eq!(tag_letter("Été"), "E");
        assert_eq!(tag_letter("crème"), "C");
        assert_eq!(tag_letter("  ñoquis"), "N");
        assert_eq!(tag_letter("δείπνο"), "Δ");
        assert_eq!(tag_letter("1-pot"), "#");
        assert_eq!(tag_letter("🎉 party"), "#");
    }

    #[test]
    fn the_letters_keep_name_order_with_others_last() {
        let (_dir, groups) = tree_of(&[
            ("A.cook", "[été, 30 minutes, entrée, cake]"),
            ("B.cook", "[Easy]"),
        ]);
        let letters = by_letter(&groups);
        let letters: Vec<(&str, Vec<&str>)> = letters
            .iter()
            .map(|letter| {
                (
                    letter.letter.as_str(),
                    letter.tags.iter().map(|tag| tag.name.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            letters,
            [
                ("C", vec!["cake"]),
                ("E", vec!["Easy", "entrée", "été"]),
                ("#", vec!["30 minutes"]),
            ]
        );
    }

    #[test]
    fn a_tag_page_offers_the_other_tags_of_its_recipes_most_shared_first() {
        let (_dir, groups) = tree_of(&[
            ("A.cook", "[dinner, quick, pasta]"),
            ("B.cook", "[dinner, Quick, Quick]"),
            ("C.cook", "[dinner, soup]"),
            ("D.cook", "[lunch, quick]"),
        ]);
        let page = build_tag_template(input(), "Dinner", &groups);
        assert_eq!(page.slug, "dinner");
        assert_eq!(page.count, 3);
        assert_eq!(
            summaries(&page.related),
            [("quick", 2), ("pasta", 1), ("soup", 1)]
        );
        // The page's own tag comes first on every card.
        let firsts: Vec<_> = page
            .items
            .iter()
            .map(|item| item.tags[0].as_str())
            .collect();
        assert_eq!(firsts, ["dinner", "dinner", "dinner"]);
    }

    #[test]
    fn a_tag_page_of_an_unknown_tag_is_empty() {
        let (_dir, groups) = tree_of(&[("A.cook", "[dinner]")]);
        let page = build_tag_template(input(), "Brunch", &groups);
        assert_eq!(page.name, "Brunch");
        assert_eq!(page.count, 0);
        assert!(page.related.is_empty() && page.pictures.is_empty());
    }

    #[test]
    fn the_index_shows_the_most_used_tags_as_cards_and_every_tag_below() {
        let mut files = vec![
            ("A.cook", "[dinner, quick]"),
            ("B.cook", "[dinner, quick]"),
            ("C.cook", "[dinner, soup]"),
            ("D.cook", "[lunch]"),
            ("E.cook", "[brunch]"),
        ];
        let (_dir, groups) = tree_of(&files);
        let page = build_tags_template(input(), &groups);
        // Five tags fit as cards: no list below them.
        assert_eq!(page.count, 5);
        assert_eq!(page.popular.len(), 5);
        assert!(page.letters.is_empty() && page.by_count.is_empty());
        let dinner = &page.popular[0];
        assert_eq!((dinner.name.as_str(), dinner.count), ("dinner", 3));
        assert_eq!(dinner.recipes, ["A", "B", "C"]);
        assert_eq!(dinner.more, 0);

        files.extend([("F.cook", "[cake, tea]"), ("G.cook", "[dinner, Zest]")]);
        let (_dir, groups) = tree_of(&files);
        let page = build_tags_template(input(), &groups);
        assert_eq!(page.count, 8);
        let popular: Vec<_> = page
            .popular
            .iter()
            .map(|tag| (tag.name.as_str(), tag.count))
            .collect();
        assert_eq!(
            popular,
            [
                ("dinner", 4),
                ("quick", 2),
                ("brunch", 1),
                ("cake", 1),
                ("lunch", 1),
                ("soup", 1)
            ]
        );
        assert_eq!(page.popular[0].recipes, ["A", "B", "C"]);
        assert_eq!(page.popular[0].more, 1);
        assert_eq!(page.by_count.len(), 8);
        assert_eq!(page.by_count[0].name, "dinner");
        let letters: Vec<_> = page.letters.iter().map(|l| l.letter.as_str()).collect();
        assert_eq!(letters, ["B", "C", "D", "L", "Q", "S", "T", "Z"]);
    }

    #[test]
    fn a_cover_takes_the_first_four_pictures() {
        let (dir, _) = tree_of(&[
            ("A.cook", "[dinner]"),
            ("B.cook", "[dinner]"),
            ("C.cook", "[dinner]"),
            ("D.cook", "[dinner]"),
            ("E.cook", "[dinner]"),
            ("F.cook", "[dinner]"),
        ]);
        let base = Utf8Path::from_path(dir.path()).unwrap();
        for name in ["B", "C", "D", "E", "F"] {
            std::fs::write(base.join(format!("{name}.jpg")), b"jpg").unwrap();
        }
        let groups = collect_tags(base, "", false, None).unwrap();
        let page = build_tag_template(input(), "dinner", &groups);
        assert_eq!(
            page.pictures,
            [
                "/api/static/B.jpg",
                "/api/static/C.jpg",
                "/api/static/D.jpg",
                "/api/static/E.jpg"
            ]
        );
        let index = build_tags_template(input(), &groups);
        assert_eq!(index.popular[0].pictures, page.pictures);
    }
}
