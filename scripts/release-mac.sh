#!/bin/sh
# Taruh bundel macOS di halaman rilis, di tag yang sama dengan zip Windows-nya.
#
#   ./scripts/release-mac.sh
#
# Zip Windows datang dari workflow Release (.github/workflows/release.yml) begitu tag-nya
# didorong. Yang mac dibangun dari Mac ini, bukan dari workflow: penandatanganannya memakai
# Developer ID yang ada di keychain mesin ini, dan itu tidak dikirim ke GitHub.
#
# SHA256SUMS di rilis itu dipakai orang untuk mencocokkan unduhan, jadi berkas lamanya diambil
# dulu lalu ditulis ulang dengan baris mac ikut di dalamnya — bukan ditimpa.
set -eu
cd "$(dirname "$0")/.."

V=$(sed -n 's/^version = "\(.*\)"/\1/p' server-rs/Cargo.toml | head -1)
[ -n "$V" ] || { echo "Tidak ada version di server-rs/Cargo.toml" >&2; exit 1; }
TAG="v$V"

command -v gh >/dev/null || { echo "Perlu gh untuk menerbitkan; lihat cli.github.com" >&2; exit 1; }
gh release view "$TAG" >/dev/null 2>&1 || {
	echo "Belum ada rilis $TAG. Dorong tag-nya dulu: git tag $TAG && git push origin $TAG" >&2
	exit 1
}
if [ -n "$(git status --porcelain)" ] && [ -z "${ALLOW_DIRTY:-}" ]; then
	echo "Ada perubahan yang belum di-commit: rilis yang tidak bisa dibangun ulang siapa pun." >&2
	echo "Commit dulu, atau jalankan lagi dengan ALLOW_DIRTY=1." >&2
	exit 1
fi

( cd ui && bun install --no-save && bun run check && bun run test )
( cd server-rs && cargo test --locked )
./scripts/build-mac.sh "$@"

ZIP=$(ls out/open-file-"$V"-macos-*.zip | head -1)
NAMA=$(basename "$ZIP")

# Tanpa NOTARY_PROFILE, build-mac.sh melewati notarisasi tanpa bersuara — dan zip yang sudah
# terlanjur naik bikin macOS menahan tiap unduhan. Lebih baik berhenti di sini.
if ! xcrun stapler validate "out/Open File.app" >/dev/null 2>&1; then
	echo "Bundelnya belum dinotarisasi: ulangi dengan NOTARY_PROFILE=<nama profil notarytool>." >&2
	echo "Sengaja mengirim yang belum dinotarisasi? ALLOW_UNNOTARIZED=1." >&2
	[ -n "${ALLOW_UNNOTARIZED:-}" ] || exit 1
fi

# SHA256SUMS yang ada diambil, baris mac lama dibuang, lalu yang baru ditambahkan. Formatnya
# sama dengan yang ditulis workflow (`sha256sum`): hash, dua spasi, nama berkas.
SUMS=out/SHA256SUMS
gh release download "$TAG" -p SHA256SUMS -D out --clobber
grep -v -- '-macos-' "$SUMS" > "$SUMS.baru" || true
( cd out && shasum -a 256 "$NAMA" ) >> "$SUMS.baru"
sort -k2 "$SUMS.baru" > "$SUMS"
rm -f "$SUMS.baru"

echo
cat "$SUMS"
echo
printf 'Unggah %s ke rilis %s? [y/N] ' "$NAMA" "$TAG"
read -r ok
case "$ok" in [yY]*) ;; *) echo "berhenti, tidak ada yang diunggah"; exit 0 ;; esac

gh release upload "$TAG" "$ZIP" "$SUMS" --clobber
echo "selesai: $(gh release view "$TAG" --json url --jq .url)"
