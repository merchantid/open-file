# Jalankan open-file yang sudah dibangun.
#
#   .\scripts\start.ps1                              buka folder yang terakhir dipakai
#   .\scripts\start.ps1 C:\proyek\situs C:\catatan   sekalian buka folder ini
#   .\scripts\start.ps1 -Port 6000 -Open             port lain, dan langsung buka browser
[CmdletBinding()]
param(
	[Parameter(ValueFromRemainingArguments = $true)]
	[string[]]$Projects = @(),
	[int]$Port = 5378,
	[switch]$Open
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $repo 'server-rs\target\release\open-file.exe'

if (-not (Test-Path $exe)) {
	Write-Host 'Belum dibangun. Jalankan dulu:' -ForegroundColor Yellow
	Write-Host '  .\scripts\build.ps1'
	exit 1
}

$argumen = @('--port', "$Port", '--ui-dir', (Join-Path $repo 'ui\build'))
if ($Open) { $argumen += '--open' }
$argumen += $Projects

& $exe @argumen
