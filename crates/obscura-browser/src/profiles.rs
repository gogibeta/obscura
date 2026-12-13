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
];

/// The stealth transport impersonates Chrome 145 on Windows
/// (`obscura_net::STEALTH_USER_AGENT`, wreq `Profile::Chrome145`), so a
/// stealth context's identity must be that exact device or the TLS layer
/// and the JS layer disagree.
pub const STEALTH_IDENTITY_INDEX: usize = 2;
pub const STEALTH_TLS_CHROME_MAJOR: u32 = 145;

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
    identity.os == Os::Windows && identity.tls_chrome_major == STEALTH_TLS_CHROME_MAJOR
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
    if let Some(idx) = pinned {
        if let Some(identity) = identity_by_index(idx) {
            if stealth && !tls_matches_stealth(identity) {
                return default_identity(true);
            }
            return identity;
        }
    }
    if let Some(idx) = rotate_candidate {
        if let Some(candidate) = identity_by_index(idx) {
            let tls_major = if stealth {
                STEALTH_TLS_CHROME_MAJOR
            } else {
                candidate.tls_chrome_major
            };
            if rotation_allowed(candidate, tls_major, timezone).is_ok() {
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
///   OBSCURA_ROTATE_PROFILE=1  rotate only to an identity coherent with
///                             the transport TLS profile and timezone
pub fn select_identity(stealth: bool) -> &'static Identity {
    let pinned = std::env::var("OBSCURA_PROFILE")
        .ok()
        .as_deref()
        .map(str::trim)
        .and_then(|s| s.parse::<usize>().ok());
    let rotate_candidate = if pinned.is_none() && env_enabled("OBSCURA_ROTATE_PROFILE") {
        Some(random_index())
    } else {
        None
    };
    resolve_identity(stealth, pinned, rotate_candidate, &effective_timezone())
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
    fn stealth_pin_with_wrong_tls_falls_back() {
        let identity = resolve_identity(true, Some(0), None, "America/New_York");
        assert_eq!(identity.id, "win-chrome145-nvidia");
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
    fn stealth_rotation_only_lands_on_stealth_device() {
        let identity = resolve_identity(true, None, Some(3), "America/New_York");
        assert_eq!(identity.id, "win-chrome145-nvidia");
    }
}
