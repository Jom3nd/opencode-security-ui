param(
    [switch]$SkipChecks
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$env:PATH += ";$env:USERPROFILE\.cargo\bin"

if (-not $SkipChecks) {
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw "cargo fmt falhou" }

    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "cargo clippy falhou" }

    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo test falhou" }
}

# gera o instalador NSIS em target/release/bundle/nsis/
tauri build --bundles nsis
if ($LASTEXITCODE -ne 0) { throw "tauri build falhou" }

$installer = Get-ChildItem "target\release\bundle\nsis\*-setup.exe" |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1

if (-not $installer) {
    throw "Instalador não encontrado em target\release\bundle\nsis"
}

Write-Host "Instalador gerado: $($installer.FullName)"
