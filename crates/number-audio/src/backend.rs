#[cfg(not(target_arch = "wasm32"))]
#[path = "backend_cpal.rs"]
mod platform_backend;

#[cfg(target_arch = "wasm32")]
#[path = "backend_web.rs"]
mod platform_backend;

pub use platform_backend::AudioOutputBackend;
