#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 1 ]; then
  echo "Usage: ./scripts/release.sh <version>  (example: 1.0.0 or 1.1.0-beta.1)"
  exit 1
fi

VERSION="$1"
TAG="v${VERSION}"

# Update root Cargo.toml version
sed -i.bak -E "s/^version = "[^"]+"/version = "${VERSION}"/" Cargo.toml
rm -f Cargo.toml.bak

# Update Android versionName
if [ -f android/app/build.gradle.kts ]; then
  sed -i.bak -E "s/versionName = "[^"]+"/versionName = "${VERSION}"/" android/app/build.gradle.kts
  rm -f android/app/build.gradle.kts.bak
fi

git add Cargo.toml android/app/build.gradle.kts CHANGELOG.md
git commit -m "chore(release): ${TAG}"
git tag -a "${TAG}" -m "openbro ${TAG}"

echo "Created tag ${TAG}. Run: git push origin main --tags"
