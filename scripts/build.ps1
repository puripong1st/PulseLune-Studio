[CmdletBinding()]
param(
    [string]$Iscc = ''
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    function Invoke-CheckedCommand([string]$Command, [string[]]$Arguments) {
        & $Command @Arguments
        if ($LASTEXITCODE -ne 0) { throw "$Command failed with exit code $LASTEXITCODE" }
    }
    if (-not $Iscc) {
        $cand = @(
            'ISCC.exe',
            (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
            'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
        )
        foreach ($c in $cand) {
            if ($c -eq 'ISCC.exe' -and (Get-Command ISCC.exe -ErrorAction SilentlyContinue)) { $Iscc = $c; break }
            if (Test-Path -LiteralPath $c) { $Iscc = $c; break }
        }
        if (-not $Iscc) { throw 'Inno Setup 6 ISCC.exe not found' }
    }
    $protoVersion = [regex]::Match((Get-Content 'components/pulselink/crates/pulselink-proto/Cargo.toml' -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
    $dspVersion = [regex]::Match((Get-Content 'components/pulselink/crates/pulselink-dsp/Cargo.toml' -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
    $senderVersion = [regex]::Match((Get-Content 'components/pulselink/crates/pulselink-studio/Cargo.toml' -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
    $obsVersion = [regex]::Match((Get-Content 'components/pulselink/crates/pulselink-obs/Cargo.toml' -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
    $installerVersion = [regex]::Match((Get-Content 'installer/PulseLune.iss' -Raw), '#define AppVersion "([^"]+)"').Groups[1].Value
    if (!$senderVersion -or $senderVersion -ne $protoVersion -or $senderVersion -ne $dspVersion -or $senderVersion -ne $obsVersion -or $senderVersion -ne $installerVersion) {
        throw "Version mismatch: proto=$protoVersion dsp=$dspVersion sender=$senderVersion obs=$obsVersion iss=$installerVersion"
    }
    $stage = Join-Path $root 'dist/stage'
    New-Item -ItemType Directory -Force -Path "$stage/sender", "$stage/obs" | Out-Null
    Invoke-CheckedCommand cargo @('build','--manifest-path','components/pulselink/Cargo.toml','--release','--locked','-p','pulselink-studio','-p','pulselink-obs')
    Copy-Item 'components/pulselink/target/release/PulseLuneSender.exe' "$stage/sender/PulseLune-Sender.exe" -Force
    Copy-Item 'components/pulselink/target/release/pulselink_obs.dll' "$stage/obs/pulselune-obs.dll" -Force

    Invoke-CheckedCommand python @('scripts/package-notices.py')
    Invoke-CheckedCommand python @('scripts/package-source.py')
    Invoke-CheckedCommand $Iscc @('installer/PulseLune.iss')
    $setup = "dist/PulseLune-Studio-$senderVersion-Setup.exe"
    $hash = Get-FileHash $setup -Algorithm SHA256
    ('{0}  {1}' -f $hash.Hash.ToLowerInvariant(), (Split-Path $setup -Leaf)) |
        Set-Content -LiteralPath "$setup.sha256" -Encoding ascii

    # Always emit complete SHA256SUMS.txt covering all 5 release artifacts!
    $sumFiles = @(
        $setup,
        "dist/PulseLune-Studio-$senderVersion-source.zip",
        "$stage/sender/PulseLune-Sender.exe",
        "$stage/obs/pulselune-obs.dll",
        "$stage/THIRD-PARTY-NOTICES.txt"
    )
    $lines = foreach ($f in $sumFiles) {
        $fh = (Get-FileHash $f -Algorithm SHA256).Hash.ToLowerInvariant()
        '{0}  {1}' -f $fh, (Split-Path $f -Leaf)
    }
    $lines | Set-Content -LiteralPath "$stage/SHA256SUMS.txt" -Encoding ascii
    $lines
} finally {
    Pop-Location
}
