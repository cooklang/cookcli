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

pub mod menu;
pub mod recipe_info;

// The formatters and the parser now live in `cookcli-core`. Re-exported here
// so the rest of the CLI keeps reaching them as `crate::util::format::..` and
// `crate::util::PARSER`. Core is the single definition of `PARSER`; the copy
// that used to live here was byte-for-byte the same parser configuration.
pub use cookcli_core::format;
pub use cookcli_core::parser::PARSER;

use anyhow::{Context as _, Result};
use camino::{Utf8Path, Utf8PathBuf};
use cooklang::Recipe;
use cooklang_find::RecipeEntry;
use std::sync::Arc;
use tracing::warn;

/// Parse a Recipe from a RecipeEntry with the given scaling factor
pub fn parse_recipe_from_entry(entry: &RecipeEntry, scaling_factor: f64) -> Result<Arc<Recipe>> {
    let mut recipe = parse_unscaled_recipe_from_entry(entry)?;
    recipe.scale(scaling_factor, PARSER.converter());
    Ok(Arc::new(recipe))
}

/// Parse a Recipe from a RecipeEntry without scaling it, for callers that
/// work out the factor from the recipe itself (its `servings`) first.
pub fn parse_unscaled_recipe_from_entry(entry: &RecipeEntry) -> Result<Recipe> {
    let content = entry.content().context("Failed to read recipe content")?;
    let (content, parsed) = cookcli_core::parser::parse_file(&content);

    // Log any warnings
    if parsed.report().has_warnings() {
        let recipe_name = entry.name().as_deref().unwrap_or("unknown");
        for warning in parsed.report().warnings() {
            warn!("Recipe '{}': {}", recipe_name, warning);
        }
    }

    let recipe_path = entry
        .path()
        .map(|p| p.to_string())
        .unwrap_or_else(|| "unknown".to_string());

    // Check for parsing errors and format them with line context
    if parsed.report().has_errors() {
        let mut error_output = Vec::new();
        parsed
            .report()
            .write(&recipe_path, content, false, &mut error_output)
            .ok();
        let error_details = String::from_utf8_lossy(&error_output);
        return Err(anyhow::anyhow!(
            "Failed to parse recipe '{}'\n{}",
            recipe_path,
            error_details
        ));
    }

    let (recipe, _warnings) = parsed.into_result().expect("already checked for errors");
    Ok(recipe)
}

pub fn write_to_output<F>(output: Option<&Utf8Path>, f: F) -> Result<()>
where
    F: FnOnce(&mut dyn std::io::Write) -> Result<()>,
{
    use std::io::Write;
    if let Some(path) = output {
        // Render fully before touching the file: a formatter that fails
        // halfway (e.g. an unwritable cooklang quantity, #722) must not
        // leave a truncated file behind.
        let mut buf = Vec::new();
        {
            let mut stream = anstream::StripStream::new(&mut buf);
            f(&mut stream)?;
            stream.flush()?;
        }
        std::fs::write(path, &buf).context("Failed to write output file")?;
    } else {
        let mut stream = anstream::stdout().lock();
        f(&mut stream)?;
        stream.flush()?;
    }
    Ok(())
}

/// Present a `cookcli-core` error in the CLI's own wording.
///
/// Core renders errors as a single lowercase line, by library convention, and
/// keeps its long-form parse report in a field. Capitalising for the terminal
/// is this boundary's job, so every message the user sees reads the same way —
/// and it happens in one place, because every command that reads recipes
/// surfaces the same handful of errors.
///
/// Anything not named here converts as-is. That keeps `source` attached so
/// anyhow prints the underlying cause, at the cost of a lowercase first line.
pub fn cli_error(error: cookcli_core::CoreError) -> anyhow::Error {
    use cookcli_core::CoreError;
    match error {
        CoreError::Parse { name, rendered, .. } => {
            anyhow::anyhow!("Failed to parse recipe '{name}'\n{rendered}")
        }
        CoreError::RecipeNotFound { name } => anyhow::anyhow!("Recipe not found: {name}"),
        // Named here only for the wording `cook pantry` has always used. The
        // variant carries no source, so nothing is lost by converting it to a
        // message.
        CoreError::MissingConfig { kind } => anyhow::anyhow!("No {kind} configuration found"),
        // `cook pantry add/remove/update` refusing a change. Core words these
        // lowercase like every other `CoreError`, and already names the item
        // and section, so the only thing left is the capital letter.
        CoreError::PantryEdit { message } => anyhow::anyhow!("{}", sentence_case(&message)),
        // Named here only for the capital letter: the variant carries no
        // source, so nothing is lost by converting it to a message. `cook
        // doctor validate` is what makes this reachable — a missing or
        // mistyped `--base-path` fails before the walk starts.
        CoreError::Search { base_dir, message } => {
            anyhow::anyhow!("Cannot search '{base_dir}': {message}")
        }
        // Attach the wording to the underlying `io::Error` rather than to the
        // `CoreError`, so the chain reads `Failed to read 'x' / Caused by:
        // Permission denied` instead of repeating core's own line between the
        // two.
        //
        // Deliberately does not say *what* was being read: `CoreError::Io`
        // carries a path and no notion of the kind of file, and the commands
        // that surface it read aisle and pantry configuration as well as
        // recipes. Naming a `config/pantry.conf` a recipe would send the user
        // looking in the wrong place.
        CoreError::Io { path, source } => {
            anyhow::Error::new(source).context(format!("Failed to read '{path}'"))
        }
        other => other.into(),
    }
}

/// Capitalise the first character, leaving the rest alone.
///
/// `char`-wise rather than byte-wise, so a message opening with a non-ASCII
/// letter is not cut in half.
fn sentence_case(message: &str) -> String {
    let mut chars = message.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Split `name:factor` into its parts.
///
/// The one definition lives in `cookcli-core`; this wrapper keeps the CLI's
/// remaining call sites (`report`, `shopping_list`) reading the same way until
/// they move over too.
pub fn split_recipe_name_and_scaling_factor(query: &str) -> Option<(&str, f64)> {
    cookcli_core::recipe::split_name_and_scale(query)
}

/// Resolves a path to an absolute path. If the input path is already absolute,
/// it is returned as is. Otherwise, it is resolved relative to the current working directory.
/// The path is normalized to remove any `.` or `..` components.
pub fn resolve_to_absolute_path(path: &Utf8Path) -> anyhow::Result<Utf8PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| {
                tracing::error!("Failed to get current directory: {:?}", e);
                anyhow::anyhow!("Failed to get current directory")
            })?
            .join(path)
            .try_into()
            .map_err(|e| {
                tracing::error!("Failed to convert path to UTF-8: {:?}", e);
                anyhow::anyhow!("Failed to convert path to UTF-8")
            })?
    };

    // Normalize the path by resolving all components
    let canonical = std::fs::canonicalize(&absolute)
        .with_context(|| format!("Base path not found: {absolute}"))?;

    // On Windows that is a `\\?\` path, and `glob`, which every
    // `cooklang_find` walk uses, finds nothing under one other than
    // `\\?\C:\…`: a collection on a mapped network drive or share
    // (`\\?\UNC\…`) listed and searched as empty (#783). Drop the prefix
    // where Windows allows it, and keep the path as given where it cannot
    // be spelled without one (`\\?\Volume{…}\…`).
    let resolved = dunce::simplified(&canonical);
    let resolved = if has_verbatim_prefix(resolved) {
        std::path::absolute(&absolute)?
    } else {
        resolved.to_path_buf()
    };
    resolved.try_into().map_err(|e| {
        tracing::error!("Failed to convert canonicalized path to UTF-8: {:?}", e);
        anyhow::anyhow!("Failed to convert canonicalized path to UTF-8")
    })
}

/// Whether `path` starts with a `\\?\` prefix other than `\\?\C:\`.
fn has_verbatim_prefix(path: &std::path::Path) -> bool {
    use std::path::{Component, Prefix};
    match path.components().next() {
        Some(Component::Prefix(prefix)) => {
            prefix.kind().is_verbatim() && !matches!(prefix.kind(), Prefix::VerbatimDisk(_))
        }
        _ => false,
    }
}

/// Whether a request-supplied path, joined to a directory, stays inside it.
///
/// Re-exported from `cookcli-core`, which is where the single definition lives
/// now that `find::resolve_reference` has to apply the same rule to a recipe
/// reference before looking it up.
pub use cookcli_core::find::is_safe_relative_path;

/// Percent-encode each `/`-separated path segment, preserving the separators,
/// so a recipe path can go into a URL or a `Location` header as it is.
pub fn encode_url_path(relpath: &str) -> String {
    relpath
        .split('/')
        .map(|seg| urlencoding::encode(seg).into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Resolve a recipe name or path to a file, in CLI wording.
///
/// The lookup itself lives in `cookcli-core`; this wrapper only translates the
/// error, so the remaining CLI call sites read the same way as before.
pub fn get_recipe(base_path: &Utf8Path, name: &str) -> Result<RecipeEntry> {
    cookcli_core::find::get_recipe(base_path, name).map_err(cli_error)
}

/// `path` canonicalized, or, when it does not exist yet, its nearest existing
/// ancestor canonicalized with the rest appended.
///
/// Nothing is below a folder that is missing, so the nearest existing one is
/// found by bisection.
pub fn canonical_or_nearest(path: &Utf8Path) -> Utf8PathBuf {
    if let Ok(canonical) = path.canonicalize_utf8() {
        return canonical;
    }

    // `path` and the folders above it, deepest first.
    let mut chain = vec![path];
    let mut current = path;
    while let (Some(parent), Some(_)) = (current.parent(), current.file_name()) {
        chain.push(parent);
        current = parent;
    }

    let nearest = chain.partition_point(|dir| match dir.canonicalize() {
        Ok(_) => false,
        // Windows can refuse to open a folder that exists and still open what
        // is inside it, so there a refusal does not mean it is missing.
        Err(e) => !(cfg!(windows) && e.kind() == std::io::ErrorKind::PermissionDenied),
    });
    chain[nearest..]
        .iter()
        .find_map(|dir| {
            let canonical = dir.canonicalize_utf8().ok()?;
            Some(canonical.join(path.strip_prefix(dir).ok()?))
        })
        .unwrap_or_else(|| path.to_path_buf())
}

/// Whether `path` stays inside `base` once links are followed. `path` need
/// not exist: its nearest existing ancestor is canonicalized and the rest
/// appended, so `Link/New.cook` through a `Link -> /outside` symlink counts
/// as outside, as does a `Linked.cook -> /outside` file.
///
/// `is_safe_relative_path` is lexical, so a request for `Link/Secret.cook`
/// passes it; without this the raw, save and delete endpoints, the editor and
/// the picture and `/api/static` routes then reached the file the link
/// pointed to (#698). A link that stays in the directory still resolves.
pub fn inside_collection(base: &Utf8Path, path: &Utf8Path) -> bool {
    let base = canonical_or_nearest(base);
    canonical_or_nearest(path).starts_with(&base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_spaces_per_segment_preserving_slashes() {
        assert_eq!(
            encode_url_path("recipe/Root Vegetables/Mash Up.html"),
            "recipe/Root%20Vegetables/Mash%20Up.html"
        );
    }

    /// Core hands over a lowercase line; this is the only thing the terminal
    /// needs done to it, and it must not corrupt a message that opens with a
    /// multi-byte character or have anything to trip over in an empty one.
    #[test]
    fn sentence_case_capitalises_only_the_first_character() {
        assert_eq!(
            sentence_case("item 'flour' not found in section 'pantry'"),
            "Item 'flour' not found in section 'pantry'"
        );
        assert_eq!(sentence_case("äpple is gone"), "Äpple is gone");
        assert_eq!(sentence_case("'quoted' first"), "'quoted' first");
        assert_eq!(sentence_case(""), "");
    }

    #[test]
    fn splits_recipe_with_numeric_scaling_factor() {
        assert_eq!(
            split_recipe_name_and_scaling_factor("recipe.cook:2"),
            Some(("recipe.cook", 2.0))
        );
    }

    #[test]
    fn splits_recipe_with_decimal_scaling_factor() {
        assert_eq!(
            split_recipe_name_and_scaling_factor("recipe.cook:1.5"),
            Some(("recipe.cook", 1.5))
        );
    }

    #[test]
    fn returns_none_when_no_colon() {
        assert_eq!(split_recipe_name_and_scaling_factor("recipe.cook"), None);
    }

    #[test]
    fn returns_none_for_windows_absolute_path() {
        // Regression for https://github.com/cooklang/cookcli/issues/335
        assert_eq!(
            split_recipe_name_and_scaling_factor(r"C:\test\recipe.cook"),
            None
        );
    }

    #[test]
    fn returns_none_when_right_side_is_not_numeric() {
        assert_eq!(
            split_recipe_name_and_scaling_factor("recipe.cook:abc"),
            None
        );
    }

    /// What `canonical_or_nearest` has to answer, asking about one folder after
    /// the other.
    fn nearest_one_by_one(path: &Utf8Path) -> Utf8PathBuf {
        let mut missing = Vec::new();
        let mut current = path;
        loop {
            if let Ok(canonical) = current.canonicalize_utf8() {
                return missing
                    .iter()
                    .rev()
                    .fold(canonical, |acc: Utf8PathBuf, part| acc.join(part));
            }
            match (current.parent(), current.file_name()) {
                (Some(parent), Some(name)) => {
                    missing.push(name);
                    current = parent;
                }
                _ => return path.to_path_buf(),
            }
        }
    }

    #[test]
    fn nearest_existing_folder_is_found_at_any_depth() {
        let dir = tempfile::tempdir().unwrap();
        let base = Utf8Path::from_path(dir.path()).unwrap();
        std::fs::create_dir_all(base.join("a/b/c")).unwrap();

        for existing in ["", "a", "a/b", "a/b/c"] {
            for missing in 0..12 {
                let path = base.join(existing).join("x/".repeat(missing));
                let nearest = canonical_or_nearest(&path);
                assert_eq!(nearest, nearest_one_by_one(&path), "{path}");
                assert!(inside_collection(base, &path), "{path}");
            }
        }

        let nowhere = Utf8Path::new("no-such-folder/x/y");
        assert_eq!(canonical_or_nearest(nowhere), nowhere);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_is_followed_however_much_is_missing_below_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = Utf8Path::from_path(dir.path()).unwrap();
        let base = root.join("recipes");
        std::fs::create_dir_all(base.join("Mains")).unwrap();
        std::fs::create_dir_all(root.join("outside/Deep")).unwrap();
        std::os::unix::fs::symlink(root.join("outside"), base.join("Mains/Link")).unwrap();

        for linked in ["Mains/Link", "Mains/Link/Deep", "Mains/./Link//Deep"] {
            for missing in (0..12).chain([5_000]) {
                let path = base.join(linked).join("x/".repeat(missing));
                assert!(!inside_collection(&base, &path), "{linked}, {missing}");
            }
        }
    }

    /// The limit is far above what the check takes, so a slow machine does not
    /// fail it.
    #[test]
    fn a_very_deep_path_is_checked_quickly() {
        let dir = tempfile::tempdir().unwrap();
        let base = Utf8Path::from_path(dir.path()).unwrap();
        let deep = "a/".repeat(500_000);

        let start = std::time::Instant::now();
        let nearest = canonical_or_nearest(&base.join(&deep));
        let took = start.elapsed();

        // Not `assert_eq!`: it would print both megabyte-long paths.
        assert!(nearest == base.canonicalize_utf8().unwrap().join(&deep));
        assert!(took < std::time::Duration::from_secs(10), "took {took:?}");
    }

    /// A collection with a recipe one folder down, as in #783.
    #[cfg(windows)]
    fn collection() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("French")).unwrap();
        std::fs::write(dir.path().join("French").join("Crepes.cook"), "@eggs{2}\n").unwrap();
        dir
    }

    #[cfg(windows)]
    fn lists_crepes(base: &Utf8Path) -> bool {
        let tree = cooklang_find::build_tree(base).unwrap();
        tree.children
            .get("French")
            .is_some_and(|folder| folder.children.contains_key("Crepes"))
    }

    #[cfg(windows)]
    #[test]
    fn resolved_base_path_has_no_verbatim_prefix() {
        let dir = collection();
        let base = Utf8Path::from_path(dir.path()).unwrap();
        let resolved = resolve_to_absolute_path(base).unwrap();
        assert!(!resolved.as_str().starts_with(r"\\?\"), "{resolved}");
        assert!(lists_crepes(&resolved), "nothing listed under {resolved}");
    }

    /// A mapped network drive or share canonicalizes to `\\?\UNC\…`, under
    /// which `glob` (and so every `cooklang_find` walk) finds nothing: the
    /// home page and search came up empty while a recipe's URL still opened
    /// it (#783). The admin share reaches a local folder the same way.
    #[cfg(windows)]
    #[test]
    fn lists_recipes_in_a_collection_on_a_network_share() {
        let dir = collection();
        let local = dir.path().to_str().unwrap();
        let Some((drive, rest)) = local.split_once(":\\") else {
            panic!("temp dir {local} has no drive letter");
        };
        let share = format!(r"\\localhost\{drive}$\{rest}");
        if !std::path::Path::new(&share).is_dir() {
            eprintln!("skipped: the admin share {share} is not reachable");
            return;
        }
        let resolved = resolve_to_absolute_path(Utf8Path::new(&share)).unwrap();
        assert!(lists_crepes(&resolved), "nothing listed under {resolved}");
    }
}
