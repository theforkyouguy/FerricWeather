param(
    [string]$MakensisPath,
    [string]$OutputDirectory = (Join-Path (Split-Path -Parent $PSScriptRoot) 'downloads')
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    if (-not $MakensisPath) {
        $found = Get-Command makensis.exe -ErrorAction SilentlyContinue
        if ($found) { $MakensisPath = $found.Source }
        else { $MakensisPath = Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe' }
    }
    if (-not (Test-Path -LiteralPath $MakensisPath)) { throw "Install NSIS 3.11 or pass -MakensisPath." }
    if (-not (Get-Command rc.exe -ErrorAction SilentlyContinue)) { throw 'Run this script in a Visual Studio x64 Native Tools command prompt (rc.exe must be on PATH).' }
    & cargo +1.101.0 test --locked
    if ($LASTEXITCODE -ne 0) { throw 'Regression tests failed.' }
    & cargo +1.101.0 build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed.' }
    $exe = Join-Path $root 'target\release\ferric-weather.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw 'The x64 executable was not produced.' }
    $lines = @('FerricWeather third-party notices')
    Get-ChildItem (Join-Path $root 'third-party') -Recurse -File | Sort-Object FullName | ForEach-Object {
        $lines += ''
        $lines += ('=' * 72)
        $lines += $_.FullName.Substring($root.Length + 1).Replace('\','/')
        $lines += ('=' * 72)
        $lines += [IO.File]::ReadAllText($_.FullName)
    }
    $notices = Join-Path $PSScriptRoot 'ThirdPartyNotices.txt'
    [IO.File]::WriteAllText($notices,($lines -join "`n"),[Text.UTF8Encoding]::new($false))
    $output = [IO.Path]::GetFullPath($OutputDirectory)
    New-Item -ItemType Directory -Force -Path $output | Out-Null
    $setup = Join-Path $output 'FerricWeather_Setup_v1.1.0.exe'
    & $MakensisPath "/V3" "/DAPP_EXE=$exe" "/DNOTICES=$notices" "/DOUTPUT=$setup" (Join-Path $PSScriptRoot 'FerricWeather.nsi')
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $setup)) { throw 'NSIS installer build failed.' }
    Copy-Item -LiteralPath $exe -Destination (Join-Path $output 'FerricWeather.exe') -Force
    # Package only this source build and its notices; never reuse an old binary.
    $staging = Join-Path ([IO.Path]::GetTempPath()) ('FerricWeather-' + [Guid]::NewGuid())
    $portable = Join-Path $staging 'FerricWeather'
    New-Item -ItemType Directory -Path $portable -Force | Out-Null
    try {
        Copy-Item -LiteralPath $exe -Destination (Join-Path $portable 'FerricWeather.exe')
        foreach ($name in @('README.md','LICENSE','NOTICE.md','SIGNING.md','third-party')) {
            Copy-Item -LiteralPath (Join-Path $root $name) -Destination $portable -Recurse
        }
        Set-Content -LiteralPath (Join-Path $portable 'Safe Mode.cmd') -Value '@start "" "%~dp0FerricWeather.exe" --safe' -Encoding ascii
        Set-Content -LiteralPath (Join-Path $portable 'Demo Forecast.cmd') -Value '@start "" "%~dp0FerricWeather.exe" --demo --expanded' -Encoding ascii
        $zip = Join-Path $output 'FerricWeather_v1.1.0_Windows_x64.zip'
        Compress-Archive -LiteralPath $portable -DestinationPath $zip -Force
        $releaseHashes = foreach ($file in @($setup,$zip)) {
            '{0}  {1}' -f (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant(), (Split-Path -Leaf $file)
        }
        [IO.File]::WriteAllText((Join-Path $output 'SHA256_v1.1.0.txt'),($releaseHashes -join "`n")+"`n",[Text.UTF8Encoding]::new($false))
    }
    finally { Remove-Item -LiteralPath $staging -Recurse -Force }
    $hashes = Get-ChildItem $output -Filter '*.exe' | Sort-Object Name | ForEach-Object {
        '{0}  {1}' -f (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant(), $_.Name
    }
    [IO.File]::WriteAllText((Join-Path $output 'SHA256.txt'),($hashes -join "`n")+"`n",[Text.UTF8Encoding]::new($false))
    Write-Host "Built unsigned artifacts in $output"
}
finally { Pop-Location }
