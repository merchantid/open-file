#!/bin/sh
# Bangun Open File untuk macOS jadi satu bundel yang bisa diklik dua kali.
#
#   ./scripts/build-mac.sh                 universal (arm64 + Intel)
#   ./scripts/build-mac.sh arm64           satu arsitektur saja, lebih cepat
#   ./scripts/build-mac.sh --skip-ui       pakai ui/build yang sudah ada
#
# Hasilnya:
#   out/Open File.app          klik dua kali: server jalan, browser terbuka
#   out/open-file-<versi>-macos-<arsitektur>.zip
#
# Padanan Windows-nya scripts/build.ps1 + scripts/package.ps1. Yang mac dibangun dari mesin ini,
# bukan dari workflow, karena penandatanganannya memakai Developer ID yang ada di Mac ini.
set -eu
cd "$(dirname "$0")/.."

ARCH=""
SKIP_UI=""
for a in "$@"; do
	case "$a" in
		--skip-ui) SKIP_UI=1 ;;
		arm64 | aarch64) ARCH=aarch64-apple-darwin ;;
		x64 | x86_64 | intel) ARCH=x86_64-apple-darwin ;;
		universal) ARCH="aarch64-apple-darwin x86_64-apple-darwin" ;;
		*) echo "Pilihan tidak dikenal: $a (pakai arm64, x64, universal, --skip-ui)" >&2; exit 2 ;;
	esac
done
[ -n "$ARCH" ] || ARCH="aarch64-apple-darwin x86_64-apple-darwin"
NAMA_ARCH=universal
[ "$ARCH" = "aarch64-apple-darwin" ] && NAMA_ARCH=arm64
[ "$ARCH" = "x86_64-apple-darwin" ] && NAMA_ARCH=x64

# Versinya satu sumber: server-rs/Cargo.toml, sama seperti di package.ps1.
VERSI=$(sed -n 's/^version = "\(.*\)"/\1/p' server-rs/Cargo.toml | head -1)
[ -n "$VERSI" ] || { echo "Tidak ada version di server-rs/Cargo.toml" >&2; exit 1; }

APP="out/Open File.app"
ISI="$APP/Contents"
ZIP="out/open-file-$VERSI-macos-$NAMA_ARCH.zip"
# macOS 12 Monterey: Mac paling tua yang masih dapat pembaruan keamanan saat ini.
MIN_MACOS=12.0

if [ -z "$SKIP_UI" ]; then
	echo "Membangun UI..."
	# --no-save: bun di mesin ini menulis lockfile versi lain, dan rilis tidak boleh
	# memunculkan perubahan yang tidak disengaja di ui/bun.lock.
	( cd ui && bun install --no-save && bun run build )
fi
[ -f ui/build/index.html ] || { echo "Belum ada ui/build/index.html" >&2; exit 1; }

echo "Membangun server ($NAMA_ARCH)..."
for t in $ARCH; do
	rustup target add "$t" >/dev/null 2>&1 || true
	( cd server-rs && MACOSX_DEPLOYMENT_TARGET=$MIN_MACOS cargo build --release --locked --target "$t" )
done

rm -rf "$APP"
mkdir -p "$ISI/MacOS" "$ISI/Resources"

# shellcheck disable=SC2086
set -- $ARCH
if [ $# -gt 1 ]; then
	lipo -create -output "$ISI/MacOS/open-file-server" \
		$(for t in "$@"; do printf 'server-rs/target/%s/release/open-file ' "$t"; done)
else
	cp "server-rs/target/$1/release/open-file" "$ISI/MacOS/open-file-server"
fi

# UI disajikan dari disk, persis seperti di Windows — hanya letaknya yang ikut aturan bundel.
mkdir -p "$ISI/Resources/ui"
cp -R ui/build "$ISI/Resources/ui/build"
cp LICENSE NOTICE README.md "$ISI/Resources/"

# Klik dua kali pada bundel tidak bisa membawa argumen, jadi di sinilah `--ui-dir` dan `--open`
# ditambahkan — padanan open-file.cmd di zip Windows.
cat > "$ISI/MacOS/open-file" <<'SH'
#!/bin/sh
# Open File. Apache-2.0.
set -u
ISI=$(cd "$(dirname "$0")/.." && pwd)
PORT=${OPEN_FILE_PORT:-5378}

# Sudah ada yang berjalan: buka tabnya saja. Salinan kedua cuma akan gagal merebut port yang
# sama, dan tanpa jendela terminal kegagalan itu tidak kelihatan di mana pun.
if nc -z 127.0.0.1 "$PORT" 2>/dev/null; then
	exec open "http://localhost:$PORT/"
fi

# Servernya dilepas ke latar, lalu skrip ini selesai. Kalau skripnya yang tinggal hidup,
# macOS menganggap aplikasinya sedang berjalan: klik ikon berikutnya cuma jadi "reopen" yang
# tidak bisa ditangani proses tanpa event loop, jadi tidak ada tab yang terbuka. Dengan
# dilepas, tiap klik menjalankan skrip ini lagi dan sampai ke cabang di atas.
nohup "$ISI/MacOS/open-file-server" --ui-dir "$ISI/Resources/ui/build" --open "$@" \
	>/dev/null 2>&1 &
SH
chmod +x "$ISI/MacOS/open-file"

printf 'APPL????' > "$ISI/PkgInfo"

# Ikon: favicon UI, dilebarkan viewBox-nya supaya kotaknya menyisakan tepi seperti ikon macOS
# lain (64/80.3 ≈ 0.8, ukuran yang dipakai Apple). qlmanage yang merendernya; tidak ada
# rasterizer SVG lain yang pasti ada di tiap Mac.
IKON=$(mktemp -d)
trap 'rm -rf "$IKON"' EXIT
sed 's|viewBox="0 0 64 64"|viewBox="-8.15 -8.15 80.3 80.3"|' ui/static/favicon.svg > "$IKON/ikon.svg"
cmp -s "$IKON/ikon.svg" ui/static/favicon.svg && { echo "viewBox favicon.svg berubah; perbaiki sed di skrip ini" >&2; exit 1; }
qlmanage -t -s 1024 -o "$IKON" "$IKON/ikon.svg" >/dev/null 2>&1
[ -f "$IKON/ikon.svg.png" ] || { echo "qlmanage tidak merender ikon" >&2; exit 1; }
mkdir -p "$IKON/open-file.iconset"
for s in 16 32 64 128 256 512 1024; do
	sips -z $s $s "$IKON/ikon.svg.png" --out "$IKON/open-file.iconset/icon_${s}x${s}.png" >/dev/null
done
# Apple menamai berkas 2x dengan ukuran logisnya, bukan ukuran pikselnya.
for s in 16 32 128 256 512; do
	cp "$IKON/open-file.iconset/icon_$((s * 2))x$((s * 2)).png" "$IKON/open-file.iconset/icon_${s}x${s}@2x.png"
done
rm -f "$IKON/open-file.iconset/icon_64x64.png" "$IKON/open-file.iconset/icon_1024x1024.png"
iconutil -c icns "$IKON/open-file.iconset" -o "$ISI/Resources/open-file.icns"

cat > "$ISI/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>com.merchantid.open-file</string>
  <key>CFBundleName</key><string>Open File</string>
  <key>CFBundleDisplayName</key><string>Open File</string>
  <key>CFBundleExecutable</key><string>open-file</string>
  <key>CFBundleIconFile</key><string>open-file</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSI</string>
  <key>CFBundleVersion</key><string>$VERSI</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>LSMinimumSystemVersion</key><string>$MIN_MACOS</string>
  <key>NSHumanReadableCopyright</key><string>Apache-2.0. Lihat NOTICE.</string>
</dict></plist>
PLIST

# Tanpa tanda tangan, macOS menolak bundel yang diunduh. Developer ID dulu (MAC_IDENTITY, atau
# yang ada di keychain); kalau tidak ada, ad-hoc — tetap jalan dari Finder setelah
# "Buka Saja" di Pengaturan, tapi peringatannya lebih galak.
ID=${MAC_IDENTITY:-$(security find-identity -v -p codesigning 2>/dev/null |
	sed -n 's/.*"\(Developer ID Application: .*\)"/\1/p' | head -1)}
if [ -n "$ID" ]; then
	# Mach-O di dalam bundel ditandatangani lebih dulu; `--deep` sudah tidak dianjurkan Apple.
	codesign --force --options runtime --timestamp --sign "$ID" "$ISI/MacOS/open-file-server"
	codesign --force --options runtime --timestamp --sign "$ID" "$APP"
	echo "ditandatangani: $ID"
else
	codesign --force --sign - "$ISI/MacOS/open-file-server"
	codesign --force --sign - "$APP"
	echo "catatan: ad-hoc, tanpa Developer ID" >&2
fi
codesign --verify --strict "$APP"

# Notarisasi kalau kredensialnya ada (xcrun notarytool store-credentials <nama>). Tanpa ini
# bundelnya tetap sah, cuma Gatekeeper masih meminta "Buka Saja" sekali.
if [ -n "${NOTARY_PROFILE:-}" ]; then
	echo "Notarisasi..."
	ditto -c -k --keepParent "$APP" "$IKON/notarize.zip"
	xcrun notarytool submit "$IKON/notarize.zip" --keychain-profile "$NOTARY_PROFILE" --wait
	xcrun stapler staple "$APP"
fi

mkdir -p out
rm -f "$ZIP"
# ditto, bukan zip: hanya ini yang membawa tanda tangan dan atribut bundel utuh.
ditto -c -k --keepParent "$APP" "$ZIP"

echo
echo "$APP"
echo "$ZIP  ($(du -h "$ZIP" | cut -f1))"
