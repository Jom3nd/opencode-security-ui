param(
    [int]$Port = 8080
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Para teste, expõe o instalador atual com o nome esperado pelo manifest (0.2.0).
$src = "target\release\bundle\nsis\OpenCode Security UI_0.1.0_x64-setup.exe"
$dst = "OpenCode Security UI_0.2.0_x64-setup.exe"
if (-not (Test-Path $dst)) {
    Copy-Item $src $dst
    Write-Host "Instalador exposto como: $dst"
}

$manifest = "update-manifest.json"
if (-not (Test-Path $manifest)) {
    throw "Manifesto não encontrado: $manifest"
}

Write-Host "Servindo update-manifest.json e instalador em http://localhost:$Port/"
Write-Host "Defina: $env:UPDATE_MANIFEST_URL=http://localhost:$Port/$manifest"
Write-Host "Pressione Ctrl+C para parar."

python -m http.server $Port
