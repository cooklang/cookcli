#[cfg(feature = "server")]
use accept_language::parse;
#[cfg(feature = "server")]
use axum::{
    extract::{Request, State},
    http::{header, HeaderMap},
    middleware::Next,
    response::Response,
};
use unic_langid::{langid, LanguageIdentifier};

/// Supported languages
pub const EN_US: LanguageIdentifier = langid!("en-US");
pub const DE_DE: LanguageIdentifier = langid!("de-DE");
pub const NL_NL: LanguageIdentifier = langid!("nl-NL");
pub const FR_FR: LanguageIdentifier = langid!("fr-FR");
pub const ES_ES: LanguageIdentifier = langid!("es-ES");
pub const EU_ES: LanguageIdentifier = langid!("eu-ES");
pub const SV_SE: LanguageIdentifier = langid!("sv-SE");
pub const IT_IT: LanguageIdentifier = langid!("it-IT");
pub const JA_JP: LanguageIdentifier = langid!("ja-JP");
pub const EL_GR: LanguageIdentifier = langid!("el-GR");
pub const ZH_CN: LanguageIdentifier = langid!("zh-CN");
pub const CS_CZ: LanguageIdentifier = langid!("cs-CZ");
pub const AR_SA: LanguageIdentifier = langid!("ar-SA");
pub const TR_TR: LanguageIdentifier = langid!("tr-TR");

pub const SUPPORTED_LANGUAGES: &[LanguageIdentifier] = &[
    EN_US, DE_DE, NL_NL, FR_FR, ES_ES, EU_ES, SV_SE, IT_IT, JA_JP, EL_GR, ZH_CN, CS_CZ, AR_SA,
    TR_TR,
];

/// Per-request feature visibility flags, read from cookies.
#[derive(Clone, Copy, Debug)]
pub struct FeatureFlags {
    pub show_shopping_list: bool,
    pub show_pantry: bool,
    /// Whether `/atom.xml`, `/rss.xml` and `/feed.json` exist, so pages
    /// advertise them for feed-reader autodiscovery. Always on for `cook server`; `cook build
    /// web` writes the feeds only with `--feed`.
    pub feeds: bool,
    /// The id of the nutrition standard that lays out and rates a recipe's nutrition
    /// (`eu`, `us`, `uk`), from the `cook_standard` cookie. See [`FeatureFlags::standard`].
    pub nutrition_standard: &'static str,
    /// Whether the table is the essential one (the `cook_standard` cookie says `essential`): a
    /// flat list of the basic rows. It is a way of showing the table, not a standard, so the
    /// standard stays the default one and still rates the cards and the legend.
    pub nutrition_essential: bool,
}

/// The standard in use when nothing was chosen.
pub const DEFAULT_STANDARD: &str = "eu";

/// What the `cook_standard` cookie holds for the essential table, which is no standard file.
pub const ESSENTIAL: &str = "essential";

impl Default for FeatureFlags {
    fn default() -> Self {
        Self {
            show_shopping_list: true,
            show_pantry: true,
            feeds: true,
            nutrition_standard: DEFAULT_STANDARD,
            nutrition_essential: false,
        }
    }
}

impl FeatureFlags {
    /// The nutrition standard in use: the visitor's choice, or the default one.
    pub fn standard(&self) -> &'static crate::util::format::reference::Standard {
        use crate::util::format::reference::standard;
        standard(self.nutrition_standard)
            .or_else(|| standard(DEFAULT_STANDARD))
            .expect("the default standard exists, a test checks it")
    }
}

/// The id of the standard a `cook_standard` cookie names, when it is one that exists.
pub fn parse_standard(value: &str) -> Option<&'static str> {
    crate::util::format::reference::standard(value.trim()).map(|s| s.id.as_str())
}

/// Parse feature flag cookies from request headers.
/// Absent cookie → feature enabled (default true).
/// Cookie value "0" → disabled. Any other value → enabled.
#[cfg(feature = "server")]
pub fn parse_feature_flags(headers: &HeaderMap) -> FeatureFlags {
    let mut flags = FeatureFlags::default();

    if let Some(cookie_header) = headers.get(header::COOKIE) {
        if let Ok(cookie_str) = cookie_header.to_str() {
            for cookie in cookie_str.split(';') {
                let parts: Vec<&str> = cookie.trim().splitn(2, '=').collect();
                if parts.len() == 2 {
                    match parts[0] {
                        "show_shopping_list" => flags.show_shopping_list = parts[1] != "0",
                        "show_pantry" => flags.show_pantry = parts[1] != "0",
                        "cook_standard" if parts[1].trim() == ESSENTIAL => {
                            flags.nutrition_essential = true;
                        }
                        "cook_standard" => {
                            if let Some(id) = parse_standard(parts[1]) {
                                flags.nutrition_standard = id;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    flags
}

/// Parse a user-supplied language tag (e.g. "de", "de-DE") into one of the
/// supported [`LanguageIdentifier`]s. Returns `None` for unsupported tags.
pub fn parse_supported_language(s: &str) -> Option<LanguageIdentifier> {
    let parsed: LanguageIdentifier = s.parse().ok()?;
    if SUPPORTED_LANGUAGES.contains(&parsed) {
        return Some(parsed);
    }
    // Allow bare language codes ("de") to match a supported region ("de-DE").
    let base = s.split('-').next().unwrap_or(s);
    SUPPORTED_LANGUAGES
        .iter()
        .find(|l| l.language.as_str().eq_ignore_ascii_case(base))
        .cloned()
}

/// Clap value parser for a `--lang` option: a supported language or an error
/// listing them.
pub fn parse_lang_arg(s: &str) -> Result<LanguageIdentifier, String> {
    parse_supported_language(s).ok_or_else(|| {
        let supported: Vec<String> = SUPPORTED_LANGUAGES.iter().map(|l| l.to_string()).collect();
        format!(
            "unsupported language '{s}'. Supported: {}",
            supported.join(", ")
        )
    })
}

/// Map an OS locale tag to a supported language, falling back to en-US.
///
/// Accepts both BCP-47 tags ("fr-FR") and POSIX-style tags as found in
/// LANG/LC_ALL ("fr_FR.UTF-8", "de_DE@euro").
pub fn language_from_system_locale(locale: Option<String>) -> LanguageIdentifier {
    locale
        .as_deref()
        .map(|tag| {
            let tag = tag.split(['.', '@']).next().unwrap_or(tag);
            tag.replace('_', "-")
        })
        .and_then(|tag| parse_supported_language(&tag))
        .unwrap_or(EN_US)
}

/// Detect the system locale and map it to a supported language,
/// falling back to en-US.
///
/// POSIX locale env vars take precedence over the OS-level locale
/// (on macOS `sys_locale` reads system preferences, not the environment).
pub fn system_language() -> LanguageIdentifier {
    let env_locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|var| std::env::var(var).ok().filter(|v| !v.is_empty()));
    language_from_system_locale(env_locale.or_else(sys_locale::get_locale))
}

/// The cookie the language picker on `/preferences` writes. Cookies are
/// shared by every port of a host, so a plain `lang` set by another app on
/// the same machine used to shadow the picker's choice (#799).
pub const LANG_COOKIE: &str = "cook_lang";

/// The cookie older versions wrote, still read so nobody loses their choice.
#[cfg(feature = "server")]
const LEGACY_LANG_COOKIE: &str = "lang";

/// The first supported language a cookie called `name` carries.
#[cfg(feature = "server")]
fn language_cookie(headers: &HeaderMap, name: &str) -> Option<LanguageIdentifier> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .filter(|(key, _)| *key == name)
        .filter_map(|(_, value)| value.parse::<LanguageIdentifier>().ok())
        .find(|lang| SUPPORTED_LANGUAGES.contains(lang))
}

/// Get the preferred language from headers
/// 1. Check for the `cook_lang` cookie, then the legacy `lang` one
/// 2. Parse Accept-Language header
/// 3. Fall back to EN_US
#[cfg(feature = "server")]
pub fn get_preferred_language(headers: &HeaderMap) -> LanguageIdentifier {
    if let Some(lang) = [LANG_COOKIE, LEGACY_LANG_COOKIE]
        .iter()
        .find_map(|name| language_cookie(headers, name))
    {
        return lang;
    }

    // Next, check Accept-Language header
    if let Some(accept_lang) = headers.get(header::ACCEPT_LANGUAGE) {
        if let Ok(accept_lang_str) = accept_lang.to_str() {
            let user_langs = parse(accept_lang_str);

            // Try to match each user language preference
            for user_lang in &user_langs {
                // Try exact match first
                if let Ok(lang) = user_lang.parse::<LanguageIdentifier>() {
                    if SUPPORTED_LANGUAGES.contains(&lang) {
                        return lang;
                    }
                }

                // Try to match just the language part (e.g., "de" matches "de-DE")
                let base_lang = user_lang.split('-').next().unwrap_or(user_lang);

                for supported_lang in SUPPORTED_LANGUAGES {
                    let supported_str = supported_lang.to_string();
                    let supported_base = supported_str.split('-').next().unwrap_or(&supported_str);

                    if base_lang.eq_ignore_ascii_case(supported_base) {
                        return supported_lang.clone();
                    }
                }
            }
        }
    }

    // Default to English
    EN_US
}

/// Middleware to inject language into request extensions
#[cfg(feature = "server")]
pub async fn language_middleware(mut req: Request, next: Next) -> Response {
    let lang = get_preferred_language(req.headers());
    req.extensions_mut().insert(lang);
    next.run(req).await
}

/// Middleware that reads feature flag cookies, injects them as a request
/// extension, and refreshes the cookie expiry on every response.
/// Takes the URL prefix as state so Set-Cookie headers use the correct path.
#[cfg(feature = "server")]
pub async fn features_middleware(
    State(url_prefix): State<String>,
    mut req: Request,
    next: Next,
) -> Response {
    let features = parse_feature_flags(req.headers());
    req.extensions_mut().insert(features);
    let mut response = next.run(req).await;

    let max_age = 365 * 24 * 60 * 60_u32;
    let cookie_path = if url_prefix.is_empty() {
        "/".to_string()
    } else {
        format!("{url_prefix}/")
    };

    for (name, val) in [
        (
            "show_shopping_list",
            if features.show_shopping_list {
                "1"
            } else {
                "0"
            },
        ),
        ("show_pantry", if features.show_pantry { "1" } else { "0" }),
        (
            "cook_standard",
            if features.nutrition_essential {
                ESSENTIAL
            } else {
                features.nutrition_standard
            },
        ),
    ] {
        let cookie = format!("{name}={val}; path={cookie_path}; max-age={max_age}; SameSite=Lax");
        if let Ok(header_val) = cookie.parse() {
            response
                .headers_mut()
                .append(header::SET_COOKIE, header_val);
        }
    }

    response
}

#[cfg(test)]
mod locale_tests {
    use super::*;

    #[test]
    fn test_system_locale_bcp47_tag() {
        assert_eq!(language_from_system_locale(Some("fr-FR".into())), FR_FR);
    }

    #[test]
    fn test_system_locale_posix_tag_with_encoding() {
        assert_eq!(
            language_from_system_locale(Some("fr_FR.UTF-8".into())),
            FR_FR
        );
    }

    #[test]
    fn test_system_locale_posix_tag_with_modifier() {
        assert_eq!(
            language_from_system_locale(Some("de_DE@euro".into())),
            DE_DE
        );
    }

    #[test]
    fn test_system_locale_bare_language_code() {
        assert_eq!(language_from_system_locale(Some("sv".into())), SV_SE);
    }

    #[test]
    fn test_system_locale_italian() {
        assert_eq!(
            language_from_system_locale(Some("it_IT.UTF-8".into())),
            IT_IT
        );
    }

    #[test]
    fn test_system_locale_japanese() {
        assert_eq!(
            language_from_system_locale(Some("ja_JP.UTF-8".into())),
            JA_JP
        );
    }

    #[test]
    fn test_system_locale_greek() {
        assert_eq!(
            language_from_system_locale(Some("el_GR.UTF-8".into())),
            EL_GR
        );
    }

    #[test]
    fn test_system_locale_czech() {
        assert_eq!(
            language_from_system_locale(Some("cs_CZ.UTF-8".into())),
            CS_CZ
        );
    }

    #[test]
    fn test_system_locale_unsupported_falls_back_to_english() {
        assert_eq!(language_from_system_locale(Some("ko-KR".into())), EN_US);
    }

    #[test]
    fn test_system_locale_missing_falls_back_to_english() {
        assert_eq!(language_from_system_locale(None), EN_US);
    }
}

#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;

    fn make_cookie_headers(cookies: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, cookies.parse().unwrap());
        h
    }

    #[test]
    fn test_feature_flags_default_true_when_no_cookies() {
        let flags = parse_feature_flags(&HeaderMap::new());
        assert!(flags.show_shopping_list);
        assert!(flags.show_pantry);
    }

    #[test]
    fn test_feature_flags_disabled_by_zero() {
        let flags =
            parse_feature_flags(&make_cookie_headers("show_shopping_list=0; show_pantry=0"));
        assert!(!flags.show_shopping_list);
        assert!(!flags.show_pantry);
    }

    #[test]
    fn test_feature_flags_enabled_by_one() {
        let flags =
            parse_feature_flags(&make_cookie_headers("show_shopping_list=1; show_pantry=1"));
        assert!(flags.show_shopping_list);
        assert!(flags.show_pantry);
    }

    #[test]
    fn test_feature_flags_partial_override() {
        let flags = parse_feature_flags(&make_cookie_headers("show_shopping_list=0"));
        assert!(!flags.show_shopping_list);
        assert!(flags.show_pantry); // absent → default true
    }

    #[test]
    fn test_feature_flags_unknown_value_treated_as_enabled() {
        // Anything that isn't "0" is truthy
        let flags = parse_feature_flags(&make_cookie_headers("show_shopping_list=yes"));
        assert!(flags.show_shopping_list);
    }

    #[test]
    fn test_language_from_cook_lang_cookie() {
        let headers = make_cookie_headers("cook_lang=fr-FR");
        assert_eq!(get_preferred_language(&headers), FR_FR);
    }

    #[test]
    fn test_cook_lang_beats_a_foreign_lang_cookie() {
        // Another app on the same host (any port) set its own `lang` (#799).
        let headers = make_cookie_headers("lang=en-US; cook_lang=fr-FR");
        assert_eq!(get_preferred_language(&headers), FR_FR);
    }

    #[test]
    fn test_legacy_lang_cookie_still_read() {
        let headers = make_cookie_headers("lang=de-DE");
        assert_eq!(get_preferred_language(&headers), DE_DE);
    }

    #[test]
    fn test_language_cookie_in_a_second_cookie_header() {
        let mut headers = make_cookie_headers("show_pantry=1");
        headers.append(header::COOKIE, "cook_lang=ja-JP".parse().unwrap());
        assert_eq!(get_preferred_language(&headers), JA_JP);
    }

    #[test]
    fn test_unsupported_cook_lang_falls_back_to_accept_language() {
        let mut headers = make_cookie_headers("cook_lang=xx-XX");
        headers.insert(header::ACCEPT_LANGUAGE, "sv".parse().unwrap());
        assert_eq!(get_preferred_language(&headers), SV_SE);
    }
}
