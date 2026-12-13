//! Coherence-validated browser identity engine (Phase 1 of the Camoufox-feature port).
//!
//! Design rules, from the deep-research report:
//! - One `Identity` drives every surface: UA, UA-CH, TLS profile, screen, GPU,
//!   fonts, timezone, locale, audio. No per-trait randomization.
//! - Identities are whole recorded-device presets, validated before use.
//!   Impossible combinations are rejected, never shipped.
//! - The default selection is a single stable identity. Rotation is opt-in
//!   and only allowed when TLS and timezone match the rotated identity.
//! - Manual overrides that disagree with the identity produce leak warnings.
//!
//! The UA/platform/UA-CH values of the presets intentionally match
//! `crates/obscura-browser/src/profiles.rs` in Obscura so this crate can
//! replace that module without changing the wire identity of existing users.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Windows,
    MacOS,
    Linux,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub width: u32,
    pub height: u32,
    pub avail_width: u32,
    pub avail_height: u32,
    pub color_depth: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gpu {
    pub vendor: &'static str,
    pub renderer: &'static str,
    pub webgl2: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Audio {
    pub sample_rate: u32,
    pub output_latency_ms: u32,
    pub max_channel_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Identity {
    pub id: &'static str,
    pub os: Os,
    pub chrome_major: u32,
    pub user_agent: &'static str,
    pub platform: &'static str,
    pub ua_platform: &'static str,
    pub ua_platform_version: &'static str,
    pub screen: Screen,
    /// Device pixel ratio times 1000 (1000 = 1.0) to keep equality exact.
    pub device_pixel_ratio_milli: u32,
    pub hardware_concurrency: u32,
    /// `navigator.deviceMemory` times 1000 (Chrome reports 250..=8000).
    pub device_memory_milli: u32,
    pub max_touch_points: u32,
    pub gpu: Gpu,
    pub timezone: &'static str,
    pub locale: &'static str,
    pub languages: &'static [&'static str],
    pub audio: Audio,
    /// Chrome major version the TLS ClientHello must impersonate.
    pub tls_chrome_major: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leak {
    UserAgentChromeMismatch { expected: u32 },
    PlatformOsMismatch,
    UaPlatformOsMismatch,
    GpuOsMismatch,
    ScreenAvailExceedsScreen,
    ImplausibleScreen,
    ImplausiblePixelRatio,
    ImplausibleHardwareConcurrency,
    ImplausibleDeviceMemory,
    TimezoneLocaleMismatch,
    /// Transport timezone does not move with the identity during rotation.
    TimezoneTransportMismatch,
    TlsChromeMismatch { identity: u32, tls: u32 },
    LanguagesLocaleMismatch,
}

/// Accept-Language value for a language list (first = locale).
pub fn accept_language_for(languages: &[&str]) -> String {
    let mut out = String::new();
    for (i, lang) in languages.iter().enumerate() {
        if i == 0 {
            out.push_str(lang);
        } else {
            let q = 1.0 - (i as f64) * 0.1;
            out.push_str(&format!(",{};q={:.1}", lang, q));
        }
    }
    out
}

/// Conservative country -> (locale, languages) for geoip coherence.
/// Ambiguous/multilingual countries return None (keep identity locale)
/// rather than guessing a language the exit IP does not imply.
pub fn locale_for_country(code: &str) -> Option<(&'static str, &'static [&'static str])> {
    Some(match code {
        "US" => ("en-US", &["en-US", "en"]),
        "CA" => ("en-CA", &["en-CA", "en"]),
        "GB" => ("en-GB", &["en-GB", "en"]),
        "DE" | "AT" => ("de-DE", &["de-DE", "de", "en"]),
        "FR" => ("fr-FR", &["fr-FR", "fr", "en"]),
        "IN" => ("en-IN", &["en-IN", "en"]),
        "JP" => ("ja-JP", &["ja-JP", "ja", "en"]),
        "AU" => ("en-AU", &["en-AU", "en"]),
        "ES" => ("es-ES", &["es-ES", "es", "en"]),
        "IT" => ("it-IT", &["it-IT", "it", "en"]),
        "NL" => ("nl-NL", &["nl-NL", "nl", "en"]),
        "PL" => ("pl-PL", &["pl-PL", "pl", "en"]),
        "BR" => ("pt-BR", &["pt-BR", "pt", "en"]),
        "MX" => ("es-MX", &["es-MX", "es", "en"]),
        "KR" => ("ko-KR", &["ko-KR", "ko", "en"]),
        _ => return None,
    })
}

/// Languages for an explicit locale (OBSCURA_LOCALE), if recognized.
pub fn languages_for_locale(locale: &str) -> Option<&'static [&'static str]> {
    for code in ["US","CA","GB","DE","FR","IN","JP","AU","ES","IT","NL","PL","BR","MX","KR"] {
        if let Some((loc, langs)) = locale_for_country(code) {
            if loc == locale { return Some(langs); }
        }
    }
    None
}

impl Identity {
    /// Validate internal coherence. An empty result means the identity is
    /// internally consistent and may be used for a browser context.
    pub fn validate(&self) -> Vec<Leak> {
        let mut leaks = Vec::new();

        let ua_marker = format!("Chrome/{}.0.0.0", self.chrome_major);
        if !self.user_agent.contains(&ua_marker) {
            leaks.push(Leak::UserAgentChromeMismatch {
                expected: self.chrome_major,
            });
        }

        let (want_platform, want_ua_platform) = match self.os {
            Os::Windows => ("Win32", "Windows"),
            Os::MacOS => ("MacIntel", "macOS"),
            Os::Linux => ("Linux x86_64", "Linux"),
        };
        if self.platform != want_platform {
            leaks.push(Leak::PlatformOsMismatch);
        }
        if self.ua_platform != want_ua_platform {
            leaks.push(Leak::UaPlatformOsMismatch);
        }

        if !gpu_plausible_for_os(self.os, self.gpu.renderer) {
            leaks.push(Leak::GpuOsMismatch);
        }

        if self.screen.avail_width > self.screen.width
            || self.screen.avail_height > self.screen.height
        {
            leaks.push(Leak::ScreenAvailExceedsScreen);
        }
        if !(800..=7680).contains(&self.screen.width)
            || !(480..=4320).contains(&self.screen.height)
            || !matches!(self.screen.color_depth, 24 | 30)
        {
            leaks.push(Leak::ImplausibleScreen);
        }
        if !(500..=4000).contains(&self.device_pixel_ratio_milli) {
            leaks.push(Leak::ImplausiblePixelRatio);
        }
        if !(2..=64).contains(&self.hardware_concurrency) {
            leaks.push(Leak::ImplausibleHardwareConcurrency);
        }
        if !matches!(self.device_memory_milli, 250 | 500 | 1000 | 2000 | 4000 | 8000) {
            leaks.push(Leak::ImplausibleDeviceMemory);
        }

        if !timezone_locale_pair_ok(self.timezone, self.locale) {
            leaks.push(Leak::TimezoneLocaleMismatch);
        }
        if self.languages.first().copied() != Some(self.locale) {
            leaks.push(Leak::LanguagesLocaleMismatch);
        }

        if self.tls_chrome_major != self.chrome_major {
            leaks.push(Leak::TlsChromeMismatch {
                identity: self.chrome_major,
                tls: self.tls_chrome_major,
            });
        }

        leaks
    }

    pub fn is_coherent(&self) -> bool {
        self.validate().is_empty()
    }

    /// Accept-Language header value derived from the identity, so the header
    /// can never disagree with `navigator.language(s)`.
    pub fn accept_language(&self) -> String {
        accept_language_for(self.languages)
    }

    /// UA-CH brand list. Chromium derives the GREASE brand, its version, and
    /// the brand order deterministically from the Chrome major version
    /// (components/embedder_support/user_agent_utils.cc), so the list is a
    /// pure function of `chrome_major` and can never disagree with the UA.
    pub fn ua_brands(&self) -> Vec<(String, String)> {
        const GREASE_CHARS: [&str; 11] = [" ", "(", ":", "-", ".", "/", ")", ";", "=", "?", "_"];
        const GREASE_VER: [&str; 3] = ["8", "99", "24"];
        const PERMS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
        let seed = self.chrome_major as usize;
        let grease = (
            format!(
                "Not{}A{}Brand",
                GREASE_CHARS[seed % 11],
                GREASE_CHARS[(seed + 1) % 11]
            ),
            GREASE_VER[seed % 3].to_string(),
        );
        let ordered = [
            grease,
            ("Chromium".to_string(), seed.to_string()),
            ("Google Chrome".to_string(), seed.to_string()),
        ];
        let p = PERMS[seed % 6];
        vec![
            ordered[p[0]].clone(),
            ordered[p[1]].clone(),
            ordered[p[2]].clone(),
        ]
    }

    /// Reduced full version matching the frozen UA (`Chrome/<major>.0.0.0`).
    pub fn ua_full_version(&self) -> String {
        format!("{}.0.0.0", self.chrome_major)
    }

    pub fn ua_full_version_list(&self) -> Vec<(String, String)> {
        self.ua_brands()
            .into_iter()
            .map(|(brand, version)| {
                let version = if version.contains('.') {
                    version
                } else {
                    format!("{version}.0.0.0")
                };
                (brand, version)
            })
            .collect()
    }

    /// High-entropy UA-CH architecture. The macOS presets record Apple
    /// silicon devices (their UA string stays the frozen Intel form Chrome
    /// ships on every Mac).
    pub fn ua_architecture(&self) -> &'static str {
        match self.os {
            Os::MacOS => "arm",
            Os::Windows | Os::Linux => "x86",
        }
    }

    pub fn ua_bitness(&self) -> &'static str {
        "64"
    }

    pub fn ua_model(&self) -> &'static str {
        ""
    }

    pub fn ua_mobile(&self) -> bool {
        false
    }

    pub fn ua_wow64(&self) -> bool {
        false
    }

    pub fn ua_form_factors(&self) -> &'static [&'static str] {
        &["Desktop"]
    }
}

fn gpu_plausible_for_os(os: Os, renderer: &str) -> bool {
    match os {
        // ANGLE on Windows reports Direct3D renderers.
        Os::Windows => renderer.contains("Direct3D") || renderer.contains("ANGLE"),
        // macOS Chrome reports Apple/Intel/AMD GPUs via Metal/ANGLE, never D3D.
        Os::MacOS => {
            !renderer.contains("Direct3D")
                && (renderer.contains("Apple")
                    || renderer.contains("Intel")
                    || renderer.contains("AMD")
                    || renderer.contains("Radeon"))
        }
        Os::Linux => renderer.contains("Mesa") || renderer.contains("ANGLE"),
    }
}

fn timezone_locale_pair_ok(timezone: &str, locale: &str) -> bool {
    // Conservative allowlist of common coherent pairings. Extend from the
    // recorded-device dataset; unknown pairs fail closed.
    matches!(
        (timezone, locale),
        ("America/New_York", "en-US")
            | ("America/Chicago", "en-US")
            | ("America/Denver", "en-US")
            | ("America/Los_Angeles", "en-US")
            | ("America/Toronto", "en-CA")
            | ("Europe/London", "en-GB")
            | ("Europe/Berlin", "de-DE")
            | ("Europe/Paris", "fr-FR")
            | ("Asia/Kolkata", "en-IN")
            | ("Asia/Tokyo", "ja-JP")
            | ("Australia/Sydney", "en-AU")
    )
}

const fn screen(w: u32, h: u32, taskbar: u32) -> Screen {
    Screen {
        width: w,
        height: h,
        avail_width: w,
        avail_height: h - taskbar,
        color_depth: 24,
    }
}

/// Recorded-device presets. UA/platform/UA-CH match Obscura's current
/// `PROFILES` table, in the same index order, so `OBSCURA_PROFILE=<index>`
/// keeps its meaning after integration; every other field is filled
/// coherently around them.
pub static IDENTITIES: &[Identity] = &[
    Identity {
        id: "win-chrome143-intel-uhd",
        os: Os::Windows,
        chrome_major: 143,
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36",
        platform: "Win32",
        ua_platform: "Windows",
        ua_platform_version: "10.0.0",
        screen: screen(1920, 1080, 48),
        device_pixel_ratio_milli: 1000,
        hardware_concurrency: 8,
        device_memory_milli: 8000,
        max_touch_points: 0,
        gpu: Gpu {
            vendor: "Google Inc. (Intel)",
            renderer: "ANGLE (Intel, Intel(R) UHD Graphics 620 Direct3D11 vs_5_0 ps_5_0, D3D11)",
            webgl2: true,
        },
        timezone: "America/New_York",
        locale: "en-US",
        languages: &["en-US", "en"],
        audio: Audio { sample_rate: 48000, output_latency_ms: 10, max_channel_count: 2 },
        tls_chrome_major: 143,
    },
    Identity {
        id: "win-chrome144-intel-uhd",
        os: Os::Windows,
        chrome_major: 144,
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/144.0.0.0 Safari/537.36",
        platform: "Win32",
        ua_platform: "Windows",
        ua_platform_version: "10.0.0",
        screen: screen(1920, 1080, 48),
        device_pixel_ratio_milli: 1000,
        hardware_concurrency: 8,
        device_memory_milli: 8000,
        max_touch_points: 0,
        gpu: Gpu {
            vendor: "Google Inc. (Intel)",
            renderer: "ANGLE (Intel, Intel(R) UHD Graphics 620 Direct3D11 vs_5_0 ps_5_0, D3D11)",
            webgl2: true,
        },
        timezone: "America/New_York",
        locale: "en-US",
        languages: &["en-US", "en"],
        audio: Audio { sample_rate: 48000, output_latency_ms: 10, max_channel_count: 2 },
        tls_chrome_major: 144,
    },
    Identity {
        id: "win-chrome145-nvidia",
        os: Os::Windows,
        chrome_major: 145,
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36",
        platform: "Win32",
        ua_platform: "Windows",
        ua_platform_version: "15.0.0",
        screen: screen(2560, 1440, 48),
        device_pixel_ratio_milli: 1000,
        hardware_concurrency: 16,
        device_memory_milli: 8000,
        max_touch_points: 0,
        gpu: Gpu {
            vendor: "Google Inc. (NVIDIA)",
            renderer: "ANGLE (NVIDIA, NVIDIA GeForce RTX 4060 Direct3D11 vs_5_0 ps_5_0, D3D11)",
            webgl2: true,
        },
        timezone: "America/New_York",
        locale: "en-US",
        languages: &["en-US", "en"],
        audio: Audio { sample_rate: 48000, output_latency_ms: 10, max_channel_count: 2 },
        tls_chrome_major: 145,
    },
    Identity {
        id: "win-chrome146-nvidia",
        os: Os::Windows,
        chrome_major: 146,
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.0.0.0 Safari/537.36",
        platform: "Win32",
        ua_platform: "Windows",
        ua_platform_version: "15.0.0",
        screen: screen(2560, 1440, 48),
        device_pixel_ratio_milli: 1000,
        hardware_concurrency: 16,
        device_memory_milli: 8000,
        max_touch_points: 0,
        gpu: Gpu {
            vendor: "Google Inc. (NVIDIA)",
            renderer: "ANGLE (NVIDIA, NVIDIA GeForce RTX 4060 Direct3D11 vs_5_0 ps_5_0, D3D11)",
            webgl2: true,
        },
        timezone: "America/New_York",
        locale: "en-US",
        languages: &["en-US", "en"],
        audio: Audio { sample_rate: 48000, output_latency_ms: 10, max_channel_count: 2 },
        tls_chrome_major: 146,
    },
    Identity {
        id: "mac-chrome143-apple",
        os: Os::MacOS,
        chrome_major: 143,
        user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36",
        platform: "MacIntel",
        ua_platform: "macOS",
        ua_platform_version: "13.6.7",
        screen: screen(1512, 982, 25),
        device_pixel_ratio_milli: 2000,
        hardware_concurrency: 10,
        device_memory_milli: 8000,
        max_touch_points: 0,
        gpu: Gpu {
            vendor: "Google Inc. (Apple)",
            renderer: "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)",
            webgl2: true,
        },
        timezone: "America/Los_Angeles",
        locale: "en-US",
        languages: &["en-US", "en"],
        audio: Audio { sample_rate: 48000, output_latency_ms: 10, max_channel_count: 2 },
        tls_chrome_major: 143,
    },
    Identity {
        id: "mac-chrome144-apple",
        os: Os::MacOS,
        chrome_major: 144,
        user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/144.0.0.0 Safari/537.36",
        platform: "MacIntel",
        ua_platform: "macOS",
        ua_platform_version: "14.4.1",
        screen: screen(1512, 982, 25),
        device_pixel_ratio_milli: 2000,
        hardware_concurrency: 10,
        device_memory_milli: 8000,
        max_touch_points: 0,
        gpu: Gpu {
            vendor: "Google Inc. (Apple)",
            renderer: "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)",
            webgl2: true,
        },
        timezone: "America/Los_Angeles",
        locale: "en-US",
        languages: &["en-US", "en"],
        audio: Audio { sample_rate: 48000, output_latency_ms: 10, max_channel_count: 2 },
        tls_chrome_major: 144,
    },
    Identity {
        id: "mac-chrome145-apple",
        os: Os::MacOS,
        chrome_major: 145,
        user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36",
        platform: "MacIntel",
        ua_platform: "macOS",
        ua_platform_version: "14.5.0",
        screen: screen(1512, 982, 25),
        device_pixel_ratio_milli: 2000,
        hardware_concurrency: 10,
        device_memory_milli: 8000,
        max_touch_points: 0,
        gpu: Gpu {
            vendor: "Google Inc. (Apple)",
            renderer: "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)",
            webgl2: true,
        },
        timezone: "America/Los_Angeles",
        locale: "en-US",
        languages: &["en-US", "en"],
        audio: Audio { sample_rate: 48000, output_latency_ms: 10, max_channel_count: 2 },
        tls_chrome_major: 145,
    },
    Identity {
        id: "mac-chrome146-apple",
        os: Os::MacOS,
        chrome_major: 146,
        user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.0.0.0 Safari/537.36",
        platform: "MacIntel",
        ua_platform: "macOS",
        ua_platform_version: "14.6.0",
        screen: screen(1512, 982, 25),
        device_pixel_ratio_milli: 2000,
        hardware_concurrency: 10,
        device_memory_milli: 8000,
        max_touch_points: 0,
        gpu: Gpu {
            vendor: "Google Inc. (Apple)",
            renderer: "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)",
            webgl2: true,
        },
        timezone: "America/Los_Angeles",
        locale: "en-US",
        languages: &["en-US", "en"],
        audio: Audio { sample_rate: 48000, output_latency_ms: 10, max_channel_count: 2 },
        tls_chrome_major: 146,
    },
];

/// The stable default identity (mirrors Obscura's stable-profile default).
pub fn default_identity() -> &'static Identity {
    &IDENTITIES[0]
}

pub fn identity_by_index(idx: usize) -> Option<&'static Identity> {
    IDENTITIES.get(idx)
}

/// Rotation gate: rotating identities is only coherent when the transport
/// (TLS profile) and timezone move with the identity. Returns the identity
/// to use, or the leaks that forbid rotation.
pub fn rotation_allowed(candidate: &Identity, tls_chrome_major: u32, timezone: &str) -> Result<(), Vec<Leak>> {
    let mut leaks = candidate.validate();
    if candidate.tls_chrome_major != tls_chrome_major {
        leaks.push(Leak::TlsChromeMismatch {
            identity: candidate.chrome_major,
            tls: tls_chrome_major,
        });
    }
    if candidate.timezone != timezone {
        leaks.push(Leak::TimezoneTransportMismatch);
    }
    if leaks.is_empty() {
        Ok(())
    } else {
        Err(leaks)
    }
}

/// Leak warning for a manual User-Agent override that disagrees with the
/// identity (Obscura's current `--user-agent` footgun).
pub fn user_agent_override_warning(identity: &Identity, override_ua: &str) -> Option<Leak> {
    let marker = format!("Chrome/{}.0.0.0", identity.chrome_major);
    if override_ua.contains(&marker) && override_ua == identity.user_agent {
        None
    } else {
        Some(Leak::UserAgentChromeMismatch {
            expected: identity.chrome_major,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_are_coherent() {
        for id in IDENTITIES {
            assert_eq!(id.validate(), Vec::<Leak>::new(), "preset {}", id.id);
        }
    }

    #[test]
    fn default_identity_is_stable_first_preset() {
        assert_eq!(default_identity().id, IDENTITIES[0].id);
    }

    #[test]
    fn windows_identity_with_mac_platform_is_rejected() {
        let mut bad = IDENTITIES[0];
        bad.platform = "MacIntel";
        assert!(bad.validate().contains(&Leak::PlatformOsMismatch));
    }

    #[test]
    fn mac_identity_with_direct3d_gpu_is_rejected() {
        let mut bad = IDENTITIES[6];
        bad.gpu.renderer = "ANGLE (NVIDIA, NVIDIA GeForce RTX 4060 Direct3D11 vs_5_0 ps_5_0, D3D11)";
        assert!(bad.validate().contains(&Leak::GpuOsMismatch));
    }

    #[test]
    fn tls_mismatch_is_rejected() {
        let mut bad = IDENTITIES[0];
        bad.tls_chrome_major = 120;
        assert!(bad.validate().iter().any(|l| matches!(l, Leak::TlsChromeMismatch { .. })));
    }

    #[test]
    fn timezone_locale_mismatch_is_rejected() {
        let mut bad = IDENTITIES[0];
        bad.timezone = "Europe/Berlin";
        assert!(bad.validate().contains(&Leak::TimezoneLocaleMismatch));
    }

    #[test]
    fn avail_larger_than_screen_is_rejected() {
        let mut bad = IDENTITIES[0];
        bad.screen.avail_height = bad.screen.height + 1;
        assert!(bad.validate().contains(&Leak::ScreenAvailExceedsScreen));
    }

    #[test]
    fn ua_brands_match_chromium_grease_for_145() {
        let id = &IDENTITIES[2];
        assert_eq!(
            id.ua_brands(),
            vec![
                ("Not:A-Brand".to_string(), "99".to_string()),
                ("Google Chrome".to_string(), "145".to_string()),
                ("Chromium".to_string(), "145".to_string()),
            ]
        );
        assert_eq!(id.ua_full_version(), "145.0.0.0");
        assert_eq!(id.ua_architecture(), "x86");
        assert_eq!(IDENTITIES[6].ua_architecture(), "arm");
    }

    #[test]
    fn rotation_requires_matching_tls_and_timezone() {
        let cand = &IDENTITIES[2];
        assert!(rotation_allowed(cand, 145, "America/New_York").is_ok());
        assert!(rotation_allowed(cand, 143, "America/New_York").is_err());
        let leaks = rotation_allowed(cand, 145, "Europe/Berlin").unwrap_err();
        assert!(leaks.contains(&Leak::TimezoneTransportMismatch));
    }

    #[test]
    fn ua_override_mismatch_warns() {
        let id = default_identity();
        assert!(user_agent_override_warning(id, id.user_agent).is_none());
        assert!(user_agent_override_warning(id, "Mozilla/5.0 Chrome/120.0.0.0").is_some());
    }

    #[test]
    fn accept_language_matches_languages() {
        assert_eq!(default_identity().accept_language(), "en-US,en;q=0.9");
        assert_eq!(accept_language_for(&["de-DE", "de", "en"]), "de-DE,de;q=0.9,en;q=0.8");
    }

    #[test]
    fn locale_for_country_conservative() {
        assert_eq!(locale_for_country("DE").unwrap().0, "de-DE");
        assert_eq!(locale_for_country("FR").unwrap().0, "fr-FR");
        assert_eq!(locale_for_country("US").unwrap().0, "en-US");
        assert!(locale_for_country("CH").is_none());
        assert!(locale_for_country("XX").is_none());
        assert_eq!(languages_for_locale("fr-FR").unwrap()[0], "fr-FR");
        assert!(languages_for_locale("xx-XX").is_none());
    }
}
