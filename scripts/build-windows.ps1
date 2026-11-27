$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
cargo build --release -p game
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo build --release --manifest-path installer/Cargo.toml
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$installer = Join-Path (Get-Location) 'installer/target/release/TheHollowBelowSetup.exe'
$dist = Join-Path (Get-Location) 'dist'
New-Item -ItemType Directory -Force $dist | Out-Null
Copy-Item -LiteralPath $installer -Destination (Join-Path $dist 'TheHollowBelowSetup.exe') -Force
Write-Host "Setup created: $dist\TheHollowBelowSetup.exe"
