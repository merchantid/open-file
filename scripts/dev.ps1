# Jalankan server Rust dan vite berbarengan untuk mengembangkan UI.
#
# Dua proses, dua port: server Rust di 5378, vite di 5377. Vite meneruskan `/api` ke server,
# jadi mengubah berkas Svelte langsung terlihat tanpa build dan tanpa menyalakan ulang server.
#
#   .\scripts\dev.ps1                 jalankan keduanya
#   .\scripts\dev.ps1 -Port 6000      port server lain (vite ikut menyesuaikan)
#
# Hentikan dengan Ctrl+C di jendela ini; keduanya ikut berhenti.
[CmdletBinding()]
param(
	[int]$Port = 5378,
	[int]$UiPort = 5377,
	# Folder yang langsung dibuka saat start.
	[string[]]$Projects = @()
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot

if (-not (Test-Path (Join-Path $repo 'ui\node_modules'))) {
	Write-Host 'Memasang dependensi UI...' -ForegroundColor Cyan
	Push-Location (Join-Path $repo 'ui')
	bun install
	Pop-Location
}

# Vite perlu tahu ke port mana `/api` diteruskan.
$env:OPEN_FILE_API_PORT = "$Port"

$jobs = @()
try {
	Write-Host "Membangun server (debug)..." -ForegroundColor Cyan
	Push-Location (Join-Path $repo 'server-rs')
	cargo build
	if ($LASTEXITCODE -ne 0) { throw 'cargo build gagal' }
	Pop-Location

	$exe = Join-Path $repo 'server-rs\target\debug\open-file.exe'
	$argumen = @('--port', "$Port", '--ui-dir', (Join-Path $repo 'ui\build')) + $Projects

	$server = Start-Process -FilePath $exe -ArgumentList $argumen -PassThru -NoNewWindow
	$jobs += $server

	# Tunggu server siap sebelum vite memulai proxy-nya.
	$siap = $false
	foreach ($i in 1..40) {
		Start-Sleep -Milliseconds 250
		try {
			$r = Invoke-WebRequest -Uri "http://127.0.0.1:$Port/api/health" -UseBasicParsing -TimeoutSec 2
			if ($r.StatusCode -eq 200) { $siap = $true; break }
		} catch {}
	}
	if (-not $siap) { throw "Server tidak merespons di port $Port" }

	Write-Host ''
	Write-Host 'Ngoding di sini (UI dimuat ulang otomatis, masuk tanpa token):' -ForegroundColor Green
	Write-Host "   http://localhost:$UiPort/"
	Write-Host ''

	Push-Location (Join-Path $repo 'ui')
	$env:OPEN_FILE_UI_PORT = "$UiPort"
	bun run dev
	Pop-Location
} finally {
	foreach ($j in $jobs) {
		if ($j -and -not $j.HasExited) { Stop-Process -Id $j.Id -Force -ErrorAction SilentlyContinue }
	}
}
