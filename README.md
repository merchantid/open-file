<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="ui/static/logo-dark.svg">
    <img src="ui/static/logo.svg" alt="Open File" height="56">
  </picture>
</p>

# Open File

Editor berkas lokal yang ringan. Buka berapa pun folder sekaligus, cari lintas semua folder itu
dalam sekali ketik, baca dan tulis markdown.

**Bukan IDE.** Tidak ada terminal, debugger, agent, atau language server. Tidak ada vault, dan
tidak ada index yang dibangun di latar — itulah yang membuatnya tetap ringan berapa pun folder
yang dibuka.

Rust untuk servernya, SvelteKit untuk UI-nya, dua paket terpisah. Tampilannya mengikuti
OpenIDEA (PyCharm 2026.1 "Islands").

---

## Pasang

Unduh dari halaman **Releases**, lalu:

- **Windows** — `open-file-<versi>-windows-x64.zip`, buka zip-nya di mana saja, klik dua kali
  `open-file.cmd`.
- **macOS 12+** — `open-file-<versi>-macos-universal.zip` (Apple Silicon dan Intel), pindahkan
  `Open File.app` ke Applications, klik dua kali.

Server jalan dan browser terbuka. Tidak ada yang dipasang ke sistem: hapus berkasnya, selesai.
`SHA256SUMS` di rilis yang sama untuk mencocokkan unduhan.

Bundel macOS ditandatangani dengan Developer ID dan sudah dinotarisasi Apple, jadi tidak ada
peringatan apa pun saat dibuka. Mengkliknya ketika sudah berjalan hanya membuka kembali tabnya,
bukan server kedua.

**Settings → About** menunjukkan versi yang sedang jalan dan punya tombol *Cek pembaruan*: ia
menanyakan rilis terakhir ke GitHub, hanya saat ditekan. Kalau ada yang lebih baru, bundel macOS
menawarkan *Pasang versi …*: zipnya diunduh, tanda tangannya diperiksa (harus Developer ID yang
sama dengan yang sedang jalan), bundelnya ditukar, lalu aplikasinya menyalakan dirinya sendiri
dan tab ini memuat ulang. Pengaturan dan daftar folder tetap di tempatnya. Di luar bundel macOS
— zip Windows, `cargo run` — yang ditawarkan tetap halaman unduhannya, karena di sana tidak ada
bundel yang bisa ditukar dengan aman. Tidak ada yang mengecek atau memasang sendiri di latar
belakang; semuanya hanya terjadi saat Anda menekan tombolnya.

## Jalankan dari sumber

### Windows

```powershell
.\scripts\build.ps1     # sekali, setelah clone atau setelah ubah kode
.\scripts\start.ps1
```

Buka `http://localhost:5378/` di browser mesin ini — langsung masuk, tanpa token.

```powershell
.\scripts\start.ps1 C:\proyek\situs C:\catatan   # sekalian buka folder ini
.\scripts\start.ps1 -Port 6000 -Open             # port lain, langsung buka browser
```

Berhenti dengan `Ctrl+C` di jendela itu.

### macOS dan Linux

```sh
(cd ui && bun install && bun run build)
(cd server-rs && cargo run --release -- --open)
```

Tidak perlu `--ui-dir`: server mencari `ui/build` sendiri dari letak binary-nya. Folder yang
mau sekalian dibuka ditulis di belakang, dan `--port` untuk port lain:

```sh
cd server-rs && cargo run --release -- --open --port 6000 ~/catatan
```

### Dari laptop lain

Server hanya mendengarkan di `127.0.0.1`, jadi ia tidak terbuka ke jaringan. Untuk membukanya
dari laptop lain, buat terowongan SSH:

```powershell
ssh -N -L 5378:127.0.0.1:5378 nama@laptop-ini
```

Lalu buka `http://localhost:5378/` di laptop yang satunya.

---

## Mengembangkan

```powershell
.\scripts\dev.ps1
```

Server Rust di `5378`, vite di `5377`. Vite meneruskan `/api` ke server, jadi mengubah berkas
Svelte langsung terlihat tanpa membangun ulang apa pun di sisi Rust. Buka
`http://localhost:5377/`; UI mengambil cookie-nya sendiri lewat `/api/login`.

Port `5377`/`5378` sengaja dipilih supaya tidak bentrok dengan Orbit Lite (`5373`/`5374`) dan
OpenIDEA (`8080`); ketiganya bisa jalan berbarengan.

```powershell
cd server-rs; cargo test          # 78 uji
cd ui; bun run test; bun run check
```

### Merilis

Naikkan `version` di `server-rs/Cargo.toml`, commit, lalu:

```powershell
git tag v0.1.0; git push origin v0.1.0
```

Workflow **Release** (`.github/workflows/release.yml`) menguji UI dan server, membangun keduanya,
mengemasnya dengan `scripts/package.ps1`, menjalankan zip itu sekali, lalu menerbitkannya bersama
`SHA256SUMS`. Tag harus sama dengan `version`, kalau tidak workflow-nya berhenti. Menjalankannya
dengan tangan (*Run workflow*) hanya menghasilkan artifact untuk dicoba, tidak menerbitkan apa pun.
`.\scripts\package.ps1` membuat zip yang sama di `out\` dari mesin ini.

Bundel macOS tidak lewat workflow: tanda tangannya memakai Developer ID yang ada di keychain
sebuah Mac, dan kunci itu tidak dikirim ke GitHub. Jalankan dari Mac itu, setelah tag-nya
terbit:

```sh
./scripts/release-mac.sh        # uji, bangun, tanda tangan, unggah ke rilis tag yang sama
./scripts/build-mac.sh arm64    # cuma membangun, untuk dicoba sendiri
```

`release-mac.sh` mengambil `SHA256SUMS` yang sudah ada di rilis itu lalu menulisnya ulang dengan
baris mac ikut di dalamnya, jadi baris Windows-nya tidak hilang. Isi `NOTARY_PROFILE` dengan nama
profil `xcrun notarytool store-credentials` supaya bundelnya sekalian dinotarisasi dan di-staple
— tanpa itu macOS menahan unduhan sekali di **Pengaturan Sistem → Privasi & Keamanan**.

---

## Susunannya

```
server-rs/      Rust + axum, satu exe        <- jarang berubah
ui/             SvelteKit, package.json sendiri <- sering berubah
```

Server menyajikan `ui/build` **dari disk** lewat `--ui-dir`, tidak ditanam di dalam binary.
Alasannya sama dengan di team-agent: UI sering berubah, server jarang. Ubah tampilan → build
`ui/` saja, hitungan detik, server tidak disentuh. Ubah Rust → build server saja.

Keduanya bicara lewat satu pintu:

- `POST /api/rpc` — `{ "method": ..., "params": ... }` → `{ "result": ... }` atau `{ "error": ... }`
- `GET /api/events` — SSE, mengabari perubahan berkas di folder yang dibuka

Daftar perintahnya ada di dua tempat yang harus selalu cocok: `dispatch` di
`server-rs/src/rpc.rs`, dan `interface Api` di `ui/src/lib/rpc.ts`. Kalau yang satu berubah,
yang lain harus ikut — tidak ada generator yang mengingatkan.

---

## Yang dijaga

**Tidak ada index.** Folder yang dibuka cuma diingat sebagai path; isinya dibaca saat diminta.
Tidak ada proses yang memindai disk di latar. Satu-satunya yang berjalan terus adalah pemantau
perubahan berkas, dan ia hanya mendengarkan.

**Tidak menulis ke folder Anda.** Selain berkas yang memang Anda edit, tidak ada apa pun yang
ditulis ke folder yang dibuka. Pengaturan dan daftar folder tinggal di `%APPDATA%\open-file\`
(`~/Library/Application Support/open-file/` di macOS). Hapus aplikasinya, markdown Anda
byte-per-byte sama.

**Setiap path diperiksa.** Server ini mendengarkan di HTTP, jadi setiap path yang datang dari UI
harus terbukti berada di dalam folder yang sudah Anda tambahkan sendiri
(`server-rs/src/sandbox.rs`). Symlink dan junction diurai dulu, supaya sebuah tautan di dalam
folder Anda tidak bisa menunjuk keluar. Satu pengecualian ada di
`server-rs/src/services/places.rs`, dan modul itu terpisah justru supaya pengecualiannya
kelihatan: untuk menambah folder, UI harus boleh melihat nama folder yang belum pernah dibuka.

**Menghapus berarti ke Recycle Bin.** Kalau Recycle Bin menolak, operasinya gagal — berkas Anda
tidak pernah dihapus permanen hanya karena jalur amannya tidak tersedia.

**Bentrok tidak ditimpa diam-diam.** Menyimpan membawa `mtime` dari waktu berkas dibaca. Kalau
berkasnya sudah berubah di disk, penyimpanan dibatalkan dan sebuah peringatan muncul dengan dua
pilihan: timpa, atau muat dari disk. Tab yang sedang Anda ketik tidak pernah ditimpa sendiri
oleh perubahan dari luar; tab yang bersih dimuat ulang diam-diam.

**Hanya browser Anda sendiri yang masuk.** Server ini bisa membaca dan menulis berkas di folder
Anda. Tab yang Anda buka sendiri di `localhost` langsung mendapat cookie; `fetch`, gambar,
iframe, dan tautan dari situs lain tidak (`server-rs/src/auth.rs`). Di mesin yang dipakai
bersama, jalankan dengan `--require-token`: masuk hanya lewat tautan bertoken yang dicetak saat
start. Tokennya tetap, tersimpan di folder data yang sama, dengan nama `token`.

---

## Pintasan

| | |
|---|---|
| `Ctrl+P` | Cari berkas di semua folder sekaligus |
| `Ctrl+Shift+F` | Cari isi berkas |
| `Ctrl+O` | Buka folder |
| `Ctrl+S` | Simpan |
| `Ctrl+W` | Tutup tab |
| `Alt+1` | Panel project |
| `F2` | Ganti nama (di pohon) |
| `Delete` | Buang ke Recycle Bin (di pohon) — di macOS `⌫`, ke Trash |

Di pohon, panah atas/bawah berpindah, kanan/kiri membuka dan menutup folder, `Enter` membuka.

Di macOS tombolnya `⌘`, dan UI-nya memang menulis begitu: `⌘P`, `⇧⌘F`, `⌥1`. Satu bentuk saja
yang ditulis di kode (`Ctrl+Shift+F`); `ui/src/lib/platform.ts` yang menerjemahkannya, bersama
semua yang lain yang berbeda per sistem.

---

## Lingkup

Yang ada: banyak folder, pohon project, baca/tulis teks dengan CodeMirror 6, pencarian nama
berkas dan isi berkas, pemantau perubahan, tema terang/gelap/kontras-tinggi.

Khusus berkas markdown ada dua mode, dipilih per tab lewat sakelar di atas editor:

- **Code** — teks markdown apa adanya, CodeMirror 6.
- **Builder** — dokumen: judul serif, kerangka judul di tepi kiri, bilah gelembung saat teks
  disorot, bilah sisip melayang, menu `/`, tabel, daftar tugas, gambar, dan blok kode berwarna.

Keduanya mengedit berkas yang sama, dan `Ctrl+S` tetap yang menyimpannya. Mode Builder mengurai
markdown lalu menulisnya kembali, jadi berkasnya ditulis ulang begitu isinya diubah — frontmatter,
tabel, dan daftar tugas dijaga tetap utuh, tapi paragraf yang dibungkus manual jadi satu baris
panjang. Mode awalnya diatur di Settings → Editor → Markdown → *Markdown opens as*,
bawaannya **Code**.

Yang **belum** ada, dan memang tidak dikerjakan di versi ini: mermaid, tag, pin
berkas, inspector frontmatter, bookmark, todo, riwayat, shell desktop.
Semuanya bisa ditambahkan di atas yang ada sekarang tanpa menulis ulang, karena kontrak RPC
dan sandbox-nya sudah berdiri duluan.

Rencana aslinya ada di [PLAN.md](PLAN.md).

---

## Lisensi

Apache-2.0. Lihat [NOTICE](NOTICE) untuk atribusi token desain OpenIDEA dan huruf yang
dibundel.
