#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ $(uname -s) != Darwin ]]; then
    echo "Please build the macOS package on a Mac." >&2
    exit 1
fi

build=(build --release --locked --target-dir target)
universal=0
guide=0
for arg in "$@"; do
    case "$arg" in
        --offline) build+=(--offline) ;;
        --universal) universal=1 ;;
        --guide) guide=1 ;;
        *) echo "Usage: $0 [--offline] [--universal] [--guide]" >&2; exit 2 ;;
    esac
done
export MACOSX_DEPLOYMENT_TARGET=11.0
if (( universal )); then
    build+=(--target aarch64-apple-darwin --target x86_64-apple-darwin)
fi
cargo "${build[@]}"
package=$(cargo pkgid --locked --offline)
version=${package##*[@#]}
name=一字成军

# Stage only this platform's files, even when dist also contains Windows builds.
mkdir -p dist
work=$(mktemp -d dist/.word-army.XXXXXX)
trap 'rm -r "$work"' EXIT
stage="$work/package"
app="$stage/$name.app"
contents="$app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"
binary="$contents/MacOS/word-army"
if (( universal )); then
    lipo -create target/{aarch64,x86_64}-apple-darwin/release/word-army -output "$binary"
    lipo "$binary" -verify_arch arm64
    lipo "$binary" -verify_arch x86_64
    arch=universal
else
    install -m 755 target/release/word-army "$binary"
    arch=$(lipo -archs "$binary")
fi
zip="$name-v$version-macOS-$arch.zip"
sed "s/{{VERSION}}/$version/g" assets/Info.plist > "$contents/Info.plist"
plutil -lint "$contents/Info.plist"
mkdir "$work/word-army.iconset"
xcrun clang -fobjc-arc -framework Foundation -framework CoreGraphics -framework ImageIO \
    scripts/macos-icons.m -o "$work/icons"
"$work/icons" assets/word-army.ico "$work/word-army.iconset"
iconutil --convert icns --output "$contents/Resources/word-army.icns" "$work/word-army.iconset"
cp THIRD-PARTY-NOTICES.txt "$contents/Resources/"
cp 使用说明.txt THIRD-PARTY-NOTICES.txt "$stage/"
if (( guide )); then
    node scripts/build-guide.cjs
    cp "dist/$name-武器图鉴.html" "$stage/"
fi

# Local ad-hoc signature. This does not notarize the app for distribution.
codesign --force --sign - "$app"
codesign --verify --strict --all-architectures "$app"
ditto -c -k --norsrc "$stage" "$work/$zip"
if [[ -e "dist/$name.app" ]]; then
    mv "dist/$name.app" "$work/previous.app"
fi
mv "$app" "$work/$zip" dist/
shasum -a 256 "dist/$name.app/Contents/MacOS/word-army" "dist/$zip"
