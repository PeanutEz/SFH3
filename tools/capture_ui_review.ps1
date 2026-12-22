param(
    [string]$Binary = 'target/debug/sfh_app.exe',
    [string]$Output = 'artifacts/ui-followup',
    [string[]]$Pages = @('title','missions','custom','heroes','deploy','inventory','store','workshop','workshopInv','heroesInv','medals','options','recruit','dismiss','unlock','victory','postgame','pause','scoreboard','hud')
)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $projectRoot
try {
    $binaryPath = (Resolve-Path -LiteralPath $Binary).Path
    $outputPath = [IO.Path]::GetFullPath((Join-Path $projectRoot $Output))
    New-Item -ItemType Directory -Path $outputPath -Force | Out-Null
    $results = @()
    foreach ($page in $Pages) {
        if ($page -notmatch '^[a-zA-Z]+$') { throw "Invalid preview page: $page" }
        $profilePath = Join-Path $outputPath "$page-profile.json"
        # Never open the player's default profile or modify the reference fixture.
        Copy-Item -LiteralPath 'artifacts/reference-fixtures/healthy.json' -Destination $profilePath -Force
        $capturePath = Join-Path $outputPath "$page.png"
        if (Test-Path -LiteralPath $capturePath) { Remove-Item -LiteralPath $capturePath }
        $logPath = Join-Path $outputPath "$page.log"
        $errorPath = Join-Path $outputPath "$page-errors.log"
        $arguments = @('--asset-root', ('"' + (Join-Path $projectRoot 'assets') + '"'), '--profile', ('"' + $profilePath + '"'), '--frames', '120', '--capture', ('"' + $capturePath + '"'))
        if ($page -eq 'hud') { $arguments += '--smoke-test' }
        else { $arguments += @('--menu-page', $page) }
        if ($page -eq 'scoreboard') { $arguments += '--demo' }
        $process = Start-Process -FilePath $binaryPath -ArgumentList $arguments -WindowStyle Hidden -PassThru -RedirectStandardOutput $logPath -RedirectStandardError $errorPath
        if (-not $process.WaitForExit(60000)) {
            Stop-Process -Id $process.Id
            throw "Preview timed out: $page"
        }
        $process.Refresh()
        if ($process.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $capturePath)) { throw "Preview failed: $page; inspect $errorPath" }
        $results += [ordered]@{ page = $page; capture = $capturePath; exit_code = $process.ExitCode; sha256 = (Get-FileHash -LiteralPath $capturePath -Algorithm SHA256).Hash }
        Write-Output "Captured $page"
    }
    [ordered]@{ generated_utc = [DateTime]::UtcNow.ToString('o'); binary_sha256 = (Get-FileHash -LiteralPath $binaryPath -Algorithm SHA256).Hash; captures = $results } |
        ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $outputPath 'manifest.json') -Encoding utf8
}
finally { Pop-Location }
