# Changelog

## [1.0.0] - 2026-12-31

### Added
- Unified **openbro** cross-platform repository (Windows, Linux, Android).
- Replaced OS native WebKit/WebView2/WKWebView with **Mozilla Gecko** (`libxul` on desktop, **GeckoView** on Android).
- Shared `crates/openbro-core` Rust library compiled for desktop and Android JNI (`cargo-ndk`).
- Interactive **openbro** logo on desktop and Android (`OpenBroLogoView`).
- GitHub Actions CI (`.github/workflows/ci.yml`) and multi-platform versioned Releases (`.github/workflows/release.yml`).
- `scripts/release.sh` and `VERSIONING.md` for semantic version tags.
