//! Accept-CH / Critical-CH opt-in store (Client Hints).
//!
//! A secure origin that answers with `Accept-CH: Sec-CH-UA-Arch, ...` (or the
//! `Critical-CH` variant) is opting in to high-entropy client hints on
//! subsequent requests to that same origin. Chrome only honours the opt-in
//! over HTTPS and never sends the opted-in hints cross-origin; both rules are
//! enforced here by keying the store on the serialized origin and refusing
//! non-HTTPS URLs on both the record and the lookup side.
//!
//! Critical-CH additionally asks the browser to retry the *current*
//! navigation with the hints included when they were missing. That retry is
//! not implemented: replaying a navigation (even a GET) from inside the
//! transport would double-fire callbacks/interception and could repeat a
//! request the server already acted on. Critical-CH is stored exactly like
//! Accept-CH, so the hints ride every subsequent request; only the one-shot
//! retry is missing.

use std::collections::{HashMap, HashSet};
use std::sync::RwLock;

use url::Url;

use crate::client::chrome_client_hints;

/// Cap on remembered origins so a long-lived context cannot grow the store
/// without bound. Eviction drops an arbitrary origin; it simply re-learns its
/// opt-in from the next response.
const MAX_ORIGINS: usize = 256;

/// High-entropy (and low-entropy, for completeness) hints we can answer.
/// Tokens outside this list are ignored, so a server cannot make us invent
/// headers or echo garbage back at it. Order is the order Chrome emits the
/// hints in, grouped with the other `sec-ch-ua*` headers.
const KNOWN_HINTS: &[&str] = &[
    "sec-ch-prefers-color-scheme",
    "sec-ch-ua",
    "sec-ch-ua-mobile",
    "sec-ch-ua-platform",
    "sec-ch-ua-arch",
    "sec-ch-ua-bitness",
    "sec-ch-ua-form-factors",
    "sec-ch-ua-full-version",
    "sec-ch-ua-full-version-list",
    "sec-ch-ua-model",
    "sec-ch-ua-platform-version",
    "sec-ch-ua-wow64",
    // Network-information hints carry no sec-ch- prefix on the wire.
    // Values stay coherent with navigator.connection (downlink 10,
    // rtt 50 in the bootstrap NetworkInformation surface).
    "downlink",
    "rtt",
];

#[derive(Default)]
pub(crate) struct AcceptChStore {
    origins: RwLock<HashMap<String, HashSet<&'static str>>>,
}

impl AcceptChStore {
    /// Record an `Accept-CH` / `Critical-CH` opt-in from a response.
    /// `headers` is the collected response header map (lowercased names).
    pub(crate) fn record(&self, url: &Url, headers: &HashMap<String, String>) {
        if url.scheme() != "https" {
            return;
        }
        let mut opted_in: HashSet<&'static str> = HashSet::new();
        for name in ["accept-ch", "critical-ch"] {
            if let Some(value) = headers.get(name) {
                opted_in.extend(parse_accept_ch(value));
            }
        }
        if opted_in.is_empty() {
            return;
        }
        let origin = url.origin().ascii_serialization();
        let mut origins = self.origins.write().unwrap();
        if !origins.contains_key(&origin) && origins.len() >= MAX_ORIGINS {
            if let Some(evicted) = origins.keys().next().cloned() {
                origins.remove(&evicted);
            }
        }
        origins.entry(origin).or_default().extend(opted_in);
    }

    /// Opted-in hints for `url`, with values derived from `user_agent`.
    /// Empty for HTTP, for origins that never opted in, and therefore for
    /// every cross-origin target.
    pub(crate) fn hints_for(
        &self,
        url: &Url,
        user_agent: &str,
        ua_platform_version: Option<&str>,
        ua_full_version: Option<&str>,
    ) -> Vec<(&'static str, String)> {
        if url.scheme() != "https" || chrome_client_hints(user_agent).is_none() {
            return Vec::new();
        }
        let origin = url.origin().ascii_serialization();
        let opted_in = {
            let origins = self.origins.read().unwrap();
            match origins.get(&origin) {
                Some(set) => set.clone(),
                None => return Vec::new(),
            }
        };
        KNOWN_HINTS
            .iter()
            .filter(|hint| opted_in.contains(**hint))
            .map(|hint| (*hint, hint_value(hint, user_agent, ua_platform_version, ua_full_version)))
            .collect()
    }
}

/// Parse an Accept-CH header value into the known hints it names. Accepts the
/// canonical `Sec-CH-UA-Arch` spelling and the legacy `CH-UA-Arch` alias,
/// case-insensitively; anything else is dropped.
fn parse_accept_ch(value: &str) -> impl Iterator<Item = &'static str> + '_ {
    value.split(',').filter_map(|token| {
        let token = token.trim().trim_matches('"').to_ascii_lowercase();
        let canonical = match token.strip_prefix("ch-") {
            Some(rest) => format!("sec-ch-{rest}"),
            None => token,
        };
        KNOWN_HINTS.iter().find(|hint| **hint == canonical).copied()
    })
}

fn hint_value(
    hint: &str,
    ua: &str,
    ua_platform_version: Option<&str>,
    ua_full_version: Option<&str>,
) -> String {
    match hint {
        "sec-ch-ua" => chrome_client_hints(ua).map(|hints| hints.0).unwrap_or_default(),
        "sec-ch-ua-mobile" => "?0".to_string(),
        "sec-ch-ua-platform" => chrome_client_hints(ua).map(|hints| hints.1).unwrap_or_default(),
        "sec-ch-ua-arch" => {
            if ua.contains("Macintosh") || ua.contains("arm") || ua.contains("aarch64") {
                // The macOS identity is Apple silicon even though the frozen
                // UA still says Intel; navigator.userAgentData reports arm.
                "\"arm\"".to_string()
            } else {
                "\"x86\"".to_string()
            }
        }
        "sec-ch-ua-bitness" => {
            if ua.contains("Win32") && !ua.contains("Win64") && !ua.contains("WOW64") {
                "\"32\"".to_string()
            } else {
                "\"64\"".to_string()
            }
        }
        "sec-ch-prefers-color-scheme" => "\"light\"".to_string(),
        "sec-ch-ua-form-factors" => "\"Desktop\"".to_string(),
        "sec-ch-ua-full-version" => format!("\"{}\"", full_version(ua, ua_full_version)),
        "downlink" => "10".to_string(),
        "rtt" => "50".to_string(),
        "sec-ch-ua-full-version-list" => full_version_list(ua, ua_full_version),
        "sec-ch-ua-model" => "\"\"".to_string(),
        "sec-ch-ua-platform-version" => format!("\"{}\"", ua_platform_version.map(str::to_string).unwrap_or_else(|| platform_version(ua))),
        "sec-ch-ua-wow64" => {
            if ua.contains("WOW64") { "?1".to_string() } else { "?0".to_string() }
        }
        _ => "\"\"".to_string(),
    }
}

fn platform_version(ua: &str) -> String {
    if ua.contains("Windows NT") {
        // Windows 11 in the identity this browser presents (the frozen UA
        // cannot distinguish 10 from 11; userAgentData reports 15.0.0).
        return "15.0.0".to_string();
    }
    if let Some(rest) = ua.split("Mac OS X ").nth(1) {
        let version: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '_' || *c == '.')
            .collect();
        if !version.is_empty() {
            return version.replace('_', ".");
        }
    }
    String::new()
}

/// Expand the GREASE brand list from `chrome_client_hints` to full versions:
/// `"Chromium";v="145"` becomes `"Chromium";v="145.0.0.0"`, using the real
/// build from the UA when it carries one.
/// The identity's full Chrome build (`145.0.0.0` for a reduced preset,
/// the recorded build for a full preset), from the identity when given
/// and from the UA otherwise.
fn full_version(ua: &str, ua_full_version: Option<&str>) -> String {
    ua_full_version
        .map(str::to_string)
        .filter(|version| version.matches('.').count() == 3)
        .or_else(|| {
            ua.split("Chrome/").nth(1).map(|rest| {
                rest.chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.')
                    .collect::<String>()
            }).filter(|version| version.matches('.').count() == 3)
        })
        .unwrap_or_default()
}

fn full_version_list(ua: &str, ua_full_version: Option<&str>) -> String {
    let full = Some(full_version(ua, ua_full_version)).filter(|v| !v.is_empty());
    chrome_client_hints(ua)
        .map(|hints| hints.0)
        .unwrap_or_default()
        .split(", ")
        .map(|brand| {
            let Some((name, version)) = brand.split_once(";v=") else {
                return brand.to_string();
            };
            let version = version.trim_matches('"');
            let expanded = if name.contains("Chromium") || name.contains("Google Chrome") {
                full.clone().unwrap_or_else(|| format!("{version}.0.0.0"))
            } else {
                format!("{version}.0.0.0")
            };
            format!("{name};v=\"{expanded}\"")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIN_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36";
    const MAC_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36";

    fn headers(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn parse_accepts_known_hints_and_ignores_garbage() {
        let parsed: Vec<_> = parse_accept_ch(
            "Sec-CH-UA-Arch, sec-ch-ua-platform-version, CH-UA-Bitness, \
             Sec-CH-UA-Model, DPR, Width, x-custom-hint, \"Sec-CH-UA-Wow64\", ,",
        )
        .collect();
        assert_eq!(
            parsed,
            vec![
                "sec-ch-ua-arch",
                "sec-ch-ua-platform-version",
                "sec-ch-ua-bitness",
                "sec-ch-ua-model",
                "sec-ch-ua-wow64",
            ]
        );
    }

    #[test]
    fn opted_in_hints_are_sent_same_origin_only() {
        let store = AcceptChStore::default();
        let url = Url::parse("https://example.com/page").unwrap();
        store.record(
            &url,
            &headers(&[(
                "accept-ch",
                "Sec-CH-UA-Arch, Sec-CH-UA-Bitness, Sec-CH-UA-Platform-Version, \
                 Sec-CH-UA-Full-Version-List, Sec-CH-UA-Model, Sec-CH-UA-Wow64, \
                 Sec-CH-UA-Form-Factors",
            )]),
        );

        let hints = store.hints_for(&Url::parse("https://example.com/app.js").unwrap(), WIN_UA, None, None);
        assert_eq!(
            hints,
            vec![
                ("sec-ch-ua-arch", "\"x86\"".to_string()),
                ("sec-ch-ua-bitness", "\"64\"".to_string()),
                ("sec-ch-ua-form-factors", "\"Desktop\"".to_string()),
                (
                    "sec-ch-ua-full-version-list",
                    "\"Not:A-Brand\";v=\"99.0.0.0\", \"Google Chrome\";v=\"145.0.0.0\", \
                     \"Chromium\";v=\"145.0.0.0\""
                        .to_string(),
                ),
                ("sec-ch-ua-model", "\"\"".to_string()),
                ("sec-ch-ua-platform-version", "\"15.0.0\"".to_string()),
                ("sec-ch-ua-wow64", "?0".to_string()),
            ]
        );

        // Cross-origin, cross-scheme and different-port targets get nothing.
        for other in [
            "https://other.example/app.js",
            "https://sub.example.com/app.js",
            "https://example.com:8443/app.js",
            "http://example.com/app.js",
        ] {
            assert!(
                store.hints_for(&Url::parse(other).unwrap(), WIN_UA, None, None).is_empty(),
                "{other} must not receive opted-in hints"
            );
        }
    }

    #[test]
    fn http_opt_in_is_ignored_and_critical_ch_is_stored() {
        let store = AcceptChStore::default();
        store.record(
            &Url::parse("http://example.com/").unwrap(),
            &headers(&[("accept-ch", "Sec-CH-UA-Arch")]),
        );
        assert!(store
            .hints_for(&Url::parse("https://example.com/").unwrap(), WIN_UA, None, None)
            .is_empty());

        store.record(
            &Url::parse("https://example.com/").unwrap(),
            &headers(&[("critical-ch", "Sec-CH-UA-Arch")]),
        );
        assert_eq!(
            store.hints_for(&Url::parse("https://example.com/").unwrap(), MAC_UA, None, None),
            vec![("sec-ch-ua-arch", "\"arm\"".to_string())]
        );
    }

    #[test]
    fn non_chrome_ua_gets_no_hints_and_identity_values_parameterize() {
        let store = AcceptChStore::default();
        let url = Url::parse("https://example.com/page").unwrap();
        store.record(
            &url,
            &headers(&[(
                "accept-ch",
                "Sec-CH-UA, Sec-CH-UA-Platform-Version, Sec-CH-UA-Full-Version-List",
            )]),
        );
        assert!(store
            .hints_for(&url, "Obscura/0.1.0", None, None)
            .is_empty());
        // Chrome 156 full preset: GREASE v=8, identity platform/full
        // versions win over UA-derived guesses.
        let ua156 = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.8078.74 Safari/537.36";
        assert_eq!(
            store.hints_for(&url, ua156, Some("15.0.0"), Some("156.0.8078.74")),
            vec![
                (
                    "sec-ch-ua",
                    "\"Not:A-Brand\";v=\"8\", \"Chromium\";v=\"156\", \"Google Chrome\";v=\"156\""
                        .to_string(),
                ),
                (
                    "sec-ch-ua-full-version-list",
                    "\"Not:A-Brand\";v=\"8.0.0.0\", \"Chromium\";v=\"156.0.8078.74\", \
                     \"Google Chrome\";v=\"156.0.8078.74\""
                        .to_string(),
                ),
                ("sec-ch-ua-platform-version", "\"15.0.0\"".to_string()),
            ]
        );
    }

    #[test]
    fn google_accept_ch_all_twelve_hints_answered() {
        // The exact Accept-CH set Google search sends on the guard
        // document (round13 capture): every hint must be answerable on
        // the sei hop, with values coherent with the identity and with
        // navigator.connection (downlink 10 / rtt 50).
        let store = AcceptChStore::default();
        let url = Url::parse("https://www.google.com/search?q=x").unwrap();
        store.record(
            &url,
            &headers(&[(
                "accept-ch",
                "Sec-CH-Prefers-Color-Scheme, Downlink, RTT, \
                 Sec-CH-UA-Form-Factors, Sec-CH-UA-Platform, \
                 Sec-CH-UA-Platform-Version, Sec-CH-UA-Full-Version, \
                 Sec-CH-UA-Arch, Sec-CH-UA-Model, Sec-CH-UA-Bitness, \
                 Sec-CH-UA-Full-Version-List, Sec-CH-UA-WoW64",
            )]),
        );
        let hints = store.hints_for(&url, WIN_UA, None, None);
        assert_eq!(hints.len(), 12, "{hints:?}");
        let get = |name: &str| {
            hints.iter().find(|(n, _)| *n == name).map(|(_, v)| v.as_str())
        };
        assert_eq!(get("sec-ch-prefers-color-scheme"), Some("\"light\""));
        assert_eq!(get("downlink"), Some("10"));
        assert_eq!(get("rtt"), Some("50"));
        assert_eq!(get("sec-ch-ua-full-version"), Some("\"145.0.0.0\""));
        assert_eq!(get("sec-ch-ua-form-factors"), Some("\"Desktop\""));
        assert_eq!(get("sec-ch-ua-platform"), Some("\"Windows\""));
        assert_eq!(get("sec-ch-ua-platform-version"), Some("\"15.0.0\""));
        assert_eq!(get("sec-ch-ua-arch"), Some("\"x86\""));
        assert_eq!(get("sec-ch-ua-model"), Some("\"\""));
        assert_eq!(get("sec-ch-ua-bitness"), Some("\"64\""));
        assert_eq!(get("sec-ch-ua-wow64"), Some("?0"));
        assert!(get("sec-ch-ua-full-version-list")
            .is_some_and(|v| v.contains("145.0.0.0")));
    }

    #[test]
    fn mac_platform_version_comes_from_the_ua() {
        assert_eq!(platform_version(MAC_UA), "10.15.7");
        assert_eq!(platform_version(WIN_UA), "15.0.0");
        assert_eq!(hint_value("sec-ch-ua-arch", MAC_UA, None, None), "\"arm\"");
    }
}
