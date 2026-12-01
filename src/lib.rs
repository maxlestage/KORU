//! KORU's presentation website, written in Rust with Paquets: the texts, routes,
//! illustrations and islands shared by the server and the browser, the server (native)
//! and the browser bundle (WebAssembly).

pub mod art;
pub mod i18n;
pub mod islands;
pub mod play;
pub mod routes;
pub mod style;

#[cfg(not(target_arch = "wasm32"))]
pub mod server;

#[cfg(target_arch = "wasm32")]
pub mod client;
