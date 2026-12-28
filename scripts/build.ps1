# Build untuk dipakai: UI jadi berkas statis, server jadi satu exe.
#
#   .\scripts\build.ps1
#
# Hasilnya dua hal yang bisa dipindah bersama ke mana saja:
#   server-rs\target\release\open-file.exe
#   ui\build\
[CmdletBinding()]
param([switch]$SkipUi, [switch]$SkipServer)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot

if (-not $SkipUi) {
	Write-Host 'Membangun UI...' -ForegroundColor Cyan
	Push-Location (Join-Path $repo 'ui')
	if (-not (Test-Path 'node_modules')) { bun install }
	bun run build
	if ($LASTEXITCODE -ne 0) { Pop-Location; throw 'build UI gagal' }
	Pop-Location
}

if (-not $SkipServer) {
	Write-Host 'Membangun server...' -ForegroundColor Cyan
	Push-Location (Join-Path $repo 'server-rs')
	# Exe yang sedang berjalan terkunci di Windows; hentikan dulu kalau ada.
	Get-Process -Name 'open-file' -ErrorAction SilentlyContinue | ForEach-Object {
		Write-Host "  menghentikan open-file yang sedang berjalan (PID $($_.Id))" -ForegroundColor DarkGray
		Stop-Process -Id $_.Id -Force
		Start-Sleep -Milliseconds 400
	}
	cargo build --release
	if ($LASTEXITCODE -ne 0) { Pop-Location; throw 'cargo build --release gagal' }
	Pop-Location
}

$exe = Join-Path $repo 'server-rs\target\release\open-file.exe'
Write-Host ''
Write-Host 'Selesai.' -ForegroundColor Green
if (Test-Path $exe) {
	$mb = [math]::Round((Get-Item $exe).Length / 1MB, 1)
	Write-Host "  $exe  ($mb MB)"
}
Write-Host "  $(Join-Path $repo 'ui\build')"
Write-Host ''
Write-Host 'Jalankan dengan:' -ForegroundColor Green
Write-Host '  .\scripts\start.ps1'
