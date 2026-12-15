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
    /// Full build version for UA-CH (`uaFullVersion` / fullVersionList).
    /// Reduced presets carry `<major>.0.0.0`; a full preset carries the
    /// recorded build (and its UA string carries it too).
    pub ua_full_version: &'static str,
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

        // The UA may carry the reduced version (`Chrome/145.0.0.0`) or the
        // full recorded build (`Chrome/156.0.8078.74`); either is coherent
        // as long as the full version's major is the identity major.
        let reduced_marker = format!("Chrome/{}.0.0.0", self.chrome_major);
        let full_marker = format!("Chrome/{}", self.ua_full_version);
        let full_major_ok = self
            .ua_full_version
            .split('.')
            .next()
            .and_then(|major| major.parse::<u32>().ok())
            == Some(self.chrome_major)
            && self.ua_full_version.matches('.').count() == 3;
        if !full_major_ok
            || (!self.user_agent.contains(&reduced_marker)
                && !self.user_agent.contains(&full_marker))
        {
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

        // The TLS transport may lag the identity (the newest wreq profile
        // is older than the newest Chrome): a ClientHello from an older
        // Chrome than the UA claims is plausible, the reverse is not.
        if self.tls_chrome_major > self.chrome_major {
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

    /// Whether the TLS transport belongs to the same ClientHello cohort
    /// as the claimed Chrome major. Chrome 152 added the trust_anchors
    /// extension (JA4 extension count 16 -> 17), so an identity at or
    /// above 152 riding a pre-152 transport is a server-visible
    /// contradiction even though the profile exists. This is a warning
    /// surface, not a validate() gate: the 156 preset deliberately rides
    /// the 148 transport as a diagnostic A/B arm.
    pub fn tls_cohort_coherent(&self) -> bool {
        !(self.chrome_major >= 152 && self.tls_chrome_major < 152)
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

    pub fn ua_full_version_list(&self) -> Vec<(String, String)> {
        self.ua_brands()
            .into_iter()
            .map(|(brand, version)| {
                let version = if brand == "Chromium" || brand == "Google Chrome" {
                    self.ua_full_version.to_string()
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
        ua_full_version: "143.0.0.0",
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
        ua_full_version: "144.0.0.0",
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
        ua_full_version: "145.0.0.0",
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
        ua_full_version: "146.0.0.0",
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
        ua_full_version: "143.0.0.0",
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
        ua_full_version: "144.0.0.0",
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
        ua_full_version: "145.0.0.0",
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
        ua_full_version: "146.0.0.0",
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
    // Index 8: full-version Chrome 156 on the same recorded Windows device
    // as index 2. The UA carries the full build, UA-CH reports it as
    // uaFullVersion, and the TLS transport uses the closest wreq profile
    // (Chrome 148) because no 156 profile exists yet. Opt-in only via
    // OBSCURA_STEALTH_IDENTITY / OBSCURA_PROFILE=8; defaults stay on 145.
    Identity {
        id: "win-chrome156-nvidia",
        os: Os::Windows,
        chrome_major: 156,
        ua_full_version: "156.0.8078.74",
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.8078.74 Safari/537.36",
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
        tls_chrome_major: 148,
    },
    // Index 9: reduced Chrome 148 on the same recorded Windows device.
    // Newest identity whose TLS transport profile matches exactly and
    // stays in the pre-152 JA4 cohort; the A/B arm that isolates "newer
    // within the coherent cohort" from the 156 arm's JA4 lag. Opt-in
    // only; the default stays 145 until A/B evidence says otherwise.
    Identity {
        id: "win-chrome148-nvidia",
        os: Os::Windows,
        chrome_major: 148,
        ua_full_version: "148.0.0.0",
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/148.0.0.0 Safari/537.36",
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
        tls_chrome_major: 148,
    },
];

/// Honest sparse identity (`--identity honest` / `OBSCURA_IDENTITY=honest`):
/// no Chrome impersonation at all. The UA names Obscura and its version,
/// the platform is the host class Obscura actually runs on, and the
/// surfaces a sparse engine would not have (UA-CH, plugins, WebGL, ...)
/// are absent rather than fabricated. See the context/page/net wiring.
pub fn honest_user_agent() -> String {
    format!("Obscura/{}", env!("CARGO_PKG_VERSION"))
}

pub const HONEST_PLATFORM: &str = "Linux x86_64";

/// True when `OBSCURA_IDENTITY=honest` is set in the environment.
pub fn honest_identity_from_env() -> bool {
    std::env::var("OBSCURA_IDENTITY")
        .map(|value| value.trim().eq_ignore_ascii_case("honest"))
        .unwrap_or(false)
}

/// Diagnostic surface overrides (`OBSCURA_DIAG_*`), gated and off by
/// default. Round13 SG_SS-length oracle: vary the guard-read values
/// (hardwareConcurrency, screen/avail, inner size, timezone) one arm at
/// a time to learn whether the payload delta is values or surface
/// integrity. `OBSCURA_DIAG_MOLI=1` applies the passing Moli capture's
/// exact values (hw 4, screen/avail/inner 1920x1080, UTC, empty WebGL
/// vendor/renderer -- the one guard-adjacent surface the round13/14
/// preset did not actually reproduce); individual variables win over
/// the preset. These deliberately break identity coherence, so they
/// must never become defaults. Extra one-arm knobs for the remaining
/// guard-read values: OBSCURA_DIAG_DEVICE_MEMORY (GiB),
/// OBSCURA_DIAG_DPR, OBSCURA_DIAG_WEBGL=empty|identity,
/// OBSCURA_DIAG_DOWNLINK (Mbps), OBSCURA_DIAG_RTT (ms).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiagOverrides {
    pub hardware_concurrency: Option<u32>,
    pub screen: Option<(u32, u32)>,
    pub avail: Option<(u32, u32)>,
    pub inner: Option<(u32, u32)>,
    pub timezone: Option<String>,
    pub device_memory_milli: Option<u32>,
    pub device_pixel_ratio_milli: Option<u32>,
    pub webgl_empty: Option<bool>,
    pub connection_downlink_milli: Option<u32>,
    pub connection_rtt_ms: Option<u32>,
}

impl DiagOverrides {
    pub fn is_active(&self) -> bool {
        self.hardware_concurrency.is_some()
            || self.screen.is_some()
            || self.avail.is_some()
            || self.inner.is_some()
            || self.timezone.is_some()
            || self.device_memory_milli.is_some()
            || self.device_pixel_ratio_milli.is_some()
            || self.webgl_empty.is_some()
            || self.connection_downlink_milli.is_some()
            || self.connection_rtt_ms.is_some()
    }
}

fn diag_size(value: &str) -> Option<(u32, u32)> {
    let (w, h) = value.trim().split_once(['x', 'X'])?;
    let w: u32 = w.trim().parse().ok()?;
    let h: u32 = h.trim().parse().ok()?;
    (w > 0 && h > 0 && w <= 16384 && h <= 16384).then_some((w, h))
}

/// Pure parse, split from env reading so it is testable. `get` returns
/// the raw value for a variable name.
pub fn parse_diag_overrides(get: impl Fn(&str) -> Option<String>) -> DiagOverrides {
    let mut diag = DiagOverrides::default();
    if matches!(
        get("OBSCURA_DIAG_MOLI").as_deref().map(str::trim),
        Some("1") | Some("true") | Some("yes") | Some("on")
    ) {
        diag.hardware_concurrency = Some(4);
        diag.screen = Some((1920, 1080));
        diag.avail = Some((1920, 1080));
        diag.inner = Some((1920, 1080));
        diag.timezone = Some("UTC".to_string());
        diag.webgl_empty = Some(true);
    }
    if let Some(hw) = get("OBSCURA_DIAG_HW")
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|hw| (1..=256).contains(hw))
    {
        diag.hardware_concurrency = Some(hw);
    }
    if let Some(size) = get("OBSCURA_DIAG_SCREEN").as_deref().and_then(diag_size) {
        diag.screen = Some(size);
    }
    if let Some(size) = get("OBSCURA_DIAG_AVAIL").as_deref().and_then(diag_size) {
        diag.avail = Some(size);
    }
    if let Some(size) = get("OBSCURA_DIAG_INNER").as_deref().and_then(diag_size) {
        diag.inner = Some(size);
    }
    if let Some(tz) = get("OBSCURA_DIAG_TZ").filter(|v| !v.trim().is_empty()) {
        diag.timezone = Some(tz.trim().to_string());
    }
    let milli = |name: &str, max: f64| {
        get(name)
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite() && *v > 0.0 && *v <= max)
            .map(|v| (v * 1000.0).round() as u32)
    };
    diag.device_memory_milli = milli("OBSCURA_DIAG_DEVICE_MEMORY", 64.0)
        .or(diag.device_memory_milli);
    diag.device_pixel_ratio_milli = milli("OBSCURA_DIAG_DPR", 8.0)
        .or(diag.device_pixel_ratio_milli);
    diag.connection_downlink_milli = milli("OBSCURA_DIAG_DOWNLINK", 10000.0)
        .or(diag.connection_downlink_milli);
    if let Some(rtt) = get("OBSCURA_DIAG_RTT")
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|rtt| *rtt <= 10000)
    {
        diag.connection_rtt_ms = Some(rtt);
    }
    match get("OBSCURA_DIAG_WEBGL").as_deref().map(str::trim) {
        Some("empty") => diag.webgl_empty = Some(true),
        Some("identity") => diag.webgl_empty = Some(false),
        _ => {}
    }
    diag
}

/// Process-wide diagnostic overrides from the environment, read once.
pub fn diag_overrides() -> &'static DiagOverrides {
    static DIAG: std::sync::OnceLock<DiagOverrides> = std::sync::OnceLock::new();
    DIAG.get_or_init(|| parse_diag_overrides(|name| std::env::var(name).ok()))
}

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
    if override_ua == identity.user_agent {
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
    fn tls_newer_than_identity_is_rejected_but_older_is_coherent() {
        let mut bad = IDENTITIES[0];
        bad.tls_chrome_major = bad.chrome_major + 1;
        assert!(bad.validate().iter().any(|l| matches!(l, Leak::TlsChromeMismatch { .. })));
        // The transport may lag the identity (Chrome 156 identity on the
        // Chrome 148 wreq profile is the shipped example).
        let mut lagging = IDENTITIES[8];
        assert_eq!(lagging.tls_chrome_major, 148);
        assert!(lagging.validate().is_empty());
        lagging.tls_chrome_major = 120;
        assert!(lagging.validate().is_empty());
        // validate() permits the lag so the diagnostic arm can run, but
        // the cohort check must still name it incoherent: arbitrary TLS
        // lag across the 152 trust_anchors boundary is not plausible.
        assert!(!lagging.tls_cohort_coherent());
    }

    #[test]
    fn chrome156_full_preset_is_coherent_with_grease_v8() {
        let id = &IDENTITIES[8];
        assert_eq!(id.id, "win-chrome156-nvidia");
        assert!(id.user_agent.contains("Chrome/156.0.8078.74"));
        assert_eq!(id.ua_full_version, "156.0.8078.74");
        assert_eq!(id.ua_platform_version, "15.0.0");
        assert_eq!(
            id.ua_brands(),
            vec![
                ("Not:A-Brand".to_string(), "8".to_string()),
                ("Chromium".to_string(), "156".to_string()),
                ("Google Chrome".to_string(), "156".to_string()),
            ]
        );
        assert_eq!(
            id.ua_full_version_list(),
            vec![
                ("Not:A-Brand".to_string(), "8.0.0.0".to_string()),
                ("Chromium".to_string(), "156.0.8078.74".to_string()),
                ("Google Chrome".to_string(), "156.0.8078.74".to_string()),
            ]
        );
        assert!(rotation_allowed(id, 148, "America/New_York").is_ok());
        assert!(rotation_allowed(id, 145, "America/New_York").is_err());
    }

    #[test]
    fn chrome148_preset_is_tls_cohort_coherent() {
        let id = &IDENTITIES[9];
        assert_eq!(id.id, "win-chrome148-nvidia");
        assert!(id.user_agent.contains("Chrome/148.0.0.0"));
        assert_eq!(id.tls_chrome_major, 148);
        assert!(id.tls_cohort_coherent());
        assert!(id.validate().is_empty());
        // Chromium GREASE formula output for 148. NOTE: not yet
        // verified against a real Chrome 148 capture; the A/B run must
        // capture sec-ch-ua before treating this arm as evidence.
        assert_eq!(
            id.ua_brands(),
            vec![
                ("Google Chrome".to_string(), "148".to_string()),
                ("Not/A)Brand".to_string(), "99".to_string()),
                ("Chromium".to_string(), "148".to_string()),
            ]
        );
        assert!(IDENTITIES[2].tls_cohort_coherent());
        assert!(!IDENTITIES[8].tls_cohort_coherent());
    }

    #[test]
    fn honest_user_agent_names_obscura_and_version() {
        let ua = honest_user_agent();
        assert!(ua.starts_with("Obscura/"), "{ua}");
        assert!(!ua.contains("Chrome/"));
        assert_eq!(HONEST_PLATFORM, "Linux x86_64");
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
        assert_eq!(id.ua_full_version, "145.0.0.0");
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
    fn diag_overrides_parse_preset_and_individual_wins() {
        let none = parse_diag_overrides(|_| None);
        assert!(!none.is_active());
        let moli = parse_diag_overrides(|name| match name {
            "OBSCURA_DIAG_MOLI" => Some("1".to_string()),
            "OBSCURA_DIAG_HW" => Some("8".to_string()),
            "OBSCURA_DIAG_SCREEN" => Some("garbage".to_string()),
            _ => None,
        });
        assert!(moli.is_active());
        assert_eq!(moli.hardware_concurrency, Some(8));
        assert_eq!(moli.screen, Some((1920, 1080)));
        assert_eq!(moli.avail, Some((1920, 1080)));
        assert_eq!(moli.inner, Some((1920, 1080)));
        assert_eq!(moli.timezone.as_deref(), Some("UTC"));
        let single = parse_diag_overrides(|name| match name {
            "OBSCURA_DIAG_INNER" => Some("1280x720".to_string()),
            "OBSCURA_DIAG_TZ" => Some(" Europe/Berlin ".to_string()),
            _ => None,
        });
        assert_eq!(single.inner, Some((1280, 720)));
        assert_eq!(single.timezone.as_deref(), Some("Europe/Berlin"));
        assert_eq!(single.hardware_concurrency, None);
        assert_eq!(moli.webgl_empty, Some(true));
        let arms = parse_diag_overrides(|name| match name {
            "OBSCURA_DIAG_MOLI" => Some("1".to_string()),
            "OBSCURA_DIAG_WEBGL" => Some("identity".to_string()),
            "OBSCURA_DIAG_DEVICE_MEMORY" => Some("4".to_string()),
            "OBSCURA_DIAG_DPR" => Some("1.25".to_string()),
            "OBSCURA_DIAG_DOWNLINK" => Some("1.5".to_string()),
            "OBSCURA_DIAG_RTT" => Some("100".to_string()),
            _ => None,
        });
        assert_eq!(arms.webgl_empty, Some(false));
        assert_eq!(arms.device_memory_milli, Some(4000));
        assert_eq!(arms.device_pixel_ratio_milli, Some(1250));
        assert_eq!(arms.connection_downlink_milli, Some(1500));
        assert_eq!(arms.connection_rtt_ms, Some(100));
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
