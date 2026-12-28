# open-file — Plan

Editor file lokal yang ringan: buka banyak folder sekaligus, cari lintas folder, baca dan tulis
markdown. **Bukan IDE.** Tidak ada terminal, debugger, agent, atau language server.

Tiga rujukan, masing-masing dipakai untuk satu hal:

| Rujukan | Dipakai untuk |
|---|---|
| `project/orbit-svelte` (Orbit Lite) | **produknya** — ide, alur kerja, bentuk kontrak RPC |
| `project/team-agent` | **pemisahan** — server Rust + UI sebagai paket sendiri |
| `project/openidea` | **tampilan** — token desain, kerangka layout, komponen dasar |

---

## 1. Keputusan yang sudah diambil

| Pertanyaan | Jawaban |
|---|---|
| Lokasi | `C:\Users\saifu.LENOVO\project\open-file`, project baru dari nol |
| Bentuk | Server Rust satu exe + UI dibuka di tab browser |
| Lingkup v1 | Inti dulu: banyak folder, pohon file, baca/tulis markdown, cari lintas folder |
| Gaya UI | Tiru OpenIDEA semirip mungkin |

---

## 2. Susunan folder

```
open-file/
  server-rs/                 # Rust — jarang berubah
    Cargo.toml
    src/
      main.rs                # entry, satu binary: open-file
      cli.rs                 # --port --ui-dir --token --open
      app.rs                 # router axum
      ui.rs                  # sajikan UI dari folder (pola team-agent/src/ui.rs)
      auth.rs                # token sekali lewat query, lalu cookie
      rpc.rs                 # POST /api/rpc -> dispatch ke services
      events.rs              # GET /api/events (SSE) untuk perubahan file
      paths.rs               # lokasi folder data
      store.rs               # JSON store: baca/tulis utuh, tulis-atomik
      sandbox.rs             # setiap path wajib di dalam root yang sudah ditambahkan
      services/
        roots.rs             # daftar folder yang dibuka
        files.rs             # list, baca, tulis, buat, rename, pindah, buang
        search.rs            # quick open (fuzzy) + cari isi + saring pohon
        settings.rs
        watcher.rs           # notify -> events.rs

  ui/                        # SvelteKit — sering berubah
    package.json             # paket sendiri, bukan workspace
    svelte.config.js         # adapter-static, fallback index.html
    vite.config.ts           # proxy /api ke server Rust saat dev
    src/
      app.css                # token OpenIDEA
      routes/+layout.svelte
      routes/+page.svelte
      lib/
        rpc.ts               # klien POST /api/rpc + langganan SSE
        store.svelte.ts      # state aplikasi (Svelte 5 runes)
        shell/               # TitleBar, MainToolbar, StatusBar, ToolWindow
        tree/                # pohon project
        editor/              # CodeMirror 6
        quickopen/           # Ctrl+P

  scripts/
    dev.ps1                  # jalankan server Rust + vite sekaligus
    build.ps1                # build ui lalu build server
  README.md
  NOTICE                     # atribusi Apache-2.0 untuk token OpenIDEA
```

Dua paket, dua perintah build, tidak saling mengunci. Server membaca `ui/build` dari disk lewat
`--ui-dir`, **tidak ditanam di binary** — alasannya sama dengan komentar di
`team-agent/server-rs/src/ui.rs`: "UI sering berubah, server jarang". Ubah tampilan → build `ui/`
saja (detik), server tidak disentuh. Ubah Rust → build server saja.

---

## 3. Kontrak antara keduanya

Bentuknya mengikuti `orbit-svelte/src/bun/apiServer.ts`, supaya kode UI Orbit Lite bisa dipinjam
tanpa diterjemahkan:

- `POST /api/rpc` dengan `{ "method": "...", "params": {...} }`
  → `{ "result": ... }` atau `{ "error": "..." }` dengan status 400/404/500.
- `GET /api/events` — SSE, mengirim `fileChanged` saat ada perubahan di folder yang dibuka.

Tipe dibagi lewat satu berkas `ui/src/lib/rpc.ts` yang ditulis tangan dulu. Kalau nanti terasa
mudah geser, pasang `ts-rs` di Rust supaya berkas itu digenerate — seperti `src/bindings.ts` di
OpenIDEA. Belum sekarang; satu berkas kecil lebih mudah dibaca daripada satu generator.

### Daftar method v1 (±22, dari ±90 milik Orbit Lite)

**Folder yang dibuka**
`listRoots` · `addRoot` · `removeRoot` · `setRootCollapsed` · `setRootPinned`

**Berkas**
`listDir` · `readFile` · `writeFile` · `createFile` · `createFolder` · `renameFile` ·
`renameFolder` · `moveEntry` · `deleteFile` · `pathExists` · `fileInfo`

**Cari**
`quickOpen` (fuzzy nama berkas lintas semua root) · `filterTree` · `searchUnder` (cari isi)

**Lain**
`getSettings` · `saveSettings` · `completePath` (untuk dialog tambah folder)

`writeFile` membawa `expectedMtimeMs` dan membalas `conflict: true` kalau berkas berubah di disk
sejak terakhir dibaca — tanpa itu, dua tab menimpa satu sama lain diam-diam.

---

## 4. Janji yang dijaga

Ini yang membuat Orbit Lite ringan, dan yang harus ikut pindah:

1. **Tidak ada vault, tidak ada index.** Folder yang dibuka diingat; isinya dibaca saat diminta.
   Tidak ada proses latar yang memindai seluruh disk. Inilah bedanya dengan OpenIDEA.
2. **Tidak pernah menulis ke folder Anda** selain berkas yang memang Anda edit. Catatan, pin, tag
   nanti hidup di `%APPDATA%\open-file\`. Hapus aplikasinya, markdown Anda byte-per-byte sama.
3. **Setiap path divalidasi.** `sandbox.rs` menolak path di luar root yang sudah ditambahkan —
   server ini mendengarkan di HTTP, jadi ini wajib, bukan pilihan. Pola yang sama ada di
   `isGrantedFolder` milik Orbit.
4. **Token seperti kata sandi.** Pola OpenIDEA mode web: token tetap disimpan di folder data,
   dikirim sekali lewat query, lalu jadi cookie.

---

## 5. Tampilan

### Bahasa di antarmuka
Dua bahasa, dipisah menurut perannya:

| Jenis teks | Bahasa | Contoh |
|---|---|---|
| **Label** — tombol, item menu, judul dialog, judul panel, nama kolom, placeholder, tooltip, `aria-label`, penanda status pendek | English | `Save`, `Open folder…`, `Move to Recycle Bin`, `Word wrap`, `Unsaved` |
| **Keterangan** — kalimat penjelas, teks bantuan, keadaan kosong, isi dialog konfirmasi, pesan di bilah status, pesan galat server | Indonesia yang mudah dipahami | “Pindahkan folder docs ke Recycle Bin? Masih bisa dikembalikan dari sana.” |

Jadi tombolnya `Move`, tapi kalimat yang menjelaskan akibatnya tetap bahasa Indonesia.
Komentar di kode dan dokumen seperti berkas ini juga tetap bahasa Indonesia.

### Token
Salin `openidea/src/styles/tokens.css` (1953 baris) dan `fonts.css` apa adanya. Isinya murni
variabel CSS — token desain PyCharm 2026.1 "Islands" — jadi tidak terikat React sama sekali.
OpenIDEA berlisensi **Apache-2.0**, jadi ini boleh; tambahkan atribusinya di `NOTICE`.
`openidea/src/editor/core/cm/theme.ts` memetakan token itu ke CodeMirror; ikut diambil.

### Kerangka, dari atas ke bawah
Mengikuti `openidea/src/workbench/Workbench.module.css`:

```
TitleBar          nama project, tombol jendela
MainToolbar       aksi utama
NavigationBar     project › folder › berkas
+--------------+------------------------------------+
| ToolWindow   | EditorArea                         |
| (Project)    | tab di atas, CodeMirror di bawah   |
+--------------+------------------------------------+
StatusBar         posisi kursor, encoding, pesan
```

### Komponen dasar
Diport dari `openidea/src/ui/` ke Svelte — CSS-nya diambil langsung dari `*.module.css`, markup
ditulis ulang karena React tidak bisa dipakai: `Button` · `Input` · `List` · `Menu` · `Popup` ·
`Dialog` · `Kbd` · `BarButton` · `HighlightedText`.

### Ikon
Ikonnya **sama persis dengan OpenIDEA**: berkas SVG-nya disalin dari `openidea/src/ui/` ke
`ui/src/lib/ui/icons/` dengan susunan folder yang sama — `expui/` (set "expui" IntelliJ Platform,
Apache-2.0 / MIT) dan `openidea/` (ikon gambaran OpenIDEA sendiri). Hanya berkas yang dipakai
yang disalin, beserta varian `_dark` dan `@20x20`-nya; atribusinya ada di `NOTICE`.

- `ui/src/lib/ui/iconNames.ts` — nama ikon → berkas, mengikuti `ICONS` di `icons.tsx` OpenIDEA.
- `ui/src/lib/ui/icons.ts` — menyiapkan SVG-nya dengan cara OpenIDEA: ikon satu warna ditulis
  ulang ke `currentColor` (jadi ikut `--icon-color`), ikon berwarna menanam varian terang dan
  gelapnya berdua lalu CSS memilih lewat `data-theme`, dan ukuran ≥ 18 memakai `@20x20`.
- `ui/src/lib/ui/Icon.svelte` — menanam hasilnya; `FileIcon.svelte` memilih ikon dari nama berkas.
- `ui/src/lib/ui/fileIcon.ts` — tabel `fileIconName()` OpenIDEA disalin utuh: nama persis, pola
  nama, akhiran dua bagian, baru akhiran biasa; berkas tanpa akhiran dianggap teks.

Tombol stripe dan bilah judul memakai ukuran 20 px seperti di sana. Satu-satunya ikon yang
digambar sendiri adalah ikon simpan, karena OpenIDEA tidak punya. Peran folder (source root,
excluded, dll.) tidak ada di sini karena open-file tidak punya model project, jadi semua folder
memakai satu ikon.

### Menu tab
Klik kanan pada tab, atau tombol ⋮ di ujung bilah tab, membuka menu tab seperti di OpenIDEA:
`Close` · `Close Other Tabs` · `Close All Tabs` · `Close Unmodified Tabs` · `Close Tabs to the
Left` · `Close Tabs to the Right` · `File Color ›` · `Copy Path` · `Select in Project` ·
`Split Right` · `Split and Move Right` · `Split Down` · `Split and Move Down` · `Pin Tab` ·
`Reopen Closed Tab`. Tab yang disematkan pindah ke kiri, tombol silangnya jadi paku, dan
dilewati oleh semua butir "tutup beramai-ramai". Tab yang belum disimpan juga dilewati dan
disebut di bilah status — tidak ada ketikan yang dibuang diam-diam.

Butir lain di menu aslinya (Open in New Window, Bookmark, Send to Agent, Local History, Git,
Compare With) sengaja tidak ada: semuanya butuh hal yang memang di luar lingkup editor ini
(bagian 8).

### Split
`Split Right` (juga tombol di ujung bilah tab) dan `Split Down` membuka panel editor baru di
sebelah panel asal, berisi berkas yang sama; versi "and Move" memindahkan tabnya. Tiap panel
adalah pulau sendiri dengan bilah tabnya sendiri (`EditorArea` menjajarkan `EditorPane`).

- Panel hanya memegang jalur (`app.panes`); isi berkas tetap satu di `app.tabs`. Karena itu
  berkas yang sama di dua panel selalu sama isinya: ketikan di satu panel muncul di panel lain,
  dan CodeMirror di panel lain hanya mengganti bagian yang berbeda supaya kursornya tidak
  melompat.
- Berkas baru dibuka di panel yang terakhir dipakai. Menutup tab terakhir sebuah panel menutup
  panelnya. Menutup tab yang berkasnya masih tampil di panel lain tidak menutup berkasnya.
- Panel berjajar **satu arah**: memilih `Split Down` saat panelnya berdampingan menyusun ulang
  semuanya jadi bertumpuk, dan sebaliknya. Tidak ada split bersarang, dan lebar panel dibagi
  rata (belum bisa digeser).
- Mode builder dipasang di satu panel saja per berkas; panel lain yang membuka berkas yang sama
  menampilkan teks markdown-nya. Jadi dokumen di kiri dan sumbernya di kanan bisa berdampingan.

### File Color
Submenu `File Color` memberi berkas salah satu warna IDEA (Blue, Green, Orange, Rose, Violet,
Yellow, Gray — token `--file-color-*`); tab dan barisnya di pohon Project ikut dirona. `No
Color` mencabutnya. Warnanya disimpan di localStorage browser, seperti lebar panel: ia hiasan,
bukan isi, jadi tidak ada yang ditulis ke folder Anda. `Edit File Colors…` tidak ada karena
tidak ada aturan warna per pola di sini — warnanya dipasang per berkas.

### Editor
**CodeMirror 6** sebagai dasar. Dua alasan: OpenIDEA sendiri memakai CodeMirror, jadi tampilannya
otomatis mirip; dan jauh lebih ringan daripada Tiptap + mermaid + katex yang dipakai Orbit Lite.

Di atasnya — sesuai kalimat terakhir paragraf ini di versi pertama rencana — ada **mode builder**
untuk berkas markdown: satu dropdown ikon di bilah tab, di sebelah tombol Split Right, dengan pilihan `Code` dan `Builder`, per tab. Isinya disalin dari
`project/v-auto-frontend` (Edra + `agent/doc`), bukan ditulis ulang, jadi layout dan fiturnya
memang sama dengan dokumen di sana: kolom serif 672px, kerangka judul di tepi kiri, bilah
gelembung di atas teks yang disorot, bilah sisip melayang, menu `/`, tabel, dan blok kode.

Kedua mode membaca `content` tab yang sama, jadi berpindah mode tidak pernah membuang ketikan,
dan Ctrl+S, titik "belum disimpan", serta deteksi bentrok bekerja sama persis di keduanya.

Tiga hal dipasang khusus supaya mode builder aman dipakai pada **berkas**, bukan dokumen di basis
data (semuanya di `ui/src/lib/editor/doc/berkas.ts` dan `markdown.ts`):

| Bahaya | Yang terjadi tanpa penjagaan | Penjagaannya |
|---|---|---|
| Frontmatter | Blok YAML di antara dua `---` dibaca sebagai garis + teks biasa, lalu hilang saat disimpan | Dipotong sebelum diurai, ditempel lagi saat ditulis |
| `breaks: true` | Tiap baris dalam satu paragraf jadi hard break, ditulis sebagai `\` di ujung baris | `breaks: false` |
| Gambar & daftar tugas | `![a](b)` menempel ke blok berikutnya; `- [ ]` ditulis berjarak baris kosong | Penulis markdown sendiri untuk node gambar, atribut "daftar rapat" untuk `taskList` |

Hasilnya: membuka berkas di builder, mengetik satu huruf, lalu menyimpan hanya mengubah huruf itu
— sudah diuji ujung-ke-ujung terhadap berkas yang memuat frontmatter, tabel, daftar tugas, blok
kode, gambar, dan garis pemisah. Satu hal yang **memang** berubah: paragraf yang dibungkus manual
jadi satu baris panjang. Itu harga dari `breaks: false`, dan dikatakan sekali di bilah status saat
pertama kali masuk mode builder.

Mode builder dimuat terpisah (`import()` dinamis), jadi membuka berkas `.rs` di mode code tidak
ikut menarik Tiptap ke dalam memori.

### Pengaturan
Dialog Settings mengikuti dialog Settings OpenIDEA: pohon halaman di kiri dengan kotak cari di
atasnya, remah-remah dan tautan *Reset* di kepala halaman, lalu `OK` / `Cancel` / `Apply` di kaki.
Halamannya `Appearance & Behavior → Appearance`, `Editor → General` dan `Editor → Markdown`, serta
`Files`. Mencari sesuatu menyaring pohonnya, meredupkan halaman, dan menyisakan baris yang cocok
tetap terang — sama seperti di sana.

Halaman juga punya riwayat: tombol ← → di kanan kepala halaman kembali ke halaman yang tadi
dibuka, dan batas sidebar bisa digeser (16%–40%, lebarnya diingat di localStorage) seperti
splitter di sana.

Kontrolnya (checkbox, select, input, button) dari **shadcn-svelte**, dengan warna shadcn dipetakan
ke token Islands di `ui/src/lib/styles/shadcn.css`, jadi komponennya ikut berganti warna saat tema
diganti. Ukurannya dikembalikan ke ukuran primitif OpenIDEA lewat `ui/src/lib/styles/settings.css`,
dengan angka yang diambil dari berkas aslinya — `Input.module.css` (medan 28px, cincin fokus
ganda), `Select.module.css` (popup padding 6px 0, centang 12px di kiri), `Popup.module.css`
(permukaan `--bg-popup`, radius 10), `List.module.css` (baris 24px, inset 6px), dan
`Button.module.css` (28px, lebar minimum 72px). Berkas itu tidak berlapis, jadi menang atas
utilitas Tailwind di komponennya tanpa `!important`.

Bilah judul dan kaki dialognya sendiri ikut diluruskan ke `Dialog.module.css` di sana: ada tombol
silang kecil di ujung bilah judul (di luar urutan Tab), dan kakinya tidak lagi berwarna sendiri —
satu dialog satu permukaan. Perubahan itu kena ke semua dialog, bukan cuma Settings.

Berbeda dari dialog lain di aplikasi ini, perubahannya **ditahan dulu**: nilainya dipasang ke
`app.settings` supaya tema dan ukuran huruf langsung terlihat, tapi baru ditulis ke disk saat
`OK` atau `Apply`. `Cancel` (dan Esc) mengembalikan nilai saat dialog dibuka — dan karena belum
ada yang ditulis, mengembalikannya cukup di memori. Halaman yang isinya belum disimpan ditandai
biru di pohonnya.

---

## 6. Perkakas di mesin ini

Sudah dicek, semua ada: `cargo 1.101.0` · `bun 1.5.0` · `node v26.15.1` · `npm 11.21.3` ·
`git 2.56.1`. `pnpm` tidak ada — pakai **bun** untuk `ui/`, sama seperti orbit-svelte.

**Port: 5377 (vite dev) dan 5378 (server Rust).** Sengaja beda dari Orbit Lite (5373/5374) dan dari
OpenIDEA (8080), supaya ketiganya bisa jalan berbarengan tanpa bentrok.

Crate yang dipakai: `axum` · `tokio` · `serde` · `serde_json` · `notify` (pantau berkas) ·
`ignore` (jalan di pohon, hormati `.gitignore`) · `nucleo-matcher` (fuzzy) · `mime_guess` ·
`percent-encoding` · `uuid` · `trash` (buang ke Recycle Bin, bukan hapus permanen).

---

## 7. Urutan kerja

Tiap langkah berhenti di titik yang bisa Anda lihat sendiri.

| # | Langkah | Selesai kalau |
|---|---|---|
| 1 | Kerangka repo, `git init`, dua paket kosong, `dev.ps1` | `cargo run` menyajikan halaman kosong di `:5378`, `vite dev` jalan di `:5377` |
| 2 | `store.rs`, `paths.rs`, `sandbox.rs`, `auth.rs` + uji unit | `cargo test` hijau; path di luar root ditolak |
| 3 | `roots.rs` + `files.rs` + `rpc.rs` — 16 method berkas & root | `curl` ke `/api/rpc` bisa tambah folder dan baca berkas |
| 4 | Token + kerangka UI OpenIDEA (TitleBar…StatusBar), masih kosong | Terbuka di browser, sudah terasa seperti OpenIDEA |
| 5 | Pohon project: `listDir`, buka/tutup, banyak root | Bisa jelajah tiga folder sekaligus |
| 6 | Editor CodeMirror + tab + simpan + deteksi bentrok | Bisa edit dan simpan markdown; bentrok muncul sebagai peringatan |
| 7 | `watcher.rs` + SSE | Ubah berkas dari Notepad, UI ikut berubah |
| 8 | `search.rs` + Ctrl+P + saring pohon + cari isi | Ctrl+P menemukan berkas dari semua folder sekaligus |
| 9 | Komponen dasar dirapikan, pengaturan, tema terang/gelap | Tema bisa diganti, pengaturan tersimpan |
| 10 | `build.ps1`, README, NOTICE, uji ujung-ke-ujung | Satu exe + satu folder `ui/build`, jalan dari bookmark |

---

## 8. Yang TIDAK dikerjakan di v1

Supaya jelas, dan supaya tidak melebar jadi IDE lagi:

Mermaid · tag, pin, label · inspector frontmatter · mode read-only `⇧⌘L` · bookmark · todo ·
riwayat dan dashboard · incoming links · commander dua panel · pembaruan otomatis · shell desktop
(Tauri/Electrobun) · multi-pengguna.

~~Editor kaya (Tiptap/Edra)~~ — **sudah masuk** sesudah v1, sebagai lapisan di atas kontrak RPC
yang memang sudah berdiri; lihat bagian 5. Satu rute baru ikut ditambahkan untuknya:
`GET /api/raw?path=` menyajikan satu berkas apa adanya, lewat `Sandbox` yang sama dengan RPC,
supaya gambar yang ditulis sebagai path relatif di markdown bisa tampil.

Semuanya bisa ditambahkan di atas v1 tanpa menulis ulang, karena kontrak RPC dan sandbox-nya sudah
berdiri duluan.

---

## 9. Catatan lisensi

- OpenIDEA: **Apache-2.0** — token CSS dan tema CodeMirror boleh disalin, cukup atribusi di `NOTICE`.
- Orbit Lite: **AGPL-3.0-or-later**. Yang dipinjam darinya adalah *bentuk kontrak* dan ide produk,
  bukan kodenya — Rust-nya ditulis baru, tidak diterjemahkan baris per baris. Untuk pemakaian
  pribadi tanpa distribusi, AGPL tidak menuntut apa pun; kalau suatu saat dibagikan, bagian yang
  benar-benar berasal dari Orbit perlu dicatat.
