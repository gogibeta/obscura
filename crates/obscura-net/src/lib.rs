pub mod client;
pub(crate) mod client_hints;
mod document_progress;
pub use document_progress::{DocumentInterruption, DocumentProgress, DocumentRequest, DocumentResponse, InterruptedDocument};
pub mod cookies;
pub mod encoding;
pub mod interceptor;
pub mod robots;
pub mod blocklist;
#[cfg(feature = "stealth")]
pub mod wreq_client;

pub use client::{
    canonical_header_rank, env_allows_private_network, is_forbidden_ip, priority_for_resource_type,
    request_referrer, sort_header_pairs, sorted_header_entries,
    CallbackRegistry, ObscuraHttpClient, ObscuraNetError, RequestCallback, RequestCredentials,
    RequestHop, RequestInfo, RequestMode, ResourceRequest, ResourceType, Response, ResponseCallback,
    SsrfGuardResolver,
};
pub use cookies::{
    canonical_domain, default_cookie_path, same_site, CookieInfo, CookieJar, SameSiteContext,
};
pub use encoding::{
    decode_non_html, decode_response, decode_response_with_name, decode_with_label, label_name,
    url_encode_query,
};
pub use robots::RobotsCache;
pub use blocklist::{is_blocked as is_tracker_blocked, tracker_blocking_enabled, tracker_blocking_from_env};
#[cfg(feature = "stealth")]
pub use wreq_client::{
    stealth_transport_major, StealthHttpClient, STEALTH_NAVIGATOR_PLATFORM, STEALTH_UA_PLATFORM,
    STEALTH_UA_PLATFORM_VERSION, STEALTH_USER_AGENT, WREQ_MAX_CHROME_MAJOR,
};

mod operator_hint;
pub use operator_hint::private_network_error_hint;
