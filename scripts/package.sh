#!/usr/bin/env bash
# Builds the release packages for one target.
#
# Usage: scripts/package.sh <target> <tag> <label>
#   e.g. scripts/package.sh aarch64-apple-darwin v0.1.0 macos-aarch64
#
# Run `cargo build --release -p kite-ui --target <target>` first.
# Results go to dist/. A platform-<label>.txt line feeds the README platform badges.
set -euo pipefail

target=$1
version=${2#v}
label=$3
dist=dist
stage="kite-$version-$label"
bin="target/$target/release/kite"
[[ $target == *windows* ]] && bin="$bin.exe"

package_zip() {
  7z a -tzip "$dist/$stage.zip" "$stage" > /dev/null
}

package_tar() {
  tar czf "$dist/$stage.tar.gz" "$stage"
}

package_macos() {
  local app="build/Kite.app"
  rm -rf build && mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" build/dmg
  cp "$bin" "$app/Contents/MacOS/kite"
  cp assets/icons/kite.icns "$app/Contents/Resources/kite.icns"
  sed "s/@VERSION@/$version/g" assets/macos/Info.plist.template > "$app/Contents/Info.plist"
  codesign --force --deep --sign - "$app"
  cp -R "$app" build/dmg/ && ln -s /Applications build/dmg/Applications
  hdiutil create -volname "Kite" -srcfolder build/dmg -ov -format UDZO "$dist/$stage.dmg"
}

package_deb() {
  local arch root=build/deb
  arch=$(dpkg --print-architecture)
  rm -rf "$root" && mkdir -p "$root/DEBIAN" "$root/usr/bin" "$root/usr/share/applications"
  install -m 755 "$bin" "$root/usr/bin/kite"
  install -m 644 assets/linux/kite.desktop "$root/usr/share/applications/kite.desktop"
  for size in 16 32 48 64 128 256 512; do
    local dir="$root/usr/share/icons/hicolor/${size}x${size}/apps"
    mkdir -p "$dir" && install -m 644 "assets/icons/icon-$size.png" "$dir/kite.png"
  done
  cat > "$root/DEBIAN/control" <<CONTROL
Package: kite
Version: $version
Section: devel
Priority: optional
Architecture: $arch
Depends: libc6, libgl1, libxkbcommon0
Maintainer: Kite contributors <noreply@github.com>
Homepage: https://github.com/slipum/kite
Description: Fast, open-source desktop HTTP client
 A lightweight alternative to Postman. Requests are plain files in a folder.
CONTROL
  dpkg-deb --build --root-owner-group "$root" "$dist/kite_${version}_${arch}.deb"
}

# The AppImage does not bundle system libraries (GL, xkbcommon): it relies on the desktop.
package_appimage() {
  local arch appdir=build/Kite.AppDir
  arch=$(uname -m)
  rm -rf "$appdir" && mkdir -p "$appdir/usr/bin"
  install -m 755 "$bin" "$appdir/usr/bin/kite"
  cp assets/linux/kite.desktop "$appdir/kite.desktop"
  cp assets/icons/icon-256.png "$appdir/kite.png"
  printf '#!/bin/sh\nexec "$(dirname "$(readlink -f "$0")")/usr/bin/kite" "$@"\n' > "$appdir/AppRun"
  chmod +x "$appdir/AppRun"
  curl -fsSL -o build/appimagetool \
    "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$arch.AppImage"
  chmod +x build/appimagetool
  ARCH=$arch build/appimagetool --appimage-extract-and-run "$appdir" "$dist/Kite-$version-$arch.AppImage"
}

# One line for the README badges: name|minimum version|architecture|color|logo|logo color.
# scripts/update_readme_platforms.sh turns these lines into shields.io badges.
platform_row() {
  local name min color logo logo_color arch=${target%%-*}
  case $target in
    *apple*)
      name=macOS; min="${MACOSX_DEPLOYMENT_TARGET:-11.0}"; min="${min%.0}+"
      color=000000; logo=apple; logo_color=white ;;
    *linux*)
      name=Linux; min="glibc $(ldd --version | head -n 1 | grep -o '[0-9][0-9.]*$')+"
      color=FCC624; logo=linux; logo_color=black ;;
    *windows*)
      name=Windows; min="10+"
      color=0078D4; logo=windows; logo_color=white ;;
  esac
  echo "$name|$min|$arch|$color|$logo|$logo_color" > "$dist/platform-$label.txt"
}

mkdir -p "$dist" build
rm -rf "$stage" && mkdir -p "$stage"
cp "$bin" LICENSE README.md "$stage/"

case $target in
  *windows*) package_zip ;;
  *apple*) package_macos && package_tar ;;
  *linux*)
    package_tar
    package_deb
    package_appimage || echo "::warning::AppImage was not built for $label"
    ;;
esac
platform_row
ls -la "$dist"
