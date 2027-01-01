# Versioning & Multi-Platform Releases

**openbro** uses **Semantic Versioning** (`MAJOR.MINOR.PATCH`, plus optional pre-release tags like `1.1.0-beta.1`, `1.1.0-alpha.1`, `1.1.0-rc.1`).

Versions are kept synchronized across all three targets:
- `Cargo.toml` (root workspace & desktop crate)
- `crates/openbro-core/Cargo.toml` (shared Rust core)
- `android/app/build.gradle.kts` (`versionName` and auto-incremented `versionCode`)

## Workflows & Actions

| File | Purpose |
|---|---|
| `.github/actions/version-control/action.yml` | Reusable composite action that validates SemVer sync, bumps versions across Cargo + Gradle, and generates `CHANGELOG.md` notes |
| `.github/workflows/ci.yml` | Checks version sync, runs `cargo test` & release builds on **Linux** and **Windows**, and builds the **Android** debug APK on every push/PR to `main` |
| `.github/workflows/release.yml` | Triggered on `v*.*.*` tag pushes or manual dispatch; builds **Linux**, **Windows**, and **Android (APK & AAB)**, computes `SHA256SUMS.txt`, and publishes a GitHub Release |
| `scripts/release.sh` | Local POSIX helper to bump versions, update `CHANGELOG.md`, commit, and tag |

## Publishing a Release

### Option 1: From GitHub Actions (recommended)
1. Open **Actions → Release (Windows, Linux, Android) → Run workflow**.
2. Pick `patch`, `minor`, `major`, `prerelease`, or `custom` (with an explicit version).
3. GitHub bumps all version files, commits with `[skip ci]`, pushes tag `v<version>`, builds all 3 platforms, and publishes the release automatically.

### Option 2: From your terminal
```sh
./scripts/release.sh patch      # or minor, major, prerelease, or 1.2.0
git push origin main --tags
```

## Release Artifacts

Every version on the **Releases** tab includes:
- **Windows (x64):** `openbro-<version>-windows-x64-portable.zip` (`openbro_core.dll`, docs, license)
- **Linux (x86_64):** `openbro-<version>-linux-x86_64.tar.gz` (`libopenbro_core.so`, docs, license)
- **Android (arm64-v8a / armeabi-v7a / x86_64):** `openbro-<version>-android.apk` & `openbro-<version>-android.aab`
- **Verification:** `SHA256SUMS.txt`
