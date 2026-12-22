#!/bin/bash
# Check the finished Linux packages in a folder: what is read here is the packages themselves, unpacked again,
# not the files they were made from.
#
# Usage: packaging/linux/check-packages.sh [--start] [<folder>]   (dist when none is named)
#
# Each package's sum is the one written beside it. No file in any of them carries a path of this machine
# (`zikaron-pack no-paths`). The AppImage begins with the pinned runtime. The programs of the .deb and the
# AppImage ask for no glibc past 2.31; the server programs link no library.
# With --start (Linux x86_64, as a user who may use sudo) the .deb is installed and the programs are started: the
# command line says its version, and the window program, given an argument, refuses it by name and ends, which
# needs no display. The AppImage is started through its own runtime, extracting, so FUSE is not needed.
#
# Needs: python3, ar, tar, unsquashfs, shasum.
set -euo pipefail

PRODUCT=zikaron
STEM=ZIKARON
WINDOW=zikaron-desk
GLIBC=2.31

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
START=no
if [ "${1:-}" = "--start" ]; then START=yes; shift; fi
DIST="$(cd "${1:-$ROOT/dist}" && pwd)"
cd "$ROOT"
PACK="${CARGO_TARGET_DIR:-$ROOT/target}/release/$PRODUCT-pack"
VERSION="$("$PACK" version)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
stop() { echo "check-packages.sh: $*" >&2; exit 1; }

for SUMS in "$DIST"/SHA256SUMS-linux-x86_64.txt "$DIST"/SHA256SUMS-server-linux.txt; do
  ( cd "$DIST" && shasum -a 256 -c "$(basename "$SUMS")" )
done

# Every regular file under a folder, given to the scan at once.
scan() {
  local files=() said
  while IFS= read -r -d '' f; do files+=("$f"); done < <(find "$1" -type f -print0)
  [ ${#files[@]} -gt 0 ] || stop "$2 unpacked to nothing"
  said="$("$PACK" no-paths "${files[@]}")" || stop "$2 carries a path of this machine"
  echo "$2: $said"
}

# The highest glibc a program asks for, read from the version names it carries.
glibc() {
  local top
  top="$(LC_ALL=C grep -aoE 'GLIBC_[0-9]+(\.[0-9]+)+' "$1" | sed 's/^GLIBC_//' | sort -uV | tail -1)"
  [ -n "$top" ] || stop "$2 names no glibc version"
  [ "$(printf '%s\n%s\n' "$top" "$GLIBC" | sort -V | tail -1)" = "$GLIBC" ] || stop "$2 asks for glibc $top, past $GLIBC"
  echo "$2: glibc $top at most"
}

DEB="$DIST/${WINDOW}_${VERSION}_amd64.deb"
mkdir "$WORK/deb"
ar p "$DEB" data.tar.gz | tar -xzf - -C "$WORK/deb"
scan "$WORK/deb" "$(basename "$DEB")"

APPIMAGE="$DIST/$STEM-$VERSION-x86_64.AppImage"
# The image begins where the runtime's ELF file ends.
AT="$(python3 -c 'import struct, sys
h = open(sys.argv[1], "rb").read(64)
print(struct.unpack_from("<Q", h, 40)[0] + struct.unpack_from("<H", h, 58)[0] * struct.unpack_from("<H", h, 60)[0])' "$APPIMAGE")"
head -c "$AT" "$APPIMAGE" > "$WORK/runtime"
"$PACK" appimage-runtime "$WORK/runtime" --arch x86_64
unsquashfs -quiet -no-progress -offset "$AT" -dest "$WORK/appimage" "$APPIMAGE" >/dev/null
scan "$WORK/appimage" "$(basename "$APPIMAGE")"

for TREE in deb appimage; do
  for PROGRAM in "$WINDOW" "$PRODUCT"; do
    glibc "$WORK/$TREE/usr/bin/$PROGRAM" "$TREE $PROGRAM"
  done
done

for ARCH in x86_64 aarch64; do
  NAME="$PRODUCT-$VERSION-linux-$ARCH-musl"
  mkdir "$WORK/$ARCH"
  tar -xzf "$DIST/$NAME.tar.gz" -C "$WORK/$ARCH"
  scan "$WORK/$ARCH" "$NAME.tar.gz"
  "$PACK" elf-static "$WORK/$ARCH/$NAME/$PRODUCT"
done
[ "$START" = yes ] || exit 0

ASK='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"check-packages","version":"0"}}}'
says_version() {
  local said
  said="$(printf '%s\n' "$ASK" | "$1" mcp | python3 -c 'import json, sys; print(json.loads(sys.stdin.readline())["result"]["serverInfo"]["version"])')"
  [ "$said" = "$VERSION" ] || stop "$2 says version $said, not $VERSION"
  echo "$2: started, version $said"
}
refuses_words() {
  local label="$1" said code=0
  shift
  said="$("$@" 2>&1)" || code=$?
  [ "$code" = 2 ] && grep -q '^E_ARGS ' <<< "$said" || stop "$label did not start and refuse the argument (exit $code): $said"
  echo "$label: started, refused an argument by name"
}

says_version "$WORK/x86_64/$PRODUCT-$VERSION-linux-x86_64-musl/$PRODUCT" "server x86_64"
sudo apt-get install -y "$DEB" >/dev/null
says_version "/usr/bin/$PRODUCT" "installed .deb, command line"
refuses_words "installed .deb, window program" "/usr/bin/$WINDOW" check
cp "$APPIMAGE" "$WORK/run.AppImage"
chmod +x "$WORK/run.AppImage"
refuses_words "AppImage through its runtime" "$WORK/run.AppImage" --appimage-extract-and-run check
( cd "$WORK" && ./run.AppImage --appimage-extract >/dev/null )
says_version "$WORK/squashfs-root/usr/bin/$PRODUCT" "AppImage, command line"
