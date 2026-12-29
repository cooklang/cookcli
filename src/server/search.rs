//! Recipe search for visitors: `GET /api/search` and the `/search` page.
//!
//! How long a query may be and how many run at once are limited here.
//! `cook search` runs on its user's own machine and is not.

use axum::http::StatusCode;
use camino::Utf8Path;
use cookcli_core::{
    search::{SearchHit, SearchRequest},
    CoreError,
};
use tokio::sync::Semaphore;

/// Longest query accepted, in characters.
///
/// Room for a sentence pasted from a recipe. It limits the terms as well, to
/// 100 single letters, so they need no limit of their own.
const MAX_QUERY_CHARS: usize = 200;

/// Searches running at once; the rest wait their turn. Two keep a core busy
/// each, which leaves the other requests room on a small host.
static SEARCHES: Semaphore = Semaphore::const_new(2);

#[derive(Debug)]
pub enum SearchError {
    /// More than [`MAX_QUERY_CHARS`].
    TooLong,
    Failed(CoreError),
    /// The search panicked, or the server is shutting down.
    Stopped,
}

impl SearchError {
    pub fn status(&self) -> StatusCode {
        match self {
            SearchError::TooLong => StatusCode::BAD_REQUEST,
            SearchError::Failed(_) | SearchError::Stopped => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl std::fmt::Display for SearchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SearchError::TooLong => write!(
                f,
                "The search is too long: it can have at most {MAX_QUERY_CHARS} characters"
            ),
            SearchError::Failed(e) => e.fmt(f),
            SearchError::Stopped => f.write_str("The search did not finish"),
        }
    }
}

/// The recipes under `base_path` matching `query`, best first.
///
/// Through core rather than `cooklang_find::search` directly, so the page, the
/// dropdown and `cook search` find the same recipes in the same order. Calling
/// the library here left the web UI on the old union-over-terms behaviour
/// after the CLI moved to AND (#425), which is the kind of split the two would
/// never have been noticed to have.
pub async fn search(base_path: &Utf8Path, query: &str) -> Result<Vec<SearchHit>, SearchError> {
    check_length(query)?;

    let ctx = cookcli_core::Context::new(base_path.to_owned());
    // As it was typed, repeated words included: the file name is matched
    // against the whole query, and each occurrence of a term adds to the score.
    let request = SearchRequest {
        query: query.to_owned(),
        base_dir: None,
    };
    let permit = SEARCHES
        .acquire()
        .await
        .expect("the search semaphore is never closed");
    let found = tokio::task::spawn_blocking(move || {
        // Held until the search is done.
        let _permit = permit;
        cookcli_core::search::search(&ctx, request)
    })
    .await;

    match found {
        Ok(Ok(hits)) => Ok(hits.into_value()),
        Ok(Err(e)) => {
            tracing::error!("Failed to search recipes: {:?}", e);
            Err(SearchError::Failed(e))
        }
        Err(e) => {
            tracing::error!("Search task failed: {e}");
            Err(SearchError::Stopped)
        }
    }
}

/// Refuses a query past the limit. It is not cut short instead: every term
/// has to match, so dropping some would answer with the wrong recipes.
fn check_length(query: &str) -> Result<(), SearchError> {
    // `nth` stops at the limit, however long the query is.
    if query.chars().nth(MAX_QUERY_CHARS).is_some() {
        tracing::warn!("Refused a search of {} bytes", query.len());
        return Err(SearchError::TooLong);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accepted(query: &str) -> bool {
        check_length(query).is_ok()
    }

    #[test]
    fn a_query_is_limited_in_characters() {
        assert!(accepted(&"a".repeat(MAX_QUERY_CHARS)));
        assert!(!accepted(&"a".repeat(MAX_QUERY_CHARS + 1)));
        // Characters, not bytes: other scripts get the same room.
        assert!(accepted(&"ж".repeat(MAX_QUERY_CHARS)));
        assert!(!accepted(&"ж".repeat(MAX_QUERY_CHARS + 1)));
    }

    #[test]
    fn words_are_not_limited_on_their_own() {
        assert!(accepted(&vec!["a"; MAX_QUERY_CHARS / 2].join(" ")));
    }

    #[test]
    fn an_empty_query_is_within_the_limit() {
        assert!(accepted(""));
        assert!(accepted("  "));
    }
}
