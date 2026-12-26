use cipher_core::build_info;

#[test]
fn build_info_reports_product_version_and_rust_toolchain() {
    let info = build_info();
    assert_eq!(info.product, "Cipher Trader");
    assert_eq!(info.version, "0.1.0-dev");
    assert!(info.compiler.contains("rustc"));
    assert_eq!(info.rust_edition, 2024);
    assert_eq!(info.debug, cfg!(debug_assertions));
}
