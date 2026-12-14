#[cfg(feature = "stealth")]
use std::collections::HashMap;
#[cfg(feature = "stealth")]
use std::error::Error;
#[cfg(feature = "stealth")]
use std::sync::Arc;
#[cfg(feature = "stealth")]
use std::time::Duration;

#[cfg(feature = "stealth")]
use futures_util::StreamExt;
#[cfg(feature = "stealth")]
use tokio::sync::RwLock;
#[cfg(feature = "stealth")]
use url::Url;

#[cfg(feature = "stealth")]
use crate::client::{
    chrome_client_hints, cors_required, env_allows_private_network, error_chain, request_error, fetch_file_url, is_forbidden_ip,
    priority_for_resource_type, redirect_taints_origin, request_fetch_site, request_origin_header,
    request_referrer, response_cache_lifetime, response_too_large,
    same_site_context, serialized_request_origin, sort_header_pairs, sorted_header_entries,
    validate_cors_response, validate_request_mode,
    validate_url, CallbackRegistry, InFlightGuard, ObscuraNetError, RequestInfo, RequestMode,
    BodyReadFailure, ResourceCacheKey, ResourceLoaderState, ResourceRequest, ResourceType,
    Response, SharedFetchLeader, SharedFetchOutcome, SsrfGuardResolver,
};
#[cfg(feature = "stealth")]
use crate::client_hints::AcceptChStore;
#[cfg(feature = "stealth")]
use crate::cookies::{CookieJar, SameSiteContext};

/// The wreq half of [`SsrfGuardResolver`]. `validate_url` only inspects the
/// host *string*, so on its own it lets a public name that resolves inward
/// straight through — the reqwest client closes that with a `dns_resolver`, and
/// until this impl existed the stealth client did not, which made `--stealth` a
/// downgrade in protection rather than only a change of fingerprint. The
/// deny-set is shared, so the two transports cannot drift apart.
#[cfg(feature = "stealth")]
impl wreq::dns::Resolve for SsrfGuardResolver {
    fn resolve(&self, name: wreq::dns::Name) -> wreq::dns::Resolving {
        let allow = self.allow_private || env_allows_private_network();
        let host = name.as_str().to_string();
        Box::pin(async move {
            let addrs: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await
                .map_err(|e| -> Box<dyn Error + Send + Sync> { Box::new(e) })?
                .collect();
            if !allow {
                if let Some(bad) = addrs.iter().find(|sa| is_forbidden_ip(sa.ip())) {
                    return Err(ObscuraNetError::Blocked(format!(
                        "SSRF blocked: '{}' resolves to forbidden address {}",
                        host,
                        bad.ip()
                    )).into());
                }
            }
            let iter: wreq::dns::Addrs = Box::new(addrs.into_iter());
            Ok(iter)
        })
    }
}

#[cfg(feature = "stealth")]
pub const STEALTH_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36";

// The wreq emulation (Profile::Chrome145, Platform::Windows) sends this exact
// UA and sec-ch-ua-platform "Windows" on the wire. navigator has to report the
// same identity, otherwise the TLS/HTTP layer and the JS layer disagree and a
// site cross-checks the mismatch as a bot signal.
#[cfg(feature = "stealth")]
pub const STEALTH_NAVIGATOR_PLATFORM: &str = "Win32";
#[cfg(feature = "stealth")]
pub const STEALTH_UA_PLATFORM: &str = "Windows";
#[cfg(feature = "stealth")]
pub const STEALTH_UA_PLATFORM_VERSION: &str = "15.0.0";

/// Newest Chrome major with a wreq emulation profile.
#[cfg(feature = "stealth")]
pub const WREQ_MAX_CHROME_MAJOR: u32 = 148;

/// The wreq profile major closest to (never newer than) an identity's
/// TLS major: exact inside the available range, clamped at both ends.
/// A Chrome 156 identity therefore rides the Chrome 148 profile.
#[cfg(feature = "stealth")]
pub fn stealth_transport_major(identity_tls_major: u32) -> u32 {
    identity_tls_major.clamp(143, WREQ_MAX_CHROME_MAJOR)
}

#[cfg(feature = "stealth")]
fn wreq_profile_for_major(major: u32) -> wreq_util::Profile {
    match stealth_transport_major(major) {
        143 => wreq_util::Profile::Chrome143,
        144 => wreq_util::Profile::Chrome144,
        146 => wreq_util::Profile::Chrome146,
        147 => wreq_util::Profile::Chrome147,
        148 => wreq_util::Profile::Chrome148,
        _ => wreq_util::Profile::Chrome145,
    }
}

/// Which Chrome header-order table a request uses. The wreq emulation
/// defaults alone order headers sec-ch-ua*, user-agent, sec-fetch-dest/mode/
/// site, accept, accept-encoding, accept-language, priority, and every
/// request header we add (upgrade-insecure-requests, sec-fetch-user, referer,
/// cookie, origin, content-type, opted-in hints) appends after `priority`.
/// Real Chrome interleaves all of those, so each request carries an
/// `orig_headers` table and wreq sorts the wire headers into it (HTTP/2 by
/// lowercase name; HTTP/1.1 also takes the casing below, which is Chrome's:
/// Title-Case standard headers, lowercase sec-ch-ua*/priority). Headers not
/// in the table (script-set custom headers) keep their relative order after
/// `priority`. Slots for headers a given request does not send are inert.
#[cfg(feature = "stealth")]
#[derive(Clone, Copy)]
enum HeaderOrder {
    Navigation,
    Subresource,
    Scripted,
}

#[cfg(feature = "stealth")]
fn chrome_orig_headers(order: HeaderOrder) -> wreq::header::OrigHeaderMap {
    // Shared opening: transport headers, cache-mode headers, the low-entropy
    // client hints plus the high-entropy group an Accept-CH opt-in adds
    // right after sec-ch-ua-platform, then Authorization.
    const HEAD: &[&str] = &[
        "Host", "Connection", "Content-Length", "Pragma", "Cache-Control",
        "sec-ch-prefers-color-scheme",
        "sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-platform",
        "sec-ch-ua-arch", "sec-ch-ua-bitness", "sec-ch-ua-form-factors",
        "sec-ch-ua-full-version", "sec-ch-ua-full-version-list",
        "sec-ch-ua-model",
        "sec-ch-ua-platform-version", "sec-ch-ua-wow64", "Authorization",
    ];
    // Navigation (document/iframe, incl. form POST): upgrade-insecure-
    // requests before the UA, accept before the sec-fetch group, referer
    // after sec-fetch-dest.
    const NAVIGATION: &[&str] = &[
        "Origin", "Content-Type", "Upgrade-Insecure-Requests", "User-Agent",
        "Accept", "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-User",
        "Sec-Fetch-Dest", "Referer",
    ];
    // Subresources (script/style/image/font): no upgrade-insecure-requests
    // or sec-fetch-user; origin/referer sit between accept and sec-fetch.
    const SUBRESOURCE: &[&str] = &[
        "User-Agent", "Accept", "Origin", "Referer",
        "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-Dest",
    ];
    // Scripted fetch/XHR: content-type after the UA, origin after accept,
    // referer after sec-fetch-dest.
    const SCRIPTED: &[&str] = &[
        "User-Agent", "Content-Type", "Accept", "Origin",
        "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-Dest", "Referer",
    ];
    const TAIL: &[&str] = &[
        "Sec-Fetch-Storage-Access", "Range", "If-Range", "If-None-Match",
        "If-Modified-Since", "Accept-Encoding", "Accept-Language", "DNT",
        "downlink", "rtt", "Cookie", "priority",
    ];
    let middle = match order {
        HeaderOrder::Navigation => NAVIGATION,
        HeaderOrder::Subresource => SUBRESOURCE,
        HeaderOrder::Scripted => SCRIPTED,
    };
    let mut map = wreq::header::OrigHeaderMap::with_capacity(HEAD.len() + middle.len() + TAIL.len());
    for name in HEAD.iter().chain(middle).chain(TAIL) {
        map.insert(*name);
    }
    map
}

#[cfg(feature = "stealth")]
fn is_tracker_blocked(url: &Url, block_trackers: bool) -> bool {
    block_trackers && url.host_str().is_some_and(crate::blocklist::is_blocked)
}

#[cfg(feature = "stealth")]
fn wreq_response_header_value<'a>(
    headers: &'a wreq::header::HeaderMap,
    name: &'static str,
    url: &Url,
) -> Result<Option<&'a str>, ObscuraNetError> {
    let mut values = headers.get_all(name).iter();
    let Some(first) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() {
        return Err(ObscuraNetError::Cors(format!(
            "{} returned multiple {} headers",
            url, name
        )));
    }
    first.to_str().map(Some).map_err(|_| {
        ObscuraNetError::Cors(format!("{} returned an invalid {} header", url, name))
    })
}

#[cfg(feature = "stealth")]
fn validate_wreq_cors_response(
    request: &ResourceRequest,
    target: &Url,
    serialized_origin: &str,
    headers: &wreq::header::HeaderMap,
) -> Result<(), ObscuraNetError> {
    if !cors_required(request, target) {
        return Ok(());
    }
    let allow_origin =
        wreq_response_header_value(headers, "access-control-allow-origin", target)?;
    let allow_credentials =
        wreq_response_header_value(headers, "access-control-allow-credentials", target)?;
    validate_cors_response(
        request,
        target,
        serialized_origin,
        allow_origin,
        allow_credentials,
    )
}

#[cfg(feature = "stealth")]
async fn read_wreq_body_limited(
    response: wreq::Response,
    url: &Url,
    limit: usize,
) -> Result<Vec<u8>, ObscuraNetError> {
    let mut body = Vec::new();
    read_wreq_body_into(response, url, limit, &mut body).await.map_err(|failure| failure.error)?;
    Ok(body)
}

#[cfg(feature = "stealth")]
async fn read_wreq_body_into(
    response: wreq::Response,
    url: &Url,
    limit: usize,
    body: &mut Vec<u8>,
) -> Result<(), BodyReadFailure> {
    if response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
        .is_some_and(|length| length > limit as u64)
    {
        return Err(BodyReadFailure::failed(response_too_large(url, limit)));
    }

    let capacity = response
        .content_length()
        .and_then(|length| usize::try_from(length).ok())
        .unwrap_or(0)
        .min(limit);
    let stream = response.bytes_stream();
    futures_util::pin_mut!(stream);
    body.reserve_exact(capacity);
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| {
            BodyReadFailure {
                timeout: error.is_timeout(),
                error: ObscuraNetError::Network(format!("Failed to read body: {}", error_chain(&error))),
            }
        })?;
        if chunk.len() > limit.saturating_sub(body.len()) {
            return Err(BodyReadFailure::failed(response_too_large(url, limit)));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(())
}

#[cfg(feature = "stealth")]
async fn send_get_with_connection_reset_retry(
    request: wreq::RequestBuilder,
    url: &Url,
) -> Result<wreq::Response, wreq::Error> {
    let retry = request.try_clone();
    match request.send().await {
        Err(error) if error.is_connection_reset() => {
            let Some(retry) = retry else {
                return Err(error);
            };
            tracing::debug!(%url, "retrying GET after connection reset");
            retry.send().await
        }
        result => result,
    }
}

#[cfg(feature = "stealth")]
pub struct StealthHttpClient {
    client: wreq::Client,
    allow_private_network: bool,
    /// Lets `fetch_file_url` read local files. Off by default.
    pub allow_file_access: bool,
    pub block_trackers: bool,
    pub cookie_jar: Arc<CookieJar>,
    pub extra_headers: RwLock<HashMap<String, String>>,
    pub in_flight: Arc<std::sync::atomic::AtomicU32>,
    user_agent: Option<String>,
    user_agent_hints: Option<(String, String)>,
    /// TLS profile major this client was built with (for tests/reporting).
    pub transport_major: u32,
    /// Identity UA-CH values the UA string cannot carry.
    pub ua_platform_version: Option<String>,
    pub ua_full_version: Option<String>,
    /// Accept-Language matching the effective locale; the wreq emulation
    /// default is en-US regardless of identity/geoip locale.
    pub accept_language: RwLock<String>,
    /// Per-origin Accept-CH/Critical-CH opt-ins learned from responses.
    accept_ch: AcceptChStore,
    /// Same bounded cache + in-flight coalescing the reqwest path uses
    /// (256 entries / 32 MiB, see client.rs). Per stealth client, which is
    /// per page/context, so entries never cross contexts.
    resource_loader: std::sync::Mutex<ResourceLoaderState>,
}

/// Scripted fetch exposes these headers before consuming the bounded body.
#[cfg(feature = "stealth")]
pub struct StealthResponseHeaders {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: futures_util::future::BoxFuture<'static, Result<Vec<u8>, ObscuraNetError>>,
}

#[cfg(feature = "stealth")]
impl StealthHttpClient {
    pub fn new(cookie_jar: Arc<CookieJar>) -> Self {
        Self::with_proxy(cookie_jar, None, false)
    }

    pub fn with_proxy(
        cookie_jar: Arc<CookieJar>,
        proxy_url: Option<&str>,
        allow_private_network: bool,
    ) -> Self {
        Self::with_proxy_and_transport_major(cookie_jar, proxy_url, allow_private_network, 145)
    }

    /// Stealth client whose TLS/HTTP2 emulation follows the identity's
    /// TLS major (clamped to the newest wreq profile). The caller pairs
    /// it with `with_user_agent(identity UA)` so the wire UA and client
    /// hints name the identity, not the transport profile.
    pub fn with_proxy_and_transport_major(
        cookie_jar: Arc<CookieJar>,
        proxy_url: Option<&str>,
        allow_private_network: bool,
        transport_major: u32,
    ) -> Self {
        let emulation_opts = wreq_util::Emulation::builder()
            .profile(wreq_profile_for_major(transport_major))
            .platform(wreq_util::Platform::Windows)
            .build();

        let mut builder = wreq::Client::builder()
            .emulation(emulation_opts)
            // Read a folded header line (obs-fold) as Chrome does instead of
            // failing the response. Set after `emulation()`, which overwrites
            // `http1_options`; the Chrome profile leaves them unset.
            .http1_options(
                wreq::http1::Http1Options::builder()
                    .allow_obsolete_multiline_headers_in_responses(true)
                    .build(),
            )
            .timeout(Duration::from_secs(30))
            // SSRF guard: reject hostnames that resolve to a private/loopback
            // IP. Use the same opt-in as the `validate_url` calls below so
            // `--allow-private-network` reaches this transport (#793); the
            // resolver still honours OBSCURA_ALLOW_PRIVATE_NETWORK on its own.
            .dns_resolver(Arc::new(SsrfGuardResolver::new(allow_private_network)))
            .redirect(wreq::redirect::Policy::none());

        // Honor SSL_CERT_FILE / SSL_CERT_DIR in the stealth client too.
        //
        // `client.rs` (the reqwest path) already reads these via `configured_root_paths()` and
        // feeds `add_root_certificate`, so a private CA works there. This client did not, which
        // made the *better-fingerprinted* transport the only one unable to reach hosts behind a
        // private/national CA (measured against a Brazilian government portal whose leaf is
        // issued by an ICP-Brasil intermediate: `--stealth` failed with CERTIFICATE_VERIFY_FAILED
        // while the reqwest path, with SSL_CERT_FILE set, completed the handshake).
        //
        // Two deliberate constraints:
        //
        // 1. `tls_cert_store` is used, NOT `tls_options`. `emulation()` overwrites `tls_options`
        //    wholesale ("This will overwrite the existing configuration"), so setting TLS options
        //    here would silently discard the Chrome fingerprint — the whole point of this client.
        //    `tls_cert_store` is a separate field on the config and composes with emulation.
        //
        // 2. Opt-in only. Supplying a store REPLACES the webpki roots (see `set_cert_store` in
        //    `tls/conn/ext.rs`), it does not add to them. Applying it unconditionally would break
        //    every ordinary site whenever the bundle is incomplete. With neither variable set,
        //    behaviour is byte-for-byte what it was before.
        if crate::client::custom_cert_store_requested(
            std::env::var_os("SSL_CERT_FILE").as_deref(),
            std::env::var_os("SSL_CERT_DIR").as_deref(),
        ) {
            match wreq::tls::trust::CertStore::builder().set_default_paths().build() {
                Ok(store) => builder = builder.tls_cert_store(store),
                Err(error) => tracing::warn!(
                    %error,
                    "SSL_CERT_FILE/SSL_CERT_DIR set but the certificate store failed to build; \
                     continuing with the default roots"
                ),
            }
        }

        if let Some(proxy) = proxy_url {
            // Fail closed: a configured proxy that does not parse must never
            // silently fall back to a direct connection (real-IP leak).
            let p = wreq::Proxy::all(proxy).unwrap_or_else(|_| {
                panic!("invalid proxy URL configured; refusing to connect directly")
            });
            builder = builder.proxy(p);
        }

        let client = builder.build().expect("failed to build wreq stealth client");

        StealthHttpClient {
            client,
            allow_private_network,
            allow_file_access: false,
            block_trackers: crate::blocklist::tracker_blocking_from_env(),
            cookie_jar,
            extra_headers: RwLock::new(HashMap::new()),
            in_flight: Arc::new(std::sync::atomic::AtomicU32::new(0)),
            user_agent: None,
            user_agent_hints: None,
            transport_major: stealth_transport_major(transport_major),
            ua_platform_version: None,
            ua_full_version: None,
            accept_language: RwLock::new("en-US,en;q=0.9".to_string()),
            accept_ch: AcceptChStore::default(),
            resource_loader: std::sync::Mutex::new(ResourceLoaderState::default()),
        }
    }

    /// Overrides the emulation's User-Agent for every request. This is
    /// both the `--user-agent` override and the identity UA when the
    /// identity is not the transport profile's own (Chrome 156 on the
    /// Chrome 148 profile). `None` keeps the emulation UA untouched. A
    /// non-Chrome UA gets no generated client hints.
    pub fn with_user_agent(mut self, user_agent: Option<String>) -> Self {
        self.user_agent_hints = user_agent.as_deref().and_then(chrome_client_hints);
        self.user_agent = user_agent;
        self
    }

    /// Identity UA-CH values (platform version, full build) for
    /// Accept-CH high-entropy hints.
    pub fn with_ua_ch_values(
        mut self,
        ua_platform_version: Option<String>,
        ua_full_version: Option<String>,
    ) -> Self {
        self.ua_platform_version = ua_platform_version;
        self.ua_full_version = ua_full_version;
        self
    }

    /// Idle cache shrink, mirroring `ObscuraHttpClient::shrink_resource_cache`.
    pub fn shrink_resource_cache(&self, max_bytes: usize) -> usize {
        self.resource_loader.lock().unwrap().cache.shrink_to(max_bytes)
    }

    /// Browser-generated requests use the same identity as navigation.
    pub async fn user_agent(&self) -> String {
        self.extra_headers.read().await.iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("user-agent"))
            .map(|(_, value)| value.as_str())
            .or(self.user_agent.as_deref())
            .unwrap_or(STEALTH_USER_AGENT).to_string()
    }

    pub async fn fetch(&self, url: &Url) -> Result<Response, ObscuraNetError> {
        self.fetch_with_callbacks(url, None).await
    }

    pub async fn fetch_with_callbacks(
        &self,
        url: &Url,
        callbacks: Option<&CallbackRegistry>,
    ) -> Result<Response, ObscuraNetError> {
        self.fetch_with_profile(url, ResourceRequest::navigation(), callbacks)
            .await
    }

    pub async fn fetch_resource_with_callbacks(
        &self,
        url: &Url,
        request: ResourceRequest,
        callbacks: Option<&CallbackRegistry>,
    ) -> Result<Response, ObscuraNetError> {
        self.fetch_with_profile(url, request, callbacks).await
    }

    /// Continue an intercepted subresource with request-local overrides.
    pub async fn fetch_resource_request_with_callbacks(
        &self, url: &Url, request: ResourceRequest, method: &str,
        body: Option<Vec<u8>>, headers: Option<HashMap<String, String>>,
        callbacks: Option<&CallbackRegistry>,
    ) -> Result<Response, ObscuraNetError> {
        self.fetch_request(url, request, callbacks, method, body, headers).await
    }

    async fn fetch_with_profile(
        &self,
        url: &Url,
        request: ResourceRequest,
        callbacks: Option<&CallbackRegistry>,
    ) -> Result<Response, ObscuraNetError> {
        // Cache + coalescing, mirroring the reqwest path: identical
        // cacheable subresources share one in-flight request and later loads
        // reuse the stored response. Navigation, intercepted continuations
        // and scripted fetch bypass this (they call fetch_request /
        // send_single directly), exactly as on the reqwest path.
        let Some(cache_key) = self.resource_cache_key(url, &request).await else {
            return self.fetch_request(url, request, callbacks, "GET", None, None).await;
        };

        enum Acquisition {
            Cached(Response),
            Follower(tokio::sync::watch::Receiver<Option<SharedFetchOutcome>>),
            Leader(tokio::sync::watch::Sender<Option<SharedFetchOutcome>>),
        }
        // Cache lookup and leader election are one critical section, as in
        // client.rs, so a request cannot miss, pause, and install a second
        // leader after the first has populated the cache.
        let acquisition = {
            let mut loader = self.resource_loader.lock().unwrap();
            if let Some(response) = loader.cache.get(&cache_key) {
                Acquisition::Cached(response)
            } else if let Some(sender) = loader.shared_fetches.get(&cache_key) {
                Acquisition::Follower(sender.subscribe())
            } else {
                let (sender, _receiver) = tokio::sync::watch::channel(None);
                loader.shared_fetches.insert(cache_key.clone(), sender.clone());
                Acquisition::Leader(sender)
            }
        };

        match acquisition {
            Acquisition::Cached(response) => {
                self.fire_logical_resource_callbacks(callbacks, url, &request, &response).await;
                Ok(response)
            }
            Acquisition::Follower(mut receiver) => loop {
                let outcome = { receiver.borrow().clone() };
                if let Some(outcome) = outcome {
                    break match outcome {
                        SharedFetchOutcome::Cacheable(response) => {
                            self.fire_logical_resource_callbacks(callbacks, url, &request, &response).await;
                            Ok(response)
                        }
                        SharedFetchOutcome::RetryUncoalesced => {
                            self.fetch_request(url, request, callbacks, "GET", None, None).await
                        }
                    };
                }
                if receiver.changed().await.is_err() {
                    break self.fetch_request(url, request, callbacks, "GET", None, None).await;
                }
            },
            Acquisition::Leader(sender) => {
                // Guard wakes followers with RetryUncoalesced if this future
                // is cancelled or panics mid-flight.
                let leader = SharedFetchLeader {
                    loader: &self.resource_loader,
                    key: cache_key.clone(),
                    sender,
                    finished: false,
                };
                let request_started = std::time::Instant::now();
                let result = self.fetch_request(url, request, callbacks, "GET", None, None).await;
                let shared_outcome = match &result {
                    Ok(response) => match response_cache_lifetime(response, request_started.elapsed()) {
                        Some(lifetime) => {
                            self.resource_loader.lock().unwrap().cache.insert(
                                cache_key,
                                response.clone(),
                                lifetime,
                            );
                            SharedFetchOutcome::Cacheable(response.clone())
                        }
                        None => SharedFetchOutcome::RetryUncoalesced,
                    },
                    Err(_) => SharedFetchOutcome::RetryUncoalesced,
                };
                leader.finish(shared_outcome);
                result
            }
        }
    }

    /// Cache eligibility and key, mirroring `ObscuraHttpClient`'s: GET
    /// subresources only (this entry point is always GET), no tracker-blocked
    /// hosts, no Authorization/Cookie/no-cache extra headers, and no request
    /// that would actually send cookies.
    async fn resource_cache_key(
        &self,
        url: &Url,
        request: &ResourceRequest,
    ) -> Option<ResourceCacheKey> {
        if request.resource_type == ResourceType::Document
            || !matches!(url.scheme(), "http" | "https")
            || is_tracker_blocked(url, self.block_trackers)
        {
            return None;
        }
        let mut extra_headers = self
            .extra_headers
            .read()
            .await
            .iter()
            .map(|(name, value)| (name.to_ascii_lowercase(), value.clone()))
            .collect::<Vec<_>>();
        extra_headers.sort();
        if extra_headers.iter().any(|(name, value)| {
            name == "authorization"
                || name == "cookie"
                || (name == "cache-control"
                    && (value.to_ascii_lowercase().contains("no-cache")
                        || value.to_ascii_lowercase().contains("no-store")))
        }) {
            return None;
        }
        if request.sends_credentials_to(url)
            && !self
                .cookie_jar
                .get_cookie_header_in_context(url, SameSiteContext::SameSite)
                .is_empty()
        {
            return None;
        }
        let user_agent = self.user_agent().await;
        // Accept-Language and opted-in client hints ride the request but are
        // not extra headers; key them so Vary on either stays correct and a
        // pre-opt-in response is not replayed after Accept-CH is learned.
        if !extra_headers.iter().any(|(name, _)| name == "accept-language") {
            extra_headers.push((
                "accept-language".to_string(),
                self.accept_language.read().await.clone(),
            ));
        }
        for (name, value) in self.accept_ch.hints_for(url, &user_agent, self.ua_platform_version.as_deref(), self.ua_full_version.as_deref()) {
            if !extra_headers.iter().any(|(existing, _)| existing == name) {
                extra_headers.push((name.to_string(), value));
            }
        }
        extra_headers.sort();
        Some(ResourceCacheKey {
            url: url.to_string(),
            resource_type: request.resource_type,
            mode: request.mode,
            credentials: request.credentials,
            initiator: request.initiator.as_ref().map(ToString::to_string),
            referrer: request.referrer.as_ref().map(ToString::to_string),
            user_agent,
            extra_headers,
            max_response_bytes: request.max_response_bytes,
        })
    }

    /// A cache hit or shared transport still represents an independent page
    /// request for passive observers, as on the reqwest path.
    async fn fire_logical_resource_callbacks(
        &self,
        callbacks: Option<&CallbackRegistry>,
        url: &Url,
        request: &ResourceRequest,
        response: &Response,
    ) {
        let Some(callbacks) = callbacks else {
            return;
        };
        let request_info = RequestInfo {
            url: url.clone(),
            method: "GET".to_string(),
            headers: self.extra_headers.read().await.clone(),
            resource_type: request.resource_type,
        };
        callbacks.fire_request(&request_info).await;
        callbacks.fire_response(&request_info, response).await;
    }

    /// Continue a navigation without changing another page's headers or pool.
    pub async fn fetch_navigation_request(
        &self, url: &Url, method: &str, body: Option<Vec<u8>>,
        headers: Option<HashMap<String, String>>, callbacks: Option<&CallbackRegistry>,
    ) -> Result<Response, ObscuraNetError> {
        self.fetch_navigation_request_from_document(url, method, body, headers, None, true, callbacks).await
    }

    /// Fetch a navigation with an optional owning document, retaining it across redirects.
    pub async fn fetch_navigation_request_from_document(
        &self, url: &Url, method: &str, body: Option<Vec<u8>>,
        headers: Option<HashMap<String, String>>, initiator: Option<&Url>,
        user_initiated: bool,
        callbacks: Option<&CallbackRegistry>,
    ) -> Result<Response, ObscuraNetError> {
        let request = initiator.map(ResourceRequest::navigation_from_document)
            .unwrap_or_else(ResourceRequest::navigation)
            .with_user_initiated(user_initiated);
        self.fetch_request(url, request, callbacks, method, body, headers).await
    }

    async fn fetch_request(
        &self, url: &Url, request: ResourceRequest, callbacks: Option<&CallbackRegistry>,
        method: &str, mut body: Option<Vec<u8>>, mut request_headers: Option<HashMap<String, String>>,
    ) -> Result<Response, ObscuraNetError> {
        let mut method = wreq::Method::from_bytes(method.as_bytes())
            .map_err(|error| ObscuraNetError::Network(error.to_string()))?;
        validate_url(url, self.allow_private_network)?;
        validate_request_mode(&request, url)?;
        let document_request = crate::DocumentRequest::claim(request.resource_type);
        if url.scheme() == "file" {
            return fetch_file_url(url, request.max_response_bytes, self.allow_file_access).await;
        }

        let mut current_url = url.clone();

        let mut redirects = Vec::new();
        let mut hops: Vec<crate::RequestHop> = Vec::new();
        let mut redirect_tainted = false;
        let mut referrer = request.referrer.clone().or_else(|| request.initiator.clone());
        let mut request_callback_fired = false;

        // Follow up to 20 redirects (Fetch spec + the reqwest path): 0..=20 makes
        // 21 requests, so the 20th hop is followed and only the 21st fails.
        for _ in 0..=20 {
            validate_request_mode(&request, &current_url)?;
            if is_tracker_blocked(&current_url, self.block_trackers) {
                tracing::debug!("Blocked tracker: {}", current_url);
                return Ok(Response {
                    status: 0,
                    url: current_url.clone(),
                    headers: HashMap::new(),
                    body: Vec::new(),
                    redirected_from: redirects, hops: Vec::new(),
                });
            }
            let mut req = self.client.request(method.clone(), current_url.as_str())
                .orig_headers(chrome_orig_headers(
                    if request.mode == RequestMode::Navigate {
                        HeaderOrder::Navigation
                    } else {
                        HeaderOrder::Subresource
                    },
                ));

            // Recorded for CDP Network observability (see RequestHop):
            // every header this path sets explicitly is logged as set, so
            // the record cannot drift from the wire. Emulation-profile
            // defaults (sec-ch-ua-mobile, accept-encoding) are not logged.
            let mut sent_headers: Vec<(String, String)> = Vec::new();
            macro_rules! set_header {
                ($name:expr, $value:expr) => {{
                    let value = $value;
                    sent_headers.push(($name.to_string(), value.to_string()));
                    req = req.header($name, value);
                }};
            }
            set_header!("accept", request.accept());
            set_header!("sec-fetch-site", request_fetch_site(&request, &current_url, redirect_tainted));
            set_header!("sec-fetch-mode", request.mode.header_value());
            set_header!("sec-fetch-dest", request.destination());
            if request.mode == RequestMode::Navigate {
                set_header!("upgrade-insecure-requests", "1");
                // Sec-Fetch-User is user-activation only; a script-driven
                // navigation (the Google guard's sei hop) must not carry it.
                if request.user_initiated {
                    set_header!("sec-fetch-user", "?1");
                }
            }
            let referer = request_referrer(referrer.as_ref(), &current_url);
            if let Some(referer) = &referer {
                set_header!("referer", referer.as_str());
            }
            let request_origin = serialized_request_origin(&request, redirect_tainted);

            let cookie_header = if request.sends_credentials_to(&current_url) {
                self.cookie_jar.get_cookie_header_in_context(
                    &current_url,
                    same_site_context(
                        &request,
                        &current_url,
                        matches!(method, wreq::Method::GET | wreq::Method::HEAD),
                    ),
                )
            } else {
                String::new()
            };
            if !cookie_header.is_empty() {
                set_header!("cookie", cookie_header.as_str());
            }

            let extra_headers = self.extra_headers.read().await;
            let supplied = request_headers.as_ref();
            let effective_headers = supplied.unwrap_or(&extra_headers);
            let header_ua = effective_headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("user-agent")).map(|(_, v)| v.as_str());
            // A non-Chrome effective UA must not inherit the emulation
            // profile's sec-ch-ua*/priority defaults. Disabling default
            // headers drops them; accept-encoding is re-added explicitly
            // (accept/UA/language are set by this path already, and an
            // explicit caller sec-ch-ua still rides below).
            let effective_ua = header_ua.or(self.user_agent.as_deref());
            if effective_ua.is_some_and(|ua| chrome_client_hints(ua).is_none()) {
                req = req.default_headers(false);
                set_header!("accept-encoding", "gzip, deflate, br, zstd");
            }
            if let Some(ua) = effective_ua {
                let computed_hints = header_ua.and_then(chrome_client_hints);
                let hints = if header_ua.is_some() {
                    computed_hints.as_ref()
                } else {
                    self.user_agent_hints.as_ref()
                };
                set_header!("user-agent", ua);
                if hints.is_some()
                    && !effective_headers.keys().any(|name| name.eq_ignore_ascii_case("sec-ch-ua-mobile")) {
                    // Record-only: emulation profile sends ?0 in its
                    // orig_headers slot; explicit set perturbs unknown
                    // extra-header handling in wreq.
                    sent_headers.push(("sec-ch-ua-mobile".into(), "?0".into()));
                }
                if let Some((sec_ch_ua, sec_ch_ua_platform)) = hints {
                    if !effective_headers.keys().any(|name| name.eq_ignore_ascii_case("sec-ch-ua")) {
                        set_header!("sec-ch-ua", sec_ch_ua.as_str());
                    }
                    if !effective_headers.keys().any(|name| name.eq_ignore_ascii_case("sec-ch-ua-platform")) {
                        set_header!("sec-ch-ua-platform", sec_ch_ua_platform.as_str());
                    }
                }
            }
            if !effective_headers.keys().any(|k| k.eq_ignore_ascii_case("accept-language")) {
                let al = self.accept_language.read().await;
                if !al.is_empty() {
                    set_header!("accept-language", al.as_str());
                }
            }
            // Opted-in high-entropy hints; the orig_headers table slots them
            // into Chrome's sec-ch-ua group. Explicit headers win.
            {
                let effective_ua = header_ua
                    .or(self.user_agent.as_deref())
                    .unwrap_or(STEALTH_USER_AGENT);
                for (name, value) in self.accept_ch.hints_for(&current_url, effective_ua, self.ua_platform_version.as_deref(), self.ua_full_version.as_deref()) {
                    // Low-entropy hints already ride the emulation defaults
                    // (or the UA-override block above); appending again would
                    // duplicate them on the wire.
                    if matches!(name, "sec-ch-ua" | "sec-ch-ua-mobile" | "sec-ch-ua-platform") {
                        continue;
                    }
                    if !effective_headers.keys().any(|k| k.eq_ignore_ascii_case(name)) {
                        set_header!(name, value.as_str());
                    }
                }
            }
            // Replace the emulation profile's constant `priority: u=0, i`
            // with this resource type's urgency. A request header replaces
            // the default in place, so the wire keeps one priority header
            // in the profile's slot.
            if !effective_headers.keys().any(|k| k.eq_ignore_ascii_case("priority")) {
                set_header!("priority", priority_for_resource_type(request.resource_type));
            }
            if !effective_headers.keys().any(|k| k.eq_ignore_ascii_case("accept-encoding"))
                && !sent_headers.iter().any(|(name, _)| name == "accept-encoding") {
                // Record-only: the emulation profile already sends this
                // exact value; setting it explicitly perturbs wreq's
                // orig_headers handling of unknown extra headers.
                sent_headers.push(("accept-encoding".into(), "gzip, deflate, br, zstd".into()));
            }
            for (k, v) in sorted_header_entries(effective_headers).into_iter().filter(|(k, _)| !k.eq_ignore_ascii_case("user-agent")) {
                if k.eq_ignore_ascii_case("origin") {
                    continue;
                }
                if k.eq_ignore_ascii_case("sec-fetch-user")
                    && !(request.mode == RequestMode::Navigate && request.user_initiated) {
                    continue;
                }
                set_header!(k.as_str(), v.as_str());
            }
            if let Some(origin) = request_origin_header(&request, &current_url, &request_origin, matches!(method, wreq::Method::GET | wreq::Method::HEAD)) {
                set_header!("origin", origin);
            }

            let request_info = RequestInfo {
                url: current_url.clone(),
                method: method.to_string(),
                headers: effective_headers.clone(),
                resource_type: request.resource_type,
            };

            if let Some(bytes) = &body {
                if method == wreq::Method::POST && !effective_headers.keys().any(|name| name.eq_ignore_ascii_case("content-type")) {
                    set_header!("content-type", "application/x-www-form-urlencoded");
                }
                req = req.body(bytes.clone());
            }
            drop(extra_headers);
            if !request_callback_fired {
                if let Some(callbacks) = callbacks {
                    callbacks.fire_request(&request_info).await;
                }
                request_callback_fired = true;
            }

            let in_flight = InFlightGuard::new(&self.in_flight);
            let hop_start = std::time::Instant::now();
            let hop_start_wall = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64();
            let resp = if method == wreq::Method::GET {
                send_get_with_connection_reset_retry(req, &current_url).await
            } else { req.send().await }

                .map_err(|e| {
                    request_error(&current_url, &e)
                })?;

            let status = resp.status();
            validate_wreq_cors_response(
                &request,
                &current_url,
                &request_origin,
                resp.headers(),
            )?;

            if request.sends_credentials_to(&current_url) {
                for val in resp.headers().get_all("set-cookie") {
                    if let Ok(s) = val.to_str() {
                        self.cookie_jar.set_cookie(s, &current_url);
                    }
                }
            }

            let mut response_headers: HashMap<String, String> = HashMap::new();
            for (k, v) in resp.headers().iter() {
                crate::client::merge_response_header(
                    &mut response_headers,
                    k.as_str().to_lowercase(),
                    v.to_str().unwrap_or("").to_string(),
                );
            }
            self.accept_ch.record(&current_url, &response_headers);
            // CDP ExtraInfo in Chrome carries the HTTP/2 pseudo-headers
            // and host; record them so the capture is wire-complete.
            let authority = match (current_url.host_str(), current_url.port()) {
                (Some(host), Some(port)) => format!("{host}:{port}"),
                (Some(host), None) => host.to_string(),
                _ => String::new(),
            };
            let path = match current_url.query() {
                Some(query) => format!("{}?{}", current_url.path(), query),
                None => current_url.path().to_string(),
            };
            sent_headers.push((":method".into(), method.to_string()));
            sent_headers.push((":authority".into(), authority.clone()));
            sent_headers.push((":scheme".into(), current_url.scheme().to_string()));
            sent_headers.push((":path".into(), path));
            if !authority.is_empty() {
                sent_headers.push(("host".into(), authority));
            }
            sort_header_pairs(&mut sent_headers);
            let mut hop = crate::RequestHop::new(
                current_url.clone(), method.to_string(), status.as_u16(),
                sent_headers, response_headers.clone());
            hop.protocol = Some(crate::client::protocol_name(&format!("{:?}", resp.version())));
            if let Some(addr) = resp.remote_addr() {
                hop.remote_ip = Some(addr.ip().to_string());
                hop.remote_port = Some(addr.port());
            }
            hop.start_wall = hop_start_wall;
            hop.response_start_ms = hop_start.elapsed().as_secs_f64() * 1000.0;
            hop.end_ms = hop.response_start_ms;
            hops.push(hop);

            if status.is_redirection() {
                if let Some(location) = resp.headers().get("location") {
                    let location_str = location.to_str().map_err(|_| {
                        ObscuraNetError::Network("Invalid redirect Location".into())
                    })?;
                    let next_url = current_url.join(location_str).map_err(|e| {
                        ObscuraNetError::Network(format!("Invalid redirect URL: {}", e))
                    })?;
                    validate_url(&next_url, self.allow_private_network)?;
                    validate_request_mode(&request, &next_url)?;
                    referrer = referer.as_deref().map(Url::parse).transpose()
                        .map_err(|error| ObscuraNetError::Network(format!("Invalid redirect referrer: {error}")))?;
                    redirect_tainted |=
                        redirect_taints_origin(&request, &current_url, &next_url);
                    if next_url.origin() != current_url.origin() {
                        if let Some(headers) = request_headers.as_mut() {
                            headers.retain(|name, _| !name.eq_ignore_ascii_case("authorization"));
                        }
                    }
                    redirects.push(current_url.clone());
                    current_url = next_url;
                    if (status.as_u16() == 303 && method != wreq::Method::GET && method != wreq::Method::HEAD)
                        || (matches!(status.as_u16(), 301 | 302) && method == wreq::Method::POST) {
                        method = wreq::Method::GET; body = None;
                        if let Some(headers) = request_headers.as_mut() {
                            headers.retain(|name, _| !matches!(name.to_ascii_lowercase().as_str(),
                                "content-type" | "content-encoding" | "content-language" | "content-location" | "content-length"));
                        }
                    }
                    continue;
                }
            }

            let response = Response {
                url: current_url,
                status: status.as_u16(),
                headers: response_headers,
                body: Vec::new(),
                redirected_from: redirects, hops,
            };
            let mut captured = document_request.response(response, method.as_str(), referer.as_deref().unwrap_or(""));
            let read = {
                let response = captured.get_mut();
                read_wreq_body_into(resp, &response.url, request.max_response_bytes, &mut response.body).await
            };
            if let Err(failure) = read {
                captured.failed(failure.timeout);
                return Err(failure.error);
            }
            captured.complete();
            drop(in_flight);
            if let Some(callbacks) = callbacks {
                callbacks.fire_response(&request_info, captured.get()).await;
            }
            return Ok(captured.finish());
        }

        Err(ObscuraNetError::TooManyRedirects(url.to_string()))
    }

    /// One request with no redirect following, for scripted fetch()/XHR. The
    /// caller supplies the Fetch credentials decision for this redirect hop,
    /// while this method preserves the Chrome transport fingerprint.
    pub async fn send_single(
        &self,
        method: &str,
        url: &Url,
        headers: &HashMap<String, String>,
        body: &[u8],
        send_cookies: bool,
        store_cookies: bool,
    ) -> Result<Response, ObscuraNetError> {
        self.send_single_with_context(
            method,
            url,
            headers,
            body,
            send_cookies.then_some(SameSiteContext::SameSite),
            store_cookies,
        )
        .await
    }

    /// One request with an explicit cookie site context. Scripted fetch/XHR
    /// uses this so Strict and Lax cookies cannot leak cross-site.
    pub async fn send_single_with_context(
        &self,
        method: &str,
        url: &Url,
        headers: &HashMap<String, String>,
        body: &[u8],
        cookie_context: Option<SameSiteContext>,
        store_cookies: bool,
    ) -> Result<Response, ObscuraNetError> {
        let response = self.send_single_headers_with_context(
            method, url, headers, body, cookie_context, store_cookies, 64 * 1024 * 1024,
        ).await?;
        Ok(Response {
            url: url.clone(), status: response.status, headers: response.headers,
            body: response.body.await?, redirected_from: Vec::new(), hops: Vec::new(),
        })
    }

    /// Preserve request policy and cookie handling while deferring body reads.
    pub async fn send_single_headers_with_context(
        &self,
        method: &str,
        url: &Url,
        headers: &HashMap<String, String>,
        body: &[u8],
        cookie_context: Option<SameSiteContext>,
        store_cookies: bool,
        max_body_bytes: usize,
    ) -> Result<StealthResponseHeaders, ObscuraNetError> {
        if is_tracker_blocked(url, self.block_trackers) {
            tracing::debug!("Blocked tracker: {}", url);
            return Ok(StealthResponseHeaders {
                status: 0,
                headers: HashMap::new(),
                body: Box::pin(async { Ok(Vec::new()) }),
            });
        }

        let req_method = method
            .parse::<wreq::Method>()
            .map_err(|e| ObscuraNetError::Network(format!("invalid method '{}': {}", method, e)))?;
        // Internal iframe/document loads ride this path too; they keep the
        // navigation table, everything else is scripted fetch/XHR order.
        let navigate = headers.iter().any(|(k, v)| {
            (k.eq_ignore_ascii_case("sec-fetch-mode") && v == "navigate")
                || (k.eq_ignore_ascii_case("sec-fetch-dest")
                    && matches!(v.as_str(), "document" | "iframe"))
        });
        let mut req = self.client.request(req_method, url.as_str()).orig_headers(
            chrome_orig_headers(if navigate {
                HeaderOrder::Navigation
            } else {
                HeaderOrder::Scripted
            }),
        );

        if let Some(context) = cookie_context {
            let cookie_header = self.cookie_jar.get_cookie_header_in_context(url, context);
            if !cookie_header.is_empty() {
                req = req.header("cookie", &cookie_header);
            }
        }
        let extra_headers = self.extra_headers.read().await;
        let header_ua = headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("user-agent")).map(|(_, v)| v.as_str())
            .or_else(|| extra_headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("user-agent")).map(|(_, v)| v.as_str()));
        let effective_ua = header_ua.or(self.user_agent.as_deref());
        if effective_ua.is_some_and(|ua| chrome_client_hints(ua).is_none()) {
            req = req.default_headers(false)
                .header("accept-encoding", "gzip, deflate, br, zstd");
            if !headers.keys().chain(extra_headers.keys()).any(|k| k.eq_ignore_ascii_case("accept")) {
                req = req.header("accept", "*/*");
            }
        }
        if let Some(ua) = effective_ua {
            let computed_hints = header_ua.and_then(chrome_client_hints);
            let hints = if header_ua.is_some() {
                computed_hints.as_ref()
            } else {
                self.user_agent_hints.as_ref()
            };
            req = req.header("user-agent", ua);
            if hints.is_some()
                && !headers.keys().chain(extra_headers.keys()).any(|name| name.eq_ignore_ascii_case("sec-ch-ua-mobile")) {
                req = req.header("sec-ch-ua-mobile", "?0");
            }
            if let Some((sec_ch_ua, sec_ch_ua_platform)) = hints {
                if !headers.keys().chain(extra_headers.keys()).any(|name| name.eq_ignore_ascii_case("sec-ch-ua")) {
                    req = req.header("sec-ch-ua", sec_ch_ua.as_str());
                }
                if !headers.keys().chain(extra_headers.keys()).any(|name| name.eq_ignore_ascii_case("sec-ch-ua-platform")) {
                    req = req.header("sec-ch-ua-platform", sec_ch_ua_platform.as_str());
                }
            }
        }
        if !headers.keys().chain(extra_headers.keys()).any(|k| k.eq_ignore_ascii_case("accept-language")) {
            let al = self.accept_language.read().await;
            if !al.is_empty() {
                req = req.header("accept-language", al.as_str());
            }
        }
        // Opted-in high-entropy hints and a per-destination priority,
        // replacing the emulation profile's constant `u=0, i` (scripted
        // fetch/XHR is u=1 in Chrome; internal script/style loads keep
        // their own urgency via sec-fetch-dest). Explicit headers win.
        {
            let effective_ua = header_ua
                .or(self.user_agent.as_deref())
                .unwrap_or(STEALTH_USER_AGENT);
            for (name, value) in self.accept_ch.hints_for(url, effective_ua, self.ua_platform_version.as_deref(), self.ua_full_version.as_deref()) {
                if matches!(name, "sec-ch-ua" | "sec-ch-ua-mobile" | "sec-ch-ua-platform") {
                    continue;
                }
                if !headers.keys().chain(extra_headers.keys()).any(|k| k.eq_ignore_ascii_case(name)) {
                    req = req.header(name, value.as_str());
                }
            }
        }
        if !headers.keys().chain(extra_headers.keys()).any(|k| k.eq_ignore_ascii_case("priority")) {
            let dest = headers.iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("sec-fetch-dest"))
                .map(|(_, v)| v.as_str())
                .unwrap_or("empty");
            let priority = match dest {
                "document" | "style" | "font" => "u=0, i",
                "image" => "u=2, i",
                _ => "u=1, i",
            };
            req = req.header("priority", priority);
        }
        for (k, v) in sorted_header_entries(&extra_headers).into_iter().filter(|(k, _)| !k.eq_ignore_ascii_case("user-agent")) {
            if (k.eq_ignore_ascii_case("sec-ch-ua") || k.eq_ignore_ascii_case("sec-ch-ua-platform"))
                && headers.keys().any(|name| name.eq_ignore_ascii_case(k)) {
                continue;
            }
            req = req.header(k.as_str(), v.as_str());
        }
        drop(extra_headers);
        for (k, v) in sorted_header_entries(headers).into_iter().filter(|(k, _)| !k.eq_ignore_ascii_case("user-agent")) {
            req = req.header(k.as_str(), v.as_str());
        }
        if !body.is_empty() {
            req = req.body(body.to_vec());
        }

        let in_flight = InFlightGuard::new(&self.in_flight);
        let resp = req.send().await.map_err(|e| {
            request_error(url, &e)
        })?;

        let status = resp.status();
        if store_cookies {
            for val in resp.headers().get_all("set-cookie") {
                if let Ok(s) = val.to_str() {
                    self.cookie_jar.set_cookie(s, url);
                }
            }
        }
        let mut response_headers: HashMap<String, String> = HashMap::new();
        for (k, v) in resp.headers().iter() {
            crate::client::merge_response_header(
                &mut response_headers,
                k.as_str().to_lowercase(),
                v.to_str().unwrap_or("").to_string(),
            );
        }
        self.accept_ch.record(url, &response_headers);
        let body_url = url.clone();
        Ok(StealthResponseHeaders {
            status: status.as_u16(),
            headers: response_headers,
            body: Box::pin(async move {
                let _in_flight = in_flight;
                read_wreq_body_limited(resp, &body_url, max_body_bytes).await
            }),
        })
    }

    pub async fn set_extra_headers(&self, headers: HashMap<String, String>) {
        *self.extra_headers.write().await = headers;
    }

    pub fn active_requests(&self) -> u32 {
        self.in_flight.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn is_network_idle(&self) -> bool {
        self.active_requests() == 0
    }
}

#[cfg(all(test, feature = "stealth"))]
mod tests {
    use std::io::{Read, Write};
    use std::sync::Arc;
    use std::time::Duration;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use url::Url;

    use super::{
        stealth_transport_major, StealthHttpClient, is_tracker_blocked,
        send_get_with_connection_reset_retry,
    };
    use crate::client::{ObscuraNetError, SsrfGuardResolver};
    use crate::cookies::CookieJar;
    use wreq::dns::{Name, Resolve};

    #[tokio::test]
    async fn stealth_typed_dns_policy_refusals_survive_transport_wrapping() {
        struct Resolver(bool);
        impl Resolve for Resolver {
            fn resolve(&self, _: Name) -> wreq::dns::Resolving {
                let blocked = self.0;
                Box::pin(async move {
                    let error = if blocked {
                        ObscuraNetError::Blocked("test resolver denied the destination".into())
                    } else {
                        ObscuraNetError::Network("SSRF blocked: untrusted error text".into())
                    };
                    Err(error.into())
                })
            }
        }
        for blocked in [true, false] {
            let mut client = StealthHttpClient::new(Arc::new(CookieJar::new()));
            client.client = wreq::Client::builder().no_proxy()
                .dns_resolver(Arc::new(Resolver(blocked))).build().unwrap();
            let error = client.fetch(&Url::parse("http://policy.example.test/").unwrap()).await.unwrap_err();
            assert_eq!(matches!(error, ObscuraNetError::Blocked(_)), blocked, "{error}");
        }
    }

    #[tokio::test]
    async fn stealth_user_agent_override_has_consistent_wire_hints_for_navigation_and_script_fetch() {
        let agents = [
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36",
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36",
        ];
        let hints = [
            "\"Not_A Brand\";v=\"8\", \"Chromium\";v=\"120\", \"Google Chrome\";v=\"120\"",
            "\"Google Chrome\";v=\"130\", \"Not?A_Brand\";v=\"99\", \"Chromium\";v=\"130\"",
            "\"Chromium\";v=\"140\", \"Not=A?Brand\";v=\"24\", \"Google Chrome\";v=\"140\"",
        ];
        let platforms = ["\"Windows\"", "\"macOS\"", "\"Linux\""];
        for scripted in [false, true] {
            for override_mode in 0..if scripted { 3 } else { 2 } {
                let extra = override_mode > 0;
                let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
                let url = Url::parse(&format!("http://{}/",listener.local_addr().unwrap())).unwrap();
                let server = std::thread::spawn(move || {
                    let (mut socket,_) = listener.accept().unwrap();
                    let mut request=Vec::new();let mut bytes=[0;4096];
                    while !request.windows(4).any(|part|part==b"\r\n\r\n") {
                        let n=Read::read(&mut socket,&mut bytes).unwrap();assert!(n>0);request.extend_from_slice(&bytes[..n]);
                    }
                    Write::write_all(&mut socket,b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap();
                    String::from_utf8(request).unwrap()
                });
                let client=StealthHttpClient::with_proxy(Arc::new(CookieJar::new()),None,true).with_user_agent(Some(agents[0].into()));
                if extra {client.extra_headers.write().await.insert("user-agent".into(),agents[1].into());}
                let request_headers = if override_mode == 2 { [("User-Agent".into(), agents[2].into())].into() } else { std::collections::HashMap::new() };
                let response=if scripted {client.send_single("GET",&url,&request_headers,&[],true,true).await.unwrap()}
                    else {client.fetch(&url).await.unwrap()};
                assert_eq!(response.status,200);
                let wire=server.join().unwrap();
                for (name, expected) in [
                    ("user-agent", agents[override_mode]),
                    ("sec-ch-ua", hints[override_mode]),
                    ("sec-ch-ua-platform", platforms[override_mode]),
                ] {
                    let values = wire.lines().filter_map(|line| line.split_once(':'))
                        .filter(|(key, _)| key.eq_ignore_ascii_case(name))
                        .map(|(_, value)| value.trim()).collect::<Vec<_>>();
                    assert_eq!(values, vec![expected], "{name}: scripted={scripted}, override={override_mode}: {wire}");
                }
            }
        }
    }

    #[test]
    fn stealth_transport_major_clamps_to_closest_wreq_profile() {
        assert_eq!(stealth_transport_major(143), 143);
        assert_eq!(stealth_transport_major(145), 145);
        assert_eq!(stealth_transport_major(148), 148);
        assert_eq!(stealth_transport_major(156), 148);
        assert_eq!(stealth_transport_major(120), 143);
    }

    #[tokio::test]
    async fn stealth_chrome156_identity_rides_148_transport_with_156_hints() {
        for scripted in [false, true] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
            let server = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut bytes = [0; 4096];
                while !request.windows(4).any(|part| part == b"\r\n\r\n") {
                    let n = Read::read(&mut socket, &mut bytes).unwrap();
                    assert!(n > 0);
                    request.extend_from_slice(&bytes[..n]);
                }
                Write::write_all(&mut socket, b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap();
                String::from_utf8(request).unwrap()
            });
            let ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.8078.74 Safari/537.36";
            let client = StealthHttpClient::with_proxy_and_transport_major(
                Arc::new(CookieJar::new()), None, true, 148,
            )
            .with_user_agent(Some(ua.into()))
            .with_ua_ch_values(Some("15.0.0".into()), Some("156.0.8078.74".into()));
            assert_eq!(client.transport_major, 148);
            let status = if scripted {
                client.send_single("GET", &url, &std::collections::HashMap::new(), &[], true, true).await.unwrap().status
            } else {
                client.fetch(&url).await.unwrap().status
            };
            assert_eq!(status, 200);
            let wire = server.join().unwrap();
            for (name, expected) in [
                ("user-agent", ua),
                ("sec-ch-ua", "\"Not:A-Brand\";v=\"8\", \"Chromium\";v=\"156\", \"Google Chrome\";v=\"156\""),
                ("sec-ch-ua-platform", "\"Windows\""),
                ("sec-ch-ua-mobile", "?0"),
            ] {
                let values = wire.lines().filter_map(|line| line.split_once(':'))
                    .filter(|(key, _)| key.eq_ignore_ascii_case(name))
                    .map(|(_, value)| value.trim()).collect::<Vec<_>>();
                assert_eq!(values, vec![expected], "{name}: scripted={scripted}: {wire}");
            }
        }
    }

    #[tokio::test]
    async fn stealth_non_chrome_ua_sends_no_client_hints() {
        for scripted in [false, true] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
            let server = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut bytes = [0; 4096];
                while !request.windows(4).any(|part| part == b"\r\n\r\n") {
                    let n = Read::read(&mut socket, &mut bytes).unwrap();
                    assert!(n > 0);
                    request.extend_from_slice(&bytes[..n]);
                }
                Write::write_all(&mut socket, b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap();
                String::from_utf8(request).unwrap()
            });
            let client = StealthHttpClient::with_proxy(Arc::new(CookieJar::new()), None, true)
                .with_user_agent(Some("Obscura/0.1.0".into()));
            let status = if scripted {
                client.send_single("GET", &url, &std::collections::HashMap::new(), &[], true, true).await.unwrap().status
            } else {
                client.fetch(&url).await.unwrap().status
            };
            assert_eq!(status, 200);
            let wire = server.join().unwrap();
            assert!(wire.to_ascii_lowercase().contains("user-agent: obscura/0.1.0"), "{wire}");
            assert!(!wire.to_ascii_lowercase().contains("sec-ch-ua"), "scripted={scripted}: {wire}");
        }
    }

    #[tokio::test]
    async fn stealth_explicit_client_hints_override_generated_values() {
        for scripted in [false, true] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
            let server = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut bytes = [0; 4096];
                while !request.windows(4).any(|part| part == b"\r\n\r\n") {
                    let n = Read::read(&mut socket, &mut bytes).unwrap();
                    assert!(n > 0);
                    request.extend_from_slice(&bytes[..n]);
                }
                Write::write_all(&mut socket, b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap();
                String::from_utf8(request).unwrap()
            });
            let client = StealthHttpClient::with_proxy(Arc::new(CookieJar::new()), None, true)
                .with_user_agent(Some("Mozilla/5.0 Chrome/120.0.0.0".into()));
            client.extra_headers.write().await.extend([
                ("sec-ch-ua".into(), "\"Custom\";v=\"1\"".into()),
                ("sec-ch-ua-platform".into(), "\"Custom OS\"".into()),
            ]);
            let request_headers = if scripted { [
                ("Sec-CH-UA".into(), "\"Request\";v=\"2\"".into()),
                ("Sec-CH-UA-Platform".into(), "\"Request OS\"".into()),
            ].into() } else { std::collections::HashMap::new() };
            let status = if scripted {
                client.send_single("GET", &url, &request_headers, &[], true, true).await.unwrap().status
            } else {
                client.fetch(&url).await.unwrap().status
            };
            assert_eq!(status, 200);
            let wire = server.join().unwrap();
            for (name, expected) in [
                ("sec-ch-ua", if scripted { "\"Request\";v=\"2\"" } else { "\"Custom\";v=\"1\"" }),
                ("sec-ch-ua-platform", if scripted { "\"Request OS\"" } else { "\"Custom OS\"" }),
            ] {
                let values = wire.lines().filter_map(|line| line.split_once(':'))
                    .filter(|(key, _)| key.eq_ignore_ascii_case(name))
                    .map(|(_, value)| value.trim()).collect::<Vec<_>>();
                assert_eq!(values, vec![expected], "{name}: scripted={scripted}: {wire}");
            }
        }
    }

    // Wire order (names as received, lowercased) for the three profiles.
    // Before orig_headers, upgrade-insecure-requests/sec-fetch-user/referer/
    // cookie/origin/content-type all appended after `priority` and the
    // sec-fetch group preceded `accept` in dest/mode/site order.
    #[tokio::test]
    async fn stealth_wire_header_order_matches_chrome_profiles() {
        async fn capture<F, Fut>(make: F) -> Vec<String>
        where
            F: FnOnce(Url, Arc<CookieJar>) -> Fut,
            Fut: std::future::Future<Output = u16>,
        {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
            let server = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut bytes = [0; 4096];
                while !request.windows(4).any(|part| part == b"\r\n\r\n") {
                    let n = Read::read(&mut socket, &mut bytes).unwrap();
                    assert!(n > 0);
                    request.extend_from_slice(&bytes[..n]);
                }
                Write::write_all(&mut socket, b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap();
                String::from_utf8(request).unwrap()
            });
            let jar = Arc::new(CookieJar::new());
            jar.set_cookie("sid=abc; Path=/", &url);
            assert_eq!(make(url, jar).await, 200);
            server.join().unwrap().lines().skip(1)
                .filter_map(|line| line.split_once(':'))
                .map(|(name, _)| name.to_ascii_lowercase())
                .collect()
        }

        let nav = capture(|url, jar| async move {
            StealthHttpClient::with_proxy(jar, None, true).fetch(&url).await.unwrap().status
        }).await;
        assert_eq!(nav, [
            "host", "sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-platform",
            "upgrade-insecure-requests", "user-agent", "accept",
            "sec-fetch-site", "sec-fetch-mode", "sec-fetch-user",
            "sec-fetch-dest", "accept-encoding", "accept-language",
            "cookie", "priority",
        ]);

        let sub = capture(|url, jar| async move {
            let initiator = url.join("/page.html").unwrap();
            let request = crate::client::ResourceRequest::subresource(
                crate::client::ResourceType::Script, &initiator,
            );
            StealthHttpClient::with_proxy(jar, None, true)
                .fetch_resource_with_callbacks(&url, request, None).await.unwrap().status
        }).await;
        assert_eq!(sub, [
            "host", "sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-platform",
            "user-agent", "accept", "referer", "sec-fetch-site",
            "sec-fetch-mode", "sec-fetch-dest", "accept-encoding",
            "accept-language", "cookie", "priority",
        ]);

        let scripted = capture(|url, jar| async move {
            let headers: std::collections::HashMap<String, String> = [
                ("content-type".into(), "application/json".into()),
                ("accept".into(), "*/*".into()),
                ("origin".into(), url.origin().ascii_serialization()),
                ("sec-fetch-site".into(), "same-origin".into()),
                ("sec-fetch-mode".into(), "cors".into()),
                ("sec-fetch-dest".into(), "empty".into()),
                ("referer".into(), url.to_string()),
            ].into();
            StealthHttpClient::with_proxy(jar, None, true)
                .send_single("POST", &url, &headers, b"{}", true, true)
                .await.unwrap().status
        }).await;
        assert_eq!(scripted, [
            "host", "content-length", "sec-ch-ua", "sec-ch-ua-mobile",
            "sec-ch-ua-platform", "user-agent", "content-type", "accept",
            "origin", "sec-fetch-site", "sec-fetch-mode", "sec-fetch-dest",
            "referer", "accept-encoding", "accept-language", "cookie",
            "priority",
        ]);
    }

    // Mirrors client::ssrf_tests::resolver_blocks_hostname_that_resolves_to_loopback.
    // Both transports must agree: a host-string check alone cannot see that a
    // public name points inward, so the stealth client needs the same resolver.
    #[tokio::test]
    async fn stealth_resolver_blocks_hostname_that_resolves_to_loopback() {
        let resolver = SsrfGuardResolver::new(false);
        let res = resolver.resolve(Name::from("localtest.me")).await;
        assert!(res.is_err(), "localtest.me -> 127.0.0.1 must be blocked");
    }

    #[tokio::test]
    async fn stealth_resolver_does_not_block_public_host() {
        // Tolerate a no-network sandbox: only an actual SSRF rejection fails.
        let resolver = SsrfGuardResolver::new(false);
        match resolver.resolve(Name::from("example.com")).await {
            Ok(_) => {}
            Err(e) => assert!(
                !e.to_string().contains("SSRF blocked"),
                "example.com wrongly SSRF-blocked: {e}"
            ),
        }
    }

    const PLAIN_BODY: &str = "<!DOCTYPE html><html><body><p id=\"mark\">gzip ok</p></body></html>";

    #[test]
    fn tracker_blocking_environment_defaults_to_enabled() {
        for value in [
            None,
            Some(""),
            Some("1"),
            Some("true"),
            Some("yes"),
            Some("on"),
            Some("invalid"),
        ] {
            assert!(
                crate::blocklist::tracker_blocking_enabled(value),
                "{value:?} must leave tracker blocking enabled"
            );
        }
        for value in [
            Some("0"), Some("false"), Some(" NO "), Some("off"), Some(" FALSE "),
        ] {
            assert!(
                !crate::blocklist::tracker_blocking_enabled(value),
                "{value:?} must disable tracker blocking"
            );
        }
    }

    // The stealth transport delegates file:// to the shared loader, so it
    // inherits the same opt-in instead of reading local files unconditionally.
    #[tokio::test]
    async fn stealth_client_reads_file_urls_only_when_allowed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("page.html");
        std::fs::write(&path, "local-secret").unwrap();
        let url = Url::from_file_path(&path).unwrap();

        let mut client = StealthHttpClient::new(Arc::new(CookieJar::new()));
        assert!(client.fetch(&url).await.is_err());
        client.allow_file_access = true;
        assert_eq!(client.fetch(&url).await.unwrap().body, b"local-secret");
    }

    #[test]
    fn tracker_blocking_respects_host_and_setting() {
        let url = Url::parse("https://www.google-analytics.com/collect").unwrap();

        assert!(is_tracker_blocked(&url, true));
        assert!(!is_tracker_blocked(&url, false));
        assert!(!is_tracker_blocked(
            &Url::parse("https://example.com/").unwrap(), true,
        ));
        assert!(!is_tracker_blocked(
            &Url::parse("file:///tmp/page.html").unwrap(), true,
        ));
    }

    #[test]
    fn tracker_blocking_constructor_reads_environment() {
        let client = StealthHttpClient::new(Arc::new(CookieJar::new()));
        let expected = crate::blocklist::tracker_blocking_from_env();
        assert_eq!(client.block_trackers, expected);
    }

    async fn assert_tracker_blocking_request(scripted: bool) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let proxy = format!("http://{}", listener.local_addr().unwrap());
        let mut client = StealthHttpClient::with_proxy(
            Arc::new(CookieJar::new()),
            Some(&proxy),
            true,
        );
        let url = Url::parse("http://www.google-analytics.com/collect").unwrap();
        let headers = std::collections::HashMap::new();

        client.block_trackers = true;
        let blocked = if scripted {
            client.send_single("GET", &url, &headers, &[], false, false)
                .await
        } else {
            client.fetch(&url).await
        }.expect("blocked tracker returns an empty response");
        assert_eq!(blocked.status, 0);
        assert!(blocked.body.is_empty());
        assert!(tokio::time::timeout(Duration::from_millis(50), listener.accept())
            .await.is_err());

        let server = tokio::spawn(async move {
            let (mut stream, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept())
                .await.expect("request reaches local proxy").unwrap();
            let mut request = Vec::new();
            while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                let mut buffer = [0u8; 1024];
                let count = tokio::time::timeout(Duration::from_secs(5), stream.read(&mut buffer))
                    .await.expect("request headers arrive").unwrap();
                assert_ne!(count, 0);
                request.extend_from_slice(&buffer[..count]);
            }
            assert!(String::from_utf8(request).unwrap().starts_with(
                "GET http://www.google-analytics.com/collect HTTP/1.1\r\n",
            ));
            stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok")
                .await.unwrap();
        });

        client.block_trackers = false;
        let allowed = if scripted {
            client.send_single("GET", &url, &headers, &[], false, false)
                .await
        } else {
            client.fetch(&url).await
        }.expect("disabled blocking allows the request");
        assert_eq!(allowed.status, 200);
        assert_eq!(allowed.body, b"ok");
        server.await.unwrap();
    }

    #[tokio::test]
    async fn tracker_blocking_navigation_request() {
        assert_tracker_blocking_request(false).await;
    }

    #[tokio::test]
    async fn tracker_blocking_scripted_request() {
        assert_tracker_blocking_request(true).await;
    }

    // gzip (level 9) of PLAIN_BODY, hardcoded so the fixture needs no
    // compression dependency. A wrong byte fails the assert below.
    const GZIP_BODY: &[u8] = &[
        0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x03, 0xb3, 0x51,
        0x74, 0xf1, 0x77, 0x0e, 0x89, 0x0c, 0x70, 0x55, 0xc8, 0x28, 0xc9, 0xcd,
        0xb1, 0xb3, 0x81, 0x90, 0x49, 0xf9, 0x29, 0x95, 0x76, 0x36, 0x05, 0x0a,
        0x99, 0x29, 0xb6, 0x4a, 0xb9, 0x89, 0x45, 0xd9, 0x4a, 0x76, 0xe9, 0x55,
        0x99, 0x05, 0x0a, 0xf9, 0xd9, 0x36, 0xfa, 0x05, 0x76, 0x36, 0xfa, 0x10,
        0x69, 0x7d, 0xb0, 0x5a, 0x00, 0x80, 0x3d, 0x1c, 0x5f, 0x41, 0x00, 0x00,
        0x00,
    ];

    fn reset_fixture(respond_after_reset: bool) -> (u16, std::thread::JoinHandle<usize>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let attempts = if respond_after_reset { 2 } else { 1 };
            for attempt in 0..attempts {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut request = Vec::new();
                let mut buf = [0u8; 1024];
                while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                    let read = stream.read(&mut buf).unwrap();
                    if read == 0 {
                        break;
                    }
                    request.extend_from_slice(&buf[..read]);
                }

                if attempt == 0 {
                    let socket = socket2::Socket::from(stream);
                    socket.set_linger(Some(Duration::ZERO)).unwrap();
                    drop(socket);
                } else {
                    stream
                        .write_all(
                            b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok",
                        )
                        .unwrap();
                }
            }
            attempts
        });
        (port, server)
    }

    #[tokio::test]
    async fn stealth_get_recovers_from_connection_reset() {
        let (port, server) = reset_fixture(true);
        let client = wreq::Client::builder().no_proxy().build().unwrap();
        let url = Url::parse(&format!("http://127.0.0.1:{port}/")).unwrap();
        let response = send_get_with_connection_reset_retry(client.get(url.as_str()), &url)
            .await
            .expect("an idempotent GET should recover from one connection reset");

        assert_eq!(response.status(), wreq::StatusCode::OK);
        assert_eq!(response.text().await.unwrap(), "ok");
        assert_eq!(server.join().unwrap(), 2);
    }

    #[tokio::test]
    async fn stealth_post_does_not_retry_connection_reset() {
        let (port, server) = reset_fixture(false);
        let client = StealthHttpClient {
            client: wreq::Client::builder().no_proxy().build().unwrap(),
            allow_private_network: true,
            allow_file_access: false,
            block_trackers: true,
            cookie_jar: Arc::new(CookieJar::new()),
            extra_headers: tokio::sync::RwLock::new(std::collections::HashMap::new()),
            in_flight: Arc::new(std::sync::atomic::AtomicU32::new(0)),
            user_agent: None,
            user_agent_hints: None,
            transport_major: 145,
            ua_platform_version: None,
            ua_full_version: None,
            accept_language: tokio::sync::RwLock::new("en-US,en;q=0.9".to_string()),
            accept_ch: crate::client_hints::AcceptChStore::default(),
            resource_loader: std::sync::Mutex::new(
                crate::client::ResourceLoaderState::default(),
            ),
        };
        let url = Url::parse(&format!("http://127.0.0.1:{port}/")).unwrap();
        let error = client
            .send_single(
                "POST",
                &url,
                &std::collections::HashMap::new(),
                b"payload",
                false,
                false,
            )
            .await
            .expect_err("POST must not be retried after a connection reset");

        assert!(matches!(error, ObscuraNetError::Network(_)));
        assert_eq!(server.join().unwrap(), 1);
    }

    // See `navigation_accepts_a_folded_response_header` in client.rs: the
    // stealth transport must read a folded header as Chrome does.
    #[tokio::test]
    async fn stealth_client_accepts_a_folded_response_header() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf).await;
            let response = "HTTP/1.1 200 OK\r\nContent-Security-Policy: default-src 'self'\n  https://a.example\n  https://b.example\r\ncontent-length: 6\r\nconnection: close\r\n\r\nfolded";
            let _ = stream.write_all(response.as_bytes()).await;
            let _ = stream.shutdown().await;
        });
        let client = StealthHttpClient::with_proxy(Arc::new(CookieJar::new()), None, true);
        let url = Url::parse(&format!("http://127.0.0.1:{port}/")).unwrap();

        let resp = client
            .fetch(&url)
            .await
            .expect("a folded header must not fail the response");
        assert_eq!(resp.status, 200);
        assert_eq!(resp.text(), "folded");
    }

    async fn stealth_cacheable_fixture(
        headers: &'static str,
    ) -> (Url, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let requests = std::sync::Arc::new(AtomicUsize::new(0));
        let observed = requests.clone();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let observed = observed.clone();
                tokio::spawn(async move {
                    let mut request = [0u8; 4096];
                    let _ = stream.read(&mut request).await;
                    observed.fetch_add(1, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(80)).await;
                    let body = "globalThis.__stealthShared=1;";
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/javascript\r\nContent-Length: {}\r\n{headers}Connection: close\r\n\r\n{body}",
                        body.len(),
                    );
                    let _ = stream.write_all(response.as_bytes()).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        (Url::parse(&format!("http://{address}/shared.js")).unwrap(), requests)
    }

    #[tokio::test]
    async fn stealth_cacheable_subresources_coalesce_and_reuse_cache() {
        use std::sync::atomic::Ordering;
        let (url, network_requests) =
            stealth_cacheable_fixture("Cache-Control: public, max-age=3600\r\n").await;
        let initiator = url.join("/page.html").unwrap();
        let client = std::sync::Arc::new(StealthHttpClient::with_proxy(
            Arc::new(CookieJar::new()),
            None,
            true,
        ));
        let mut fetches = tokio::task::JoinSet::new();
        for _ in 0..16 {
            let client = client.clone();
            let url = url.clone();
            let request = crate::client::ResourceRequest::subresource(
                crate::client::ResourceType::Script,
                &initiator,
            );
            fetches.spawn(async move {
                client.fetch_resource_with_callbacks(&url, request, None).await.unwrap()
            });
        }
        while let Some(response) = fetches.join_next().await {
            assert_eq!(response.unwrap().status, 200);
        }
        assert_eq!(network_requests.load(Ordering::SeqCst), 1, "duplicates coalesce");

        // A later load is served from the cache, not the network.
        let request = crate::client::ResourceRequest::subresource(
            crate::client::ResourceType::Script,
            &initiator,
        );
        let response = client.fetch_resource_with_callbacks(&url, request, None).await.unwrap();
        assert_eq!(response.status, 200);
        assert_eq!(network_requests.load(Ordering::SeqCst), 1, "cache hit");
    }

    #[tokio::test]
    async fn stealth_responses_varying_on_unkeyed_fields_are_not_reused() {
        use std::sync::atomic::Ordering;
        let (url, network_requests) = stealth_cacheable_fixture(
            "Cache-Control: public, max-age=3600\r\nVary: Cookie\r\n",
        )
        .await;
        let initiator = url.join("/page.html").unwrap();
        let client = StealthHttpClient::with_proxy(Arc::new(CookieJar::new()), None, true);
        for _ in 0..2 {
            let request = crate::client::ResourceRequest::subresource(
                crate::client::ResourceType::Script,
                &initiator,
            );
            let response = client.fetch_resource_with_callbacks(&url, request, None).await.unwrap();
            assert_eq!(response.status, 200);
        }
        assert_eq!(network_requests.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn stealth_priority_matches_resource_type() {
        for (resource_type, expected) in [
            (crate::client::ResourceType::Script, "u=1, i"),
            (crate::client::ResourceType::Image, "u=2, i"),
            (crate::client::ResourceType::Stylesheet, "u=0, i"),
        ] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = Url::parse(&format!("http://{}/asset", listener.local_addr().unwrap())).unwrap();
            let server = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut bytes = [0; 4096];
                while !request.windows(4).any(|part| part == b"\r\n\r\n") {
                    let n = Read::read(&mut socket, &mut bytes).unwrap();
                    assert!(n > 0);
                    request.extend_from_slice(&bytes[..n]);
                }
                Write::write_all(&mut socket, b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap();
                String::from_utf8(request).unwrap()
            });
            let initiator = url.join("/page.html").unwrap();
            let client = StealthHttpClient::with_proxy(Arc::new(CookieJar::new()), None, true);
            let request = crate::client::ResourceRequest::subresource(resource_type, &initiator);
            let response = client.fetch_resource_with_callbacks(&url, request, None).await.unwrap();
            assert_eq!(response.status, 200);
            let wire = server.join().unwrap();
            let values = wire.lines().filter_map(|line| line.split_once(':'))
                .filter(|(key, _)| key.eq_ignore_ascii_case("priority"))
                .map(|(_, value)| value.trim()).collect::<Vec<_>>();
            assert_eq!(values, vec![expected], "{resource_type:?}: {wire}");
        }
    }

    #[tokio::test]
    async fn stealth_network_error_names_the_cause() {
        // A port nobody listens on: the message must say the connection was
        // refused instead of only "error sending request", and must not be a
        // Debug dump of the error structs.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let client = StealthHttpClient::with_proxy(Arc::new(CookieJar::new()), None, true);
        let url = Url::parse(&format!("http://127.0.0.1:{port}/")).unwrap();
        let message = client.fetch(&url).await.expect_err("nothing listens").to_string();
        assert!(message.to_lowercase().contains("refused"), "{message}");
        assert!(!message.contains("source: Some("), "{message}");
    }

    /// Serve one `Content-Encoding: gzip` response on an ephemeral port.
    async fn gzip_fixture() -> u16 {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();

        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let mut buf = [0u8; 1024];
                    let _ = stream.read(&mut buf).await;
                    let head = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-encoding: gzip\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                        GZIP_BODY.len()
                    );
                    let _ = stream.write_all(head.as_bytes()).await;
                    let _ = stream.write_all(GZIP_BODY).await;
                    let _ = stream.shutdown().await;
                });
            }
        });

        port
    }

    // The emulation profile advertises gzip, so origins compress. Without the
    // decoder the raw gzip bytes reach the HTML parser as document text.
    #[tokio::test]
    async fn stealth_client_decodes_gzip_response() {
        let port = gzip_fixture().await;
        let client = StealthHttpClient::with_proxy(Arc::new(CookieJar::new()), None, true);
        let url = Url::parse(&format!("http://127.0.0.1:{port}/")).unwrap();

        let resp = client.fetch(&url).await.expect("fixture must be reachable");
        assert_eq!(resp.status, 200);
        assert_eq!(resp.text(), PLAIN_BODY, "gzip body must be decompressed");
    }

    // #793: the opt-in must reach the DNS resolver. `validate_url` already
    // honours it for the localhost host, so a hostname target exercises the
    // resolver itself; before the fix the resolver was pinned to block and
    // refused loopback hostnames even with the flag set. Only the allowed
    // leg is asserted: CI sets OBSCURA_ALLOW_PRIVATE_NETWORK, which also
    // lifts the default block.
    #[tokio::test]
    async fn stealth_client_honors_allow_private_network_for_loopback_hostnames() {
        let port = gzip_fixture().await;
        let client = StealthHttpClient::with_proxy(Arc::new(CookieJar::new()), None, true);
        let url = Url::parse(&format!("http://localhost:{port}/")).unwrap();

        let resp = client
            .fetch(&url)
            .await
            .expect("loopback hostname must be reachable with the opt-in");
        assert_eq!(resp.status, 200);
    }
}
