# Versioning & Multi-Platform Releases

**openbro** uses **Semantic Versioning** (`MAJOR.MINOR.PATCH`, plus optional pre-release tags like `1.1.0-beta.1`, `1.1.0-alpha.1`, `1.1.0-rc.1`).

Versions are kept synchronized across all targets:
- `Cargo.toml` (root workspace)
- `crates/openbro-core/Cargo.toml` (shared Rust privacy core)
- `crates/openbro-desktop/Cargo.toml` (standalone Linux & Windows browser binary)
- `android/app/build.gradle.kts` (`versionName` and auto-incremented `versionCode`)

## Workflows & Actions

| File | Purpose |
|---|---|
| `.github/actions/version-control/action.yml` | Reusable composite action that validates SemVer sync, bumps all Cargo + Gradle versions, and generates `CHANGELOG.md` notes |
| `.github/workflows/ci.yml` | Checks version sync, builds standalone **Linux** & **Windows** browsers, and builds the **Android** debug APK on every push/PR to `main` |
| `.github/workflows/release.yml` | Triggered on `v*.*.*` tag pushes or manual dispatch; builds standalone **Linux**, **Windows**, and signed **Android (APK & AAB)** releases with `SHA256SUMS.txt` |
| `scripts/release.sh` | Local POSIX helper to bump versions, update `CHANGELOG.md`, commit, and tag |

## Installing Release Artifacts

### Linux (x86_64)
```sh
tar -xzf openbro-*-linux-x86_64.tar.gz
cd openbro-*-linux-x86_64
./install.sh
openbro
```
(Requires system `libwebkit2gtk-4.1` and `libgtk-3` runtime libraries, pre-installed on most desktop distros.)

### Windows (x64)
Unzip `openbro-<version>-windows-x64-portable.zip` and double-click **`openbro.exe`** (uses built-in Microsoft Edge WebView2 on Windows 10/11).

### Android (arm64-v8a / armeabi-v7a / x86_64)
Download and install **`openbro-<version>-android.apk`** (powered by Mozilla GeckoView + Rust JNI core; signed with release secrets if configured, or debug-signed for immediate sideloading).

## Publishing a Release

- **GitHub Actions:** **Actions → Release (Windows, Linux, Android) → Run workflow** (pick `patch`, `minor`, `major`, `prerelease`, or `custom`).
- **Terminal:** `./scripts/release.sh patch && git push origin main --tags`.
