$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/desktop"
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Rust/Cargo belum terpasang.' }
if (-not (Get-Command npm -ErrorAction SilentlyContinue)) { throw 'Node.js/npm belum terpasang.' }
npm install
npm run tauri -- build
Write-Host 'Build selesai. Periksa desktop/src-tauri/target/release/bundle/'
