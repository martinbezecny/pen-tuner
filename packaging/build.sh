#!/usr/bin/env bash
# Builds dist/Pen_Tuner-x86_64.AppImage and dist/Pen_Tuner.exe.
set -euo pipefail
cd "$(dirname "$0")/.."

linux=x86_64-unknown-linux-gnu
windows=x86_64-pc-windows-gnu
cargo build --release -p pen-tuner --target "$windows"
# Zig links against glibc 2.31, so the AppImage also starts on systems from 2020.
cargo zigbuild --release -p pen-tuner --target "$linux.2.31"

mkdir -p dist
cp "target/$windows/release/pen-tuner.exe" dist/Pen_Tuner.exe

appdir=$(mktemp -d)
trap 'rm -rf "$appdir"' EXIT
chmod 755 "$appdir"
install -Dm755 "target/$linux/release/pen-tuner" "$appdir/usr/bin/pen-tuner"
install -Dm644 packaging/pen-tuner.desktop "$appdir/pen-tuner.desktop"
install -Dm644 packaging/pen-tuner.png "$appdir/pen-tuner.png"
ln -s usr/bin/pen-tuner "$appdir/AppRun"
ARCH=x86_64 appimagetool --no-appstream "$appdir" dist/Pen_Tuner-x86_64.AppImage
