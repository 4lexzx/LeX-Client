# Compila LeX Client y deja el programa en dist\LeX Client.exe.
#   ./compilar.ps1              pasa las pruebas y compila
#   ./compilar.ps1 -SinPruebas  solo compila
param([switch]$SinPruebas)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'No se encontro cargo: instala Rust desde https://rustup.rs' }
# WinLibs trae el enlazador y el programa que pone el icono.
if (-not (Get-Command windres -ErrorAction SilentlyContinue)) {
  $w = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs*\mingw64\bin\windres.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
  if (-not $w) { throw 'No se encontro windres (instala WinLibs).' }
  $env:PATH = "$($w.DirectoryName);$env:PATH"
}
function Invoke-Cargo { cargo @args; if ($LASTEXITCODE) { throw "Fallo: cargo $args" } }
if (-not $SinPruebas) {
  Invoke-Cargo test -p lex-core -p lex-cosmetics -p lex-pack -p lex-ui -p lex-launcher
  Invoke-Cargo test -p lex-client
}
# El cliente primero: el launcher lo lleva dentro.
Invoke-Cargo build --release -p lex-client
Invoke-Cargo build --release -p lex-launcher
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item 'target\release\lex-launcher.exe' 'dist\LeX Client.exe' -Force
Write-Host 'Listo: dist\LeX Client.exe'
