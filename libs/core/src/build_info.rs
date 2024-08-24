#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildInfo {
    pub product: &'static str,
    pub version: &'static str,
    pub compiler: &'static str,
    pub rust_edition: u32,
    pub debug: bool,
}

#[must_use]
pub const fn build_info() -> BuildInfo {
    BuildInfo {
        product: "Cipher Trader",
        version: env!("CARGO_PKG_VERSION"),
        compiler: env!("CIPHER_RUSTC_VERSION"),
        rust_edition: 2024,
        debug: cfg!(debug_assertions),
    }
}
