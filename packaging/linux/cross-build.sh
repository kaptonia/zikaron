#!/bin/bash
# Build the Linux x86_64 packages (.deb and AppImage) from another host, such as a Mac.
#
# Usage: packaging/linux/cross-build.sh
#
# Needs: zig, cargo-zigbuild (`cargo install --locked cargo-zigbuild`), mksquashfs, python3, curl.
# The binaries target glibc 2.31 (Ubuntu 20.04 and later). On a Linux machine, packaging/linux/build.sh
# does the same natively.
#
# Output goes to dist/: zikaron-desk_<version>_amd64.deb and ZIKARON-<version>-x86_64.AppImage.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
TRIPLE=x86_64-unknown-linux-gnu
TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
DIST="$ROOT/dist"
WORK="$DIST/linux-work"
PACK="$TARGET_DIR/release/zikaron-pack"
NOTICE_TARGET="$TRIPLE"
# Every date the packages record: the moment of the commit being built, unless SOURCE_DATE_EPOCH says another
# (make_deb.py and mksquashfs read it).
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct 2>/dev/null || echo 0)}"
# The AppImage runtime (type2-runtime 8f39b89) is pinned by its bytes. It is the head of the AppImage of an
# earlier full release of ours, whose files stay as they are: that AppImage is fetched and its first bytes are cut
# off and checked, without running it (`zikaron-pack appimage-runtime` says which release, and cuts). A file given
# as APPIMAGE_RUNTIME is used instead, checked alike.

# Keep local paths (home directory, checkout, build directory) out of the shipped binaries: the packaging tool
# is built first and gives the flags, from the one table of path mappings (`zikaron-pack rustflags`).
# The packaging pieces run here, on the building machine.
cargo build --release --locked -p zikaron-pack
VERSION="$("$PACK" version)"
CARGO_ENCODED_RUSTFLAGS="$("$PACK" rustflags --target-dir "$TARGET_DIR")"
export CARGO_ENCODED_RUSTFLAGS
rustup target add "$TRIPLE" >/dev/null
cargo zigbuild --release --locked --target "$TRIPLE.2.31" -p app -p zikaron-cli
BIN="$TARGET_DIR/$TRIPLE/release"
# The built binaries carry no path of this machine (`zikaron-pack no-paths`); no package is made if they do.
"$PACK" no-paths "$BIN/app" "$BIN/zikaron"
# Each binary needs only the libraries its closed table names (`zikaron-pack elf-needed`); no package is made if one needs another.
"$PACK" elf-needed "$BIN/app" "$BIN/zikaron"

rm -rf "$WORK"
mkdir -p "$WORK" "$DIST"
# The notices for everything the packages install, with the licences of the three fonts this build embeds.
"$PACK" notices --target "$NOTICE_TARGET" --root app --root zikaron-cli \
  --with crates/zikaron-ui/fonts/OFL-Inter.txt --with crates/zikaron-ui/fonts/OFL-JetBrainsMono.txt \
  --with crates/zikaron-ui/fonts/OFL-NotoSansSC.txt --out "$WORK/THIRD-PARTY-LICENSES.txt"
"$PACK" own-licences --page "$WORK/copyright"

stage() {
  local root="$1"
  install -d "$root/usr/bin" "$root/usr/share/applications" "$root/usr/share/doc/zikaron-desk" \
    "$root/usr/share/icons/hicolor/scalable/apps"
  install -m755 "$BIN/app" "$root/usr/bin/zikaron-desk"
  install -m755 "$BIN/zikaron" "$root/usr/bin/zikaron"
  # The toolchain words in each binary's `.comment` (not loaded at run time) zeroed in the staged copies.
  "$PACK" elf-comment "$root/usr/bin/zikaron-desk" "$root/usr/bin/zikaron"
  install -m644 packaging/linux/zikaron-desk.desktop "$root/usr/share/applications/zikaron-desk.desktop"
  for s in 16 24 32 48 64 128 256 512; do
    install -d "$root/usr/share/icons/hicolor/${s}x${s}/apps"
    install -m644 "packaging/icon/hicolor/$s.png" "$root/usr/share/icons/hicolor/${s}x${s}/apps/zikaron-desk.png"
  done
  install -m644 packaging/icon/zikaron.svg "$root/usr/share/icons/hicolor/scalable/apps/zikaron-desk.svg"
  install -m644 "$WORK/copyright" "$root/usr/share/doc/zikaron-desk/copyright"
  "$PACK" own-licences --into "$root/usr/share/doc/zikaron-desk"
  install -m644 "$WORK/THIRD-PARTY-LICENSES.txt" "$root/usr/share/doc/zikaron-desk/THIRD-PARTY-LICENSES.txt"
}

# .deb: an ar archive of debian-binary, control.tar.gz and data.tar.gz, every file owned by root.
DEB_ROOT="$WORK/deb"
stage "$DEB_ROOT"
DEB="$DIST/zikaron-desk_${VERSION}_amd64.deb"
python3 packaging/linux/make_deb.py "$DEB_ROOT" packaging/linux/control "$VERSION" amd64 "$DEB"

# AppImage: the AppImage runtime followed by a squashfs image of the AppDir.
APPDIR="$WORK/ZIKARON.AppDir"
stage "$APPDIR"
cp packaging/linux/zikaron-desk.desktop "$APPDIR/zikaron-desk.desktop"
cp packaging/icon/hicolor/256.png "$APPDIR/zikaron-desk.png"
ln -s zikaron-desk.png "$APPDIR/.DirIcon"
cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/zikaron-desk" "$@"
EOF
chmod 755 "$APPDIR/AppRun"
RUNTIME="${APPIMAGE_RUNTIME:-$WORK/runtime-x86_64}"
if [ ! -f "$RUNTIME" ]; then
  RUNTIME_URL="$("$PACK" appimage-runtime --url --arch x86_64)"
  curl -fsSL -o "$WORK/released.AppImage" "$RUNTIME_URL"
  "$PACK" appimage-runtime --cut "$WORK/released.AppImage" --arch x86_64 --out "$RUNTIME"
fi
"$PACK" appimage-runtime "$RUNTIME" --arch x86_64
mksquashfs "$APPDIR" "$WORK/image.squashfs" -root-owned -noappend -comp zstd -quiet -no-xattrs
APPIMAGE="$DIST/ZIKARON-$VERSION-x86_64.AppImage"
cat "$RUNTIME" "$WORK/image.squashfs" > "$APPIMAGE"
chmod 755 "$APPIMAGE"

rm -rf "$WORK"
( cd "$DIST" && shasum -a 256 "$(basename "$DEB")" "$(basename "$APPIMAGE")" > "SHA256SUMS-linux-x86_64.txt" )
echo "built: $DEB"
echo "built: $APPIMAGE"
