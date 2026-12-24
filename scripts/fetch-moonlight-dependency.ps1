$ErrorActionPreference = 'Stop'
$path = Join-Path (Split-Path -Parent $PSScriptRoot) 'components/moonlight/deps/moonlight-common-c'
$commit = 'f007641bd148a0d2f3b611178f4f606facb9156b'
if (!(Test-Path (Join-Path $path 'CMakeLists.txt'))) {
    & git clone https://github.com/moonlight-stream/moonlight-common-c.git $path
    if ($LASTEXITCODE -ne 0) { throw 'Clone failed' }
    & git -C $path checkout --detach $commit
    if ($LASTEXITCODE -ne 0) { throw 'Pinned checkout failed' }
}
$head = & git -C $path rev-parse HEAD
if ($LASTEXITCODE -ne 0 -or $head -ne $commit) { throw "Dependency must be checked out at $commit. Review local changes before switching revisions." }
& git -C $path submodule update --init --recursive
if ($LASTEXITCODE -ne 0) { throw 'Submodule initialization failed' }
