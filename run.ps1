param(
    [switch]$Release,
    [switch]$PrepareAssets,
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$GameArguments
)

$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    . (Join-Path $PSScriptRoot 'tools/enter-msvc.ps1')
    $requiredCatalogs = @('maps','map_runtime','map_particles','missions','weapons','guns','pickups','characters','class_weapons','heads','ui','effects','objectives','perks','music','weapon_variants','menu_actors','gameplay_actors','radar','ragdolls','sounds','cinematics','slots','hud_feedback','ui_panels','itembox')
    $missingCatalogs = @($requiredCatalogs | Where-Object { -not (Test-Path -LiteralPath "assets/derived/scripts/$_.json") })
    if ($PrepareAssets -or $missingCatalogs.Count -gt 0) {
        if (-not (Test-Path -LiteralPath 'tools/prepare_assets.py')) {
            throw 'Asset converter tools/prepare_assets.py is missing.'
        }
        & python tools/prepare_assets.py
        if ($LASTEXITCODE -ne 0) { throw 'Asset conversion failed.' }
    }
    $cargoArguments = @('run', '-p', 'sfh_app')
    if ($Release) { $cargoArguments += '--release' }
    if ($GameArguments.Count -gt 0) { $cargoArguments += '--'; $cargoArguments += $GameArguments }
    & cargo @cargoArguments
    if ($LASTEXITCODE -ne 0) { throw "Game exited with code $LASTEXITCODE." }
}
finally {
    Pop-Location
}
