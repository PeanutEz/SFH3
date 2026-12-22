param(
    [switch]$Release,
    [switch]$NoBuild,
    [string]$BinaryPath
)

$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    $profile = if ($Release) { 'release' } else { 'debug' }
    if (-not $NoBuild) {
        . (Join-Path $PSScriptRoot 'tools/enter-msvc.ps1')
        $buildArguments = @('build', '-p', 'sfh_app', '--locked')
        if ($Release) { $buildArguments += '--release' }
        & cargo @buildArguments
        if ($LASTEXITCODE -ne 0) { throw 'Rust build failed.' }
    }
    $binary = if ($BinaryPath) { [IO.Path]::GetFullPath((Join-Path $PSScriptRoot $BinaryPath)) } else { Join-Path $PSScriptRoot "target/$profile/sfh_app.exe" }
    $derived = Join-Path $PSScriptRoot 'assets/derived'
    if (-not (Test-Path -LiteralPath $binary)) { throw "Missing executable: $binary" }
    $requiredCatalogs = @('maps','map_runtime','map_particles','missions','weapons','guns','pickups','characters','class_weapons','heads','ui','effects','objectives','perks','music','weapon_variants','menu_actors','gameplay_actors','radar','ragdolls','sounds','cinematics','slots','hud_feedback','ui_panels','itembox')
    $missingCatalogs = @($requiredCatalogs | Where-Object { -not (Test-Path -LiteralPath (Join-Path $derived "scripts/$_.json")) })
    if ($missingCatalogs.Count -gt 0) {
        throw 'Prepare original game assets before packaging: python tools/prepare_assets.py'
    }
    $stamp = [DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss')
    $destination = Join-Path $PSScriptRoot "artifacts/packages/SFH3-Rust-$stamp"
    if (Test-Path -LiteralPath $destination) { throw "Package already exists: $destination" }
    New-Item -ItemType Directory -Path (Join-Path $destination 'assets') -Force | Out-Null
    Copy-Item -LiteralPath $binary -Destination (Join-Path $destination 'SFH3-Rust.exe')
    $packageAssets = Join-Path $destination 'assets/derived'
    New-Item -ItemType Directory -Path $packageAssets -Force | Out-Null
    $derivedRoot = [IO.Path]::GetFullPath((Resolve-Path -LiteralPath $derived).Path).TrimEnd([IO.Path]::DirectorySeparatorChar)
    $derivedPrefix = $derivedRoot + [IO.Path]::DirectorySeparatorChar
    $packageRoot = [IO.Path]::GetFullPath($packageAssets).TrimEnd([IO.Path]::DirectorySeparatorChar)
    $packagePrefix = $packageRoot + [IO.Path]::DirectorySeparatorChar
    Get-ChildItem -LiteralPath $derivedRoot -Directory | ForEach-Object {
        New-Item -ItemType Directory -Path (Join-Path $packageRoot $_.Name) -Force | Out-Null
    }
    Get-ChildItem -LiteralPath $derivedRoot -File -Recurse |
        Where-Object { $_.Extension -in '.json', '.png', '.mp3', '.ttf', '.svg', '.wav', '.otf', '.csv', '.txt', '.md' } |
        ForEach-Object {
            $sourcePath = [IO.Path]::GetFullPath($_.FullName)
            if (-not $sourcePath.StartsWith($derivedPrefix, [StringComparison]::OrdinalIgnoreCase)) {
                throw "Asset path is outside the derived asset folder: $sourcePath"
            }
            $relativePath = $sourcePath.Substring($derivedPrefix.Length)
            $targetPath = [IO.Path]::GetFullPath((Join-Path $packageRoot $relativePath))
            if (-not $targetPath.StartsWith($packagePrefix, [StringComparison]::OrdinalIgnoreCase)) {
                throw "Asset destination is outside the package asset folder: $targetPath"
            }
            New-Item -ItemType Directory -Path (Split-Path -Parent $targetPath) -Force | Out-Null
            Copy-Item -LiteralPath $sourcePath -Destination $targetPath
        }
    $instructions = @'
SFH3 Rust — Offline Operations

Double-click SFH3-Rust.exe to play. Keep the assets folder next to the executable.
The game runs offline and uses the original local SFH3 visual/audio assets.

Windows defaults to Vulkan. Play-compatible.cmd retries with DX12 or software
rendering when it detects a graphics initialization error. Play-vulkan.cmd,
Play-dx12.cmd and Play-software.cmd select a renderer directly.
Software rendering uses the CPU and may be slow. Launchers log GPU and driver
details to %TEMP%\SFH3-Rust-*.log. A supported 64-bit Windows installation
and a usable graphics backend are required.

Controls:
  A/D or Left/Right: move
  W/Up/Space: jump
  S/Down: crouch
  Mouse: aim; Left mouse: shoot
  R: reload; Q/Shift/mouse wheel: switch weapon; E: killstreak
  1-5 or squad icon: control a squad member
  Escape/P: pause; Enter: select/continue
  Tab: scoreboard; M: mute/unmute
  H while paused or on results: return to operations

Original menus:
  Click Missions, Heroes, Inventory, Store or Workshop tabs.
  Select a mission, then Select Squad and Start Mission.
  Heroes: recruit, select perks, equip mods and choose squad members.
  Inventory/Store/Workshop: select an item to equip, buy, sell or upgrade.
  Custom Game and Daily Mission are on the Missions screen.
  Custom Game selects six difficulty levels, enemies, score limit and modifiers.
  Custom Squad Code: paste an opponent code; copy your code on Select Squad.
  Store Jackpot: pay to spin; pending spins and item prizes survive restart.
  Original intro and ending use source scenes, camera timing and rolling credits.
  H/I/S/W: Heroes/Inventory/Store/Workshop; C: Custom Game.
  Left/Right: map/mission; Up/Down: custom mode; F: difficulty.
  [ and ]: previous/next battle music. M: master mute.

13 original maps, 7 functional modes, 60 source mission presets.
55 original weapons plus two killstreak weapons, eight recruitable classes,
per-hero progression, 32 mods, rarity, upgrades, blueprints and daily rewards.
Campaign scripts and original Box2D numerical/composition fidelity remain incomplete;
see IMPLEMENTATION-STATUS.md for exact implemented coverage and limits.
Heroes, equipment, XP/credits and completed missions persist in:
  %LOCALAPPDATA%/SFH3-Rust/profile.json
Keep the .bak file to recover the previous valid save after a write error.

This is a playable Rust port with documented source-fidelity limits.
See docs/07-implementation-status.md in the source workspace for exact coverage
and remaining fidelity work. It has not been certified as a complete or
pixel-identical recreation of the original Flash game.
'@
    [IO.File]::WriteAllText((Join-Path $destination 'README.txt'), $instructions)
    foreach ($mode in @('dx12', 'vulkan', 'software')) {
        $backend = if ($mode -eq 'software') { 'dx12' } else { $mode }
        $fallback = if ($mode -eq 'software') { '1' } else { '0' }
        $launcher = @"
@echo off
setlocal
cd /d "%~dp0"
set "WGPU_BACKEND=$backend"
set "WGPU_FORCE_FALLBACK_ADAPTER=$fallback"
set "RUST_LOG=warn,bevy_render::renderer=info"
set "SFH3_LOG=%TEMP%\SFH3-Rust-$mode.log"
echo Rendering with $mode. Log: "%SFH3_LOG%"
"%~dp0SFH3-Rust.exe" %* > "%SFH3_LOG%" 2>&1
if errorlevel 1 (
    type "%SFH3_LOG%"
    if "%~1"=="" pause
    exit /b 1
)
"@
        [IO.File]::WriteAllText((Join-Path $destination "Play-$mode.cmd"), $launcher)
    }
    $compatible = @'
@echo off
setlocal
cd /d "%~dp0"
set "RUST_LOG=warn,bevy_render::renderer=info"
set "WGPU_FORCE_FALLBACK_ADAPTER=0"
for %%B in (vulkan dx12 software) do (
    set "WGPU_BACKEND=%%B"
    if "%%B"=="software" (
        set "WGPU_BACKEND=dx12"
        set "WGPU_FORCE_FALLBACK_ADAPTER=1"
    )
    echo Trying %%B. Log: "%TEMP%\SFH3-Rust-%%B.log"
    "%~dp0SFH3-Rust.exe" %* > "%TEMP%\SFH3-Rust-%%B.log" 2>&1
    if not errorlevel 1 exit /b 0
    findstr /i /c:"Unable to find a GPU" /c:"RequestDeviceError" /c:"Failed to create wgpu surface" "%TEMP%\SFH3-Rust-%%B.log" >nul
    if errorlevel 1 (
        type "%TEMP%\SFH3-Rust-%%B.log"
        if "%~1"=="" pause
        exit /b 1
    )
)
echo No renderer could initialize. See the logs listed above.
if "%~1"=="" pause
exit /b 1
'@
    [IO.File]::WriteAllText((Join-Path $destination 'Play-compatible.cmd'), $compatible)
    if (Test-Path -LiteralPath 'docs/07-implementation-status.md') {
        Copy-Item -LiteralPath 'docs/07-implementation-status.md' -Destination (Join-Path $destination 'IMPLEMENTATION-STATUS.md')
    }
    if (Test-Path -LiteralPath 'docs/08-asset-source-mapping.md') {
        Copy-Item -LiteralPath 'docs/08-asset-source-mapping.md' -Destination (Join-Path $destination 'ASSET-SOURCE-MAPPING.md')
    }
    if (Test-Path -LiteralPath 'docs/09-source-parity-audit.md') {
        Copy-Item -LiteralPath 'docs/09-source-parity-audit.md' -Destination (Join-Path $destination 'SOURCE-PARITY-AUDIT.md')
    }
    $validationFolder = Join-Path $destination 'validation'
    New-Item -ItemType Directory -Path $validationFolder -Force | Out-Null
    Copy-Item -LiteralPath 'docs/18-commerce-and-readable-footer.md' -Destination $destination
    Copy-Item -LiteralPath 'docs/19-itembox-and-menu-source-parity.md' -Destination $destination
    Copy-Item -LiteralPath 'docs/20-match-streak-and-end-source-recheck.md' -Destination $destination
    Copy-Item -LiteralPath 'docs/21-recruit-buttons-end-and-offline-ui.md' -Destination $destination
    Copy-Item -LiteralPath 'docs/22-team-buffs-and-elemental-outlines.md' -Destination $destination
    Copy-Item -LiteralPath 'docs/23-hud-squad-source-colors.md' -Destination $destination
    foreach ($document in @('10-followup-feature-audit.md', '11-ui-followup-review.md', '10-source-parity-delivery.md', '11-asset-layout.md', '12-bot-projectile-rappel-parity.md', '13-hover-combat-feedback.md', '14-scoreboard-identity-headshot.md', '15-heroes-hire-fire-source-check.md', '16-source-recheck-and-package.md', '17-tab-portraits-heroes-source.md')) {
        $documentPath = Join-Path $PSScriptRoot "docs/$document"
        if (Test-Path -LiteralPath $documentPath) {
            Copy-Item -LiteralPath $documentPath -Destination $destination
        }
    }
    Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'artifacts') -File -Filter 'bot-projectile-rope-*' |
        Where-Object { $_.Extension -in '.json', '.txt', '.log', '.md', '.png' -and $_.Name -notlike '*profile*' -and $_.Name -ne 'bot-projectile-rope-package.txt' } |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $validationFolder }
    Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'artifacts') -File -Filter 'hover-combat-*' |
        Where-Object { $_.Extension -in '.json', '.txt', '.log', '.md', '.png' -and $_.Name -notlike '*profile*' -and $_.Name -ne 'hover-combat-package.txt' } |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $validationFolder }
    Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'artifacts') -File -Filter 'hud-feedback-*' |
        Where-Object { $_.Extension -in '.json', '.txt', '.log', '.md', '.png' -and $_.Name -notlike '*profile*' -and $_.Name -ne 'hud-feedback-package.txt' } |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $validationFolder }
    foreach ($report in @('asset-layout-delivery.json', 'asset-validation-layout.json', 'asset-source-links-layout.json', 'asset-layout-verification.json')) {
        $reportPath = Join-Path $PSScriptRoot "artifacts/$report"
        if (Test-Path -LiteralPath $reportPath) {
            Copy-Item -LiteralPath $reportPath -Destination $validationFolder
        }
    }
    foreach ($report in @('combat-followup-audit.md', 'ui-followup-audit.md', 'source-shapes-followup-audit.md', 'followup-rust-tests.txt', 'shapes-followup-python-tests.txt', 'shapes-followup-asset-validation.json', 'slot-machine-parity-audit.md', 'cinematics-parity-audit.md', 'asset-rendering-parity-audit.md', 'source-coverage-current.json', 'source-parity-rust-tests.txt', 'source-parity-python-tests.txt', 'source-parity-asset-validation.json', 'source-parity-source-integrity.txt', 'source-parity-delivery.json')) {
        $reportPath = Join-Path $PSScriptRoot "artifacts/$report"
        if (Test-Path -LiteralPath $reportPath) {
            Copy-Item -LiteralPath $reportPath -Destination $validationFolder
        }
    }
    foreach ($report in @('asset-validation.json', 'asset-source-links.json', 'subagent-final-rust-tests.txt', 'subagent-final-python-tests.txt', 'map-mode-audit.json','map-mode-audit-summary.json','source-roster-audit.json','source-roster-audit-summary.json','current-rust-tests.txt','current-python-tests.txt','menu-assets-final.json','mission-ui-source-map.json','source-coverage.json','source-scan-rust-tests.txt','source-scan-python-tests.txt','source-scan-asset-validation.json','source-scan-source-integrity.txt','source-scan-delivery.json','combat-parity-audit.md','ui-parity-audit.md','heroes-fire-asset-validation.json','heroes-hover.png','heroes-recruit-insufficient.png','heroes-fire-game.png')) {
        $reportPath = Join-Path $PSScriptRoot "artifacts/$report"
        if (Test-Path -LiteralPath $reportPath) {
            Copy-Item -LiteralPath $reportPath -Destination $validationFolder
        }
    }
    Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'artifacts') -File -Filter 'recheck-*' |
        Where-Object { $_.Extension -in '.json', '.txt', '.log', '.md', '.png' -and $_.Name -notlike '*profile*' -and $_.Name -ne 'recheck-package.txt' } |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $validationFolder }
    Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'artifacts') -File -Filter 'portraits-*' |
        Where-Object { $_.Extension -in '.json', '.txt', '.log', '.md', '.png' -and $_.Name -notlike '*profile*' -and $_.Name -notlike '*package.txt' } |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $validationFolder }
    Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'artifacts') -File -Filter 'commerce-*' |
        Where-Object { $_.Extension -in '.json', '.txt', '.log', '.md', '.png' -and $_.Name -notlike '*profile*' -and $_.Name -notlike '*package.txt' } |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $validationFolder }
    Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'artifacts') -File -Filter 'itembox-*' |
        Where-Object { $_.Extension -in '.json', '.txt', '.log', '.md', '.png' -and $_.Name -notlike '*profile*' -and $_.Name -notlike '*package.txt' } |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $validationFolder }
    Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'artifacts') -File -Filter 'match-*' |
        Where-Object { $_.Extension -in '.json', '.txt', '.log', '.md', '.png' -and $_.Name -notlike '*profile*' -and $_.Name -notlike '*package.txt' -and $_.Name -notlike '*finalize.txt' } |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $validationFolder }
    Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'artifacts') -File -Filter 'recruit-end-*' |
        Where-Object { $_.Extension -in '.json', '.txt', '.log', '.md', '.png' -and $_.Name -notlike '*profile*' -and $_.Name -notlike '*package.txt' } |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $validationFolder }
    $files = Get-ChildItem -LiteralPath $destination -File -Recurse
    $hashes = $files | ForEach-Object {
        [PSCustomObject]@{ path = $_.FullName.Substring($destination.Length + 1); sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash; bytes = $_.Length }
    }
    $hashes | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $destination 'manifest-sha256.json') -Encoding utf8
    Write-Output $destination
}
finally {
    Pop-Location
}
