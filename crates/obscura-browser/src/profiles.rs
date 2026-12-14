use obscura_identity::{identity_by_index, rotation_allowed, Identity, Os, IDENTITIES};

/// A browser profile is a view over a coherence-validated identity: the
/// UA/platform fields stay for existing callers, and every other surface
/// (screen, GPU, timezone, locale, hardware) comes from the same identity
/// so the surfaces cannot disagree.
pub struct BrowserProfile {
    pub identity: &'static Identity,
    pub user_agent: &'static str,
    pub platform: &'static str,
    pub ua_platform: &'static str,
    pub ua_platform_version: &'static str,
}

const fn profile(identity: &'static Identity) -> BrowserProfile {
    BrowserProfile {
        identity,
        user_agent: identity.user_agent,
        platform: identity.platform,
        ua_platform: identity.ua_platform,
        ua_platform_version: identity.ua_platform_version,
    }
}

/// Index order matches `obscura_identity::IDENTITIES`, so
/// `OBSCURA_PROFILE=<index>` keeps its established meaning.
pub static PROFILES: &[BrowserProfile] = &[
    profile(&IDENTITIES[0]),
    profile(&IDENTITIES[1]),
    profile(&IDENTITIES[2]),
    profile(&IDENTITIES[3]),
    profile(&IDENTITIES[4]),
    profile(&IDENTITIES[5]),
    profile(&IDENTITIES[6]),
    profile(&IDENTITIES[7]),
    profile(&IDENTITIES[8]),
    profile(&IDENTITIES[9]),
];

/// The default stealth identity is Chrome 145 on Windows; its TLS
/// transport is the matching wreq profile. `OBSCURA_STEALTH_IDENTITY`
/// selects another Windows identity for A/B runs (the transport follows
/// the identity's `tls_chrome_major`, clamped to the newest wreq
/// profile), but the default never moves on its own.
pub const STEALTH_IDENTITY_INDEX: usize = 2;
pub const STEALTH_TLS_CHROME_MAJOR: u32 = 145;
/// wreq profile range the stealth transport can impersonate.
pub const STEALTH_TLS_MIN_MAJOR: u32 = 143;
pub const STEALTH_TLS_MAX_MAJOR: u32 = 148;

fn random_index() -> usize {
    (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as usize)
        % IDENTITIES.len()
}

pub fn random_profile() -> &'static BrowserProfile {
    &PROFILES[random_index()]
}

/// The timezone V8 will actually use: `OBSCURA_TIMEZONE`, else the host
/// `TZ`, else the default identity timezone. Defaulting to an unrelated
/// zone (previously Europe/Berlin against an America/New_York en-US
/// identity) is exactly the incoherence identity validation rejects.
pub fn effective_timezone() -> String {
    if let Some(tz) = &obscura_identity::diag_overrides().timezone {
        return tz.clone();
    }
    if let Some(tz) = std::env::var("OBSCURA_TIMEZONE")
        .ok()
        .filter(|s| !s.trim().is_empty())
    {
        return tz;
    }
    if let Some(tz) = std::env::var("TZ").ok().filter(|s| !s.trim().is_empty()) {
        return tz;
    }
    IDENTITIES[STEALTH_IDENTITY_INDEX].timezone.to_string()
}

fn default_identity(stealth: bool) -> &'static Identity {
    if stealth {
        &IDENTITIES[STEALTH_IDENTITY_INDEX]
    } else {
        &IDENTITIES[0]
    }
}

fn tls_matches_stealth(identity: &Identity) -> bool {
    // Windows only (the wreq emulation platform), and the transport
    // profile must exist and not be newer than the identity. It may lag:
    // Chrome 156 rides the Chrome 148 profile.
    identity.os == Os::Windows
        && (STEALTH_TLS_MIN_MAJOR..=STEALTH_TLS_MAX_MAJOR).contains(&identity.tls_chrome_major)
        && identity.tls_chrome_major <= identity.chrome_major
}

/// Parse an `OBSCURA_STEALTH_IDENTITY` value: a preset index (`8`), a
/// preset id (`win-chrome156-nvidia`), or a Chrome major (`156`, resolved
/// to the Windows preset with that major).
pub fn parse_stealth_identity(value: &str) -> Option<usize> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    if let Some(idx) = IDENTITIES.iter().position(|identity| identity.id == value) {
        return Some(idx);
    }
    if let Ok(number) = value.parse::<usize>() {
        // A small number is an index; a Chrome-major-sized number that is
        // not a valid index resolves by major. Index wins when both fit
        // (no preset index collides with a real Chrome major today).
        if number < IDENTITIES.len() {
            return Some(number);
        }
        return IDENTITIES
            .iter()
            .position(|identity| identity.os == Os::Windows && identity.chrome_major as usize == number);
    }
    None
}

/// Pure identity resolution, split from env reading so it is testable.
///
/// - A pinned identity is honored, except a stealth pin whose TLS profile
///   cannot match the stealth transport falls back to the stealth device.
///   A timezone mismatch on a pin is honored (the caller warns): the user
///   pinned it explicitly.
/// - A rotation candidate is used only when `rotation_allowed` passes
///   against the transport TLS profile and the effective timezone;
///   otherwise the stable default is used. Rotating into an identity the
///   transport or timezone contradicts is itself a bot signal.
/// - With neither, the stable default is used.
pub fn resolve_identity(
    stealth: bool,
    pinned: Option<usize>,
    rotate_candidate: Option<usize>,
    timezone: &str,
) -> &'static Identity {
    resolve_identity_with_stealth_pin(stealth, pinned, None, rotate_candidate, timezone)
}

pub fn resolve_identity_with_stealth_pin(
    stealth: bool,
    pinned: Option<usize>,
    stealth_pinned: Option<usize>,
    rotate_candidate: Option<usize>,
    timezone: &str,
) -> &'static Identity {
    if let Some(idx) = pinned {
        if let Some(identity) = identity_by_index(idx) {
            if stealth && !tls_matches_stealth(identity) {
                return default_identity(true);
            }
            return identity;
        }
    }
    if stealth {
        if let Some(idx) = stealth_pinned {
            if let Some(identity) = identity_by_index(idx) {
                if tls_matches_stealth(identity) {
                    return identity;
                }
            }
        }
    }
    if let Some(idx) = rotate_candidate {
        if let Some(candidate) = identity_by_index(idx) {
            // The transport follows the identity now, so rotation is
            // gated on timezone (and, for stealth, a Windows identity the
            // wreq transport can impersonate).
            if stealth && !tls_matches_stealth(candidate) {
                return default_identity(true);
            }
            if rotation_allowed(candidate, candidate.tls_chrome_major, timezone).is_ok() {
                return candidate;
            }
        }
    }
    default_identity(stealth)
}

/// Pick the identity for a new browser context.
///
/// The default is a single stable identity. Cycling through different
/// browser identities from one address is itself a bot signal (a real
/// address maps to a stable device), so rotation is opt-in and gated:
///   OBSCURA_PROFILE=<index>   pin a specific identity from IDENTITIES
///   OBSCURA_STEALTH_IDENTITY=<index|id|major>
///                             stealth-only identity for A/B runs (e.g.
///                             `8`, `win-chrome156-nvidia`, or `156`;
///                             `2`/`145` is the default control)
///   OBSCURA_ROTATE_PROFILE=1  rotate only to an identity coherent with
///                             the transport TLS profile and timezone
pub fn select_identity(stealth: bool) -> &'static Identity {
    let pinned = std::env::var("OBSCURA_PROFILE")
        .ok()
        .as_deref()
        .map(str::trim)
        .and_then(|s| s.parse::<usize>().ok());
    let stealth_pinned = if stealth && pinned.is_none() {
        match std::env::var("OBSCURA_STEALTH_IDENTITY") {
            Ok(value) if !value.trim().is_empty() => {
                let parsed = parse_stealth_identity(&value);
                if parsed.is_none() {
                    tracing::warn!(
                        "OBSCURA_STEALTH_IDENTITY={value:?} does not name a preset; \
                         keeping the default stealth identity"
                    );
                }
                parsed
            }
            _ => None,
        }
    } else {
        None
    };
    let rotate_candidate = if pinned.is_none()
        && stealth_pinned.is_none()
        && env_enabled("OBSCURA_ROTATE_PROFILE")
    {
        Some(random_index())
    } else {
        None
    };
    let identity = resolve_identity_with_stealth_pin(
        stealth,
        pinned,
        stealth_pinned,
        rotate_candidate,
        &effective_timezone(),
    );
    if stealth && !identity.tls_cohort_coherent() {
        tracing::warn!(
            "stealth identity {} claims Chrome {} on a Chrome {} TLS transport; \
             the ClientHello cohort (pre-152, no trust_anchors) contradicts \
             the UA. Diagnostic A/B arm only; the default 145 and the 148 \
             preset are cohort-coherent.",
            identity.id, identity.chrome_major, identity.tls_chrome_major
        );
    }
    identity
}

pub fn select_profile() -> &'static BrowserProfile {
    let identity = select_identity(false);
    let idx = IDENTITIES
        .iter()
        .position(|candidate| candidate.id == identity.id)
        .unwrap_or(0);
    &PROFILES[idx]
}

fn env_enabled(key: &str) -> bool {
    matches!(
        std::env::var(key)
            .ok()
            .as_deref()
            .map(str::trim)
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("1") | Some("true") | Some("yes") | Some("on")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_mirror_identity_fields() {
        for (profile, identity) in PROFILES.iter().zip(IDENTITIES.iter()) {
            assert_eq!(profile.identity.id, identity.id);
            assert_eq!(profile.user_agent, identity.user_agent);
            assert_eq!(profile.platform, identity.platform);
            assert_eq!(profile.ua_platform, identity.ua_platform);
            assert_eq!(profile.ua_platform_version, identity.ua_platform_version);
        }
    }

    #[test]
    fn stealth_default_is_chrome145_windows() {
        let identity = resolve_identity(true, None, None, "America/New_York");
        assert_eq!(identity.id, "win-chrome145-nvidia");
        assert!(tls_matches_stealth(identity));
    }

    #[test]
    fn stealth_pin_windows_identities_are_honored_mac_falls_back() {
        // The transport follows the identity, so any Windows preset whose
        // TLS profile exists (or lags, like 156 on 148) is honored.
        assert_eq!(
            resolve_identity(true, Some(0), None, "America/New_York").id,
            "win-chrome143-intel-uhd"
        );
        assert_eq!(
            resolve_identity(true, Some(8), None, "America/New_York").id,
            "win-chrome156-nvidia"
        );
        assert!(tls_matches_stealth(&IDENTITIES[8]));
        // macOS cannot ride the Windows wreq emulation.
        assert_eq!(
            resolve_identity(true, Some(6), None, "America/Los_Angeles").id,
            "win-chrome145-nvidia"
        );
    }

    #[test]
    fn stealth_identity_env_value_parses_index_id_and_major() {
        assert_eq!(parse_stealth_identity("8"), Some(8));
        assert_eq!(parse_stealth_identity("2"), Some(2));
        assert_eq!(parse_stealth_identity("win-chrome156-nvidia"), Some(8));
        assert_eq!(parse_stealth_identity("156"), Some(8));
        assert_eq!(parse_stealth_identity("145"), Some(2));
        assert_eq!(parse_stealth_identity("148"), Some(9));
        assert_eq!(parse_stealth_identity("win-chrome148-nvidia"), Some(9));
        assert_eq!(parse_stealth_identity("nonsense"), None);
        assert_eq!(parse_stealth_identity(""), None);
        let identity = resolve_identity_with_stealth_pin(
            true, None, parse_stealth_identity("156"), None, "America/New_York",
        );
        assert_eq!(identity.id, "win-chrome156-nvidia");
        assert_eq!(identity.tls_chrome_major, 148);
        // The stealth pin is inert without stealth, and the default
        // stealth identity is unchanged.
        assert_eq!(
            resolve_identity_with_stealth_pin(false, None, Some(8), None, "America/New_York").id,
            IDENTITIES[0].id
        );
        assert_eq!(resolve_identity(true, None, None, "America/New_York").chrome_major, 145);
    }

    #[test]
    fn non_stealth_pin_is_honored() {
        let identity = resolve_identity(false, Some(6), None, "America/Los_Angeles");
        assert_eq!(identity.id, "mac-chrome145-apple");
    }

    #[test]
    fn rotation_requires_timezone_match() {
        let blocked = resolve_identity(false, None, Some(3), "Europe/Berlin");
        assert_eq!(blocked.id, IDENTITIES[0].id);
        let allowed = resolve_identity(false, None, Some(3), "America/New_York");
        assert_eq!(allowed.id, "win-chrome146-nvidia");
    }

    #[test]
    fn stealth_rotation_lands_only_on_windows_devices() {
        // Transport follows identity: a Windows candidate with a matching
        // timezone may rotate in; a macOS candidate never does.
        assert_eq!(
            resolve_identity(true, None, Some(3), "America/New_York").id,
            "win-chrome146-nvidia"
        );
        assert_eq!(
            resolve_identity(true, None, Some(6), "America/Los_Angeles").id,
            "win-chrome145-nvidia"
        );
    }
}
