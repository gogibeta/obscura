//! Experimental Linux WebGL 1 backend for canvas.getContext("webgl").
//!
//! The native-webgl Cargo feature compiles the JavaScript binding (the CLI
//! render build enables it). At runtime the binding discovers the
//! obscura-webgl-helper sibling executable and an ANGLE/SwiftShader runtime
//! directory; OBSCURA_WEBGL_HELPER / OBSCURA_WEBGL_RUNTIME_DIR override the
//! discovery and OBSCURA_WEBGL_ENABLE=0 disables WebGL. The helper needs
//! bubblewrap and Linux user namespaces. Ordinary pages do not start it or
//! load graphics libraries; each WebGL context starts a separate sandboxed
//! helper on demand.
//!
//! The backend caps context count, memory, command sizes and helper CPU time.
//! It retains at most four contexts per document; removing a canvas does not
//! free its context while the document is alive.
//! The five-second CPU budget is cumulative for each helper, so long-running
//! graphics pages can lose their context. WebGL 2 and some WebGL 1 operations,
//! including video textures, are not implemented. The JavaScript binding
//! exposes only capabilities and extensions backed by the native runtime.
//!
//! Session is the bounded command API used by the browser binding; probe
//! validates a runtime directory without creating a browser page.

#[cfg(target_os = "linux")]
mod process;
#[cfg(target_os = "linux")]
pub use process::probe;
pub mod protocol;
#[cfg(target_os = "linux")]
pub use process::render;
#[cfg(target_os = "linux")]
pub use process::{BatchResult, CommandError, Session, WebGlAttributes};
