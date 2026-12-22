# Load build tools into the current process only. Dot-source this file before Cargo.
# A normal Developer PowerShell with the Windows SDK needs no changes.
if ((Get-Command link.exe -ErrorAction SilentlyContinue) -and $env:LIB) { return }

$vswherePath = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path -LiteralPath $vswherePath)) {
    throw 'Visual Studio C++ build tools were not found. Run from a Developer PowerShell with a Windows SDK.'
}
$vsInstallation = & $vswherePath -latest -products '*' -property installationPath
if (-not $vsInstallation) { throw 'No Visual Studio installation was found.' }
$toolsets = Get-ChildItem -LiteralPath (Join-Path $vsInstallation 'VC\Tools\MSVC') -Directory |
    Sort-Object Name -Descending
$toolset = $toolsets | Where-Object {
    Test-Path -LiteralPath (Join-Path $_.FullName 'bin\Hostx64\x64\link.exe')
} | Select-Object -First 1
if (-not $toolset) { throw 'The x64 MSVC linker is missing.' }
$env:PATH = (Join-Path $toolset.FullName 'bin\Hostx64\x64') + ';' + $env:PATH

# Some VS installations include the complete SDK under ScopeCppSDK but omit the
# standalone Windows Kits installation. These are local Microsoft import libraries.
$scopeSdk = Join-Path $vsInstallation 'SDK\ScopeCppSDK\vc15'
$sdkCandidates = @(
    (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Lib'),
    (Join-Path $env:ProgramFiles 'Windows Kits\10\Lib')
)
$kitVersion = $sdkCandidates | Where-Object { Test-Path -LiteralPath $_ } |
    ForEach-Object { Get-ChildItem -LiteralPath $_ -Directory } |
    Sort-Object Name -Descending | Select-Object -First 1
if ($kitVersion -and (Test-Path -LiteralPath (Join-Path $toolset.FullName 'lib\x64\msvcrt.lib'))) {
    $env:LIB = @(
        (Join-Path $toolset.FullName 'lib\x64'),
        (Join-Path $kitVersion.FullName 'ucrt\x64'),
        (Join-Path $kitVersion.FullName 'um\x64')
    ) -join ';'
}
elseif (Test-Path -LiteralPath (Join-Path $scopeSdk 'SDK\lib\ucrt.lib')) {
    $env:LIB = (Join-Path $scopeSdk 'VC\lib') + ';' + (Join-Path $scopeSdk 'SDK\lib')
}
else {
    throw 'MSVC was found, but its CRT/Windows SDK libraries are missing.'
}
