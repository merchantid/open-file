# Kemas hasil build jadi satu zip yang siap dibagikan.
#
#   .\scripts\build.ps1
#   .\scripts\package.ps1
#
# Hasilnya out\open-file-<versi>-windows-x64.zip, berisi satu folder:
#   open-file\open-file.exe
#   open-file\open-file.cmd      klik dua kali: jalankan dan buka browser
#   open-file\ui\build\          UI-nya; exe mencarinya di sebelahnya sendiri (cli.rs)
#   open-file\LICENSE, NOTICE, README.md
#
# Workflow Release (.github/workflows/release.yml) memanggil skrip yang sama, jadi zip yang
# dicoba di sini sama bentuknya dengan zip di halaman rilis.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $repo 'server-rs\target\release\open-file.exe'
$ui = Join-Path $repo 'ui\build'

if (-not (Test-Path $exe)) { throw "Belum ada $exe - jalankan .\scripts\build.ps1 dulu" }
if (-not (Test-Path (Join-Path $ui 'index.html'))) { throw "Belum ada $ui\index.html - jalankan .\scripts\build.ps1 dulu" }

# Versinya satu sumber: server-rs/Cargo.toml. Tag rilis harus sama dengannya.
$cocok = Select-String -Path (Join-Path $repo 'server-rs\Cargo.toml') -Pattern '^version = "(.*)"' | Select-Object -First 1
if (-not $cocok) { throw 'Tidak ada version di server-rs/Cargo.toml' }
$versi = $cocok.Matches[0].Groups[1].Value

$out = Join-Path $repo 'out'
$isi = Join-Path $out 'open-file'
$zip = Join-Path $out "open-file-$versi-windows-x64.zip"

if (Test-Path $isi) { Remove-Item -Recurse -Force $isi }
if (Test-Path $zip) { Remove-Item -Force $zip }
New-Item -ItemType Directory -Force (Join-Path $isi 'ui') | Out-Null

Copy-Item $exe $isi
Copy-Item -Recurse $ui (Join-Path $isi 'ui\build')
foreach ($f in 'LICENSE', 'NOTICE', 'README.md') { Copy-Item (Join-Path $repo $f) $isi }
# Tanpa --open, klik dua kali pada exe hanya menampilkan jendela hitam berisi alamatnya.
Set-Content -Path (Join-Path $isi 'open-file.cmd') -Encoding ascii -Value "@echo off`r`n`"%~dp0open-file.exe`" --open %*"

Compress-Archive -Path $isi -DestinationPath $zip
Remove-Item -Recurse -Force $isi

$mb = [math]::Round((Get-Item $zip).Length / 1MB, 1)
Write-Host "$zip  ($mb MB)"
