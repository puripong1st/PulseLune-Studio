[CmdletBinding()]
param(
    [string]$Iscc = 'ISCC.exe'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    function Invoke-CheckedCommand([string]$Command, [string[]]$Arguments) {
        & $Command @Arguments
        if ($LASTEXITCODE -ne 0) { throw "$Command failed with exit code $LASTEXITCODE" }
    }
    $senderVersion = [regex]::Match((Get-Content 'components/pulselink/crates/pulselink-studio/Cargo.toml' -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
    $obsVersion = [regex]::Match((Get-Content 'components/pulselink/crates/pulselink-obs/Cargo.toml' -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
    $installerVersion = [regex]::Match((Get-Content 'installer/PulseLune.iss' -Raw), '#define AppVersion "([^"]+)"').Groups[1].Value
    if (!$senderVersion -or $senderVersion -ne $obsVersion -or $senderVersion -ne $installerVersion) {
        throw 'Sender, OBS and installer versions must match before staging a release. For phase 0.4 development use dist/dev-0.4 and docs/testing-0.4.md.'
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
    $hash
} finally {
    Pop-Location
}
