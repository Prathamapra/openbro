# Versioning & Releases

openbro uses **Semantic Versioning** (`MAJOR.MINOR.PATCH`, plus optional pre-release tags like `-alpha.1`, `-beta.1`, `-rc.1`).

Every pushed git tag matching `v*.*.*` automatically triggers `.github/workflows/release.yml`, which builds and attaches artifacts for **Windows**, **Linux**, and **Android** to the **GitHub Releases** page so users can download **any version** at any time.

## Publishing a new version

```sh
./scripts/release.sh 1.0.0
git push origin main --tags
```

Or trigger a custom version manually under **Actions → Release (Windows, Linux, Android) → Run workflow**.

## Downloading older versions

Open the repository's **Releases** tab on GitHub to pick any previous or latest tag (`v1.0.0`, `v1.1.0-beta.1`, etc.) and download:

- **Windows (x64):** `openbro-<version>-windows-x64-portable.zip`
- **Linux (x86_64):** `openbro-<version>-linux-x86_64.tar.gz`
- **Android (arm64/arm/x86_64):** `openbro-<version>-android.apk` & `.aab`
- **Verification:** `SHA256SUMS.txt`
