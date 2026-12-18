# Instala Rust 1.88 e Trunk no Windows (PowerShell).
# Execute este script antes de compilar o projeto.

$ErrorActionPreference = "Stop"

if (-not (Get-Command rustc -ErrorAction SilentlyContinue)) {
    Write-Host "Instalando rustup..."
    Invoke-WebRequest -Uri "https://win.rustup.rs/" -OutFile "$env:TEMP\rustup-init.exe"
    Start-Process "$env:TEMP\rustup-init.exe" -ArgumentList "-y", "--default-toolchain", "1.88.0", "--profile", "minimal" -Wait
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
}

Write-Host "Adicionando alvo WASM..."
rustup target add wasm32-unknown-unknown

if (-not (Get-Command trunk -ErrorAction SilentlyContinue)) {
    Write-Host "Instalando Trunk..."
    cargo install trunk --locked
}

Write-Host "Pronto. Rode: cargo test --workspace e (em web/) trunk build --release"
