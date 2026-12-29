# CI only. No profile changes. Only the normal engine, never the CI endpoint.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$commit = (git rev-parse HEAD)
if ($LASTEXITCODE -or $commit -notmatch '^[0-9a-f]{40}$') { throw 'No source revision' }
$stage = 'target/engineering'
if (Test-Path $stage) { throw 'Use a clean build directory' }
New-Item -ItemType Directory "$stage/research" | Out-Null
Copy-Item target/native/service.dll,target/native/profile.exe,target/release/engine.exe $stage
Copy-Item packaging/Start-Engine.cmd,../../Download.ps1,USER_GUIDE.md,USER_GUIDE.en.md $stage
Copy-Item ../../research/sources.tsv "$stage/research/"
@('Fusion IME Windows x64 TSF ENGINEERING ONLY - NOT DESKTOP VALIDATED',"Commit: $commit",'Core baseline: fb77f8e1375bec0dbff529f3033e42d9aaf30ac4',"Run: $env:GITHUB_RUN_ID") | Set-Content "$stage/VERSION.txt" -Encoding ascii
$manifest = foreach ($name in @('engine.exe','service.dll','profile.exe','Start-Engine.cmd','Download.ps1','USER_GUIDE.md','USER_GUIDE.en.md','research/sources.tsv','VERSION.txt')) {
    $hash = (Get-FileHash "$stage/$name" -Algorithm SHA256).Hash
    "$hash  $name"
}
$manifest | Set-Content "$stage/SHA256SUMS.txt" -Encoding ascii
Compress-Archive -Path "$stage/*" -DestinationPath target/engineering-check.zip
Expand-Archive target/engineering-check.zip -DestinationPath 'target/clean VM'
Push-Location 'target/clean VM'
try {
    foreach ($row in $manifest) {
        $expected, $file = $row -split '  ',2
        if ((Get-FileHash $file).Hash -ne $expected) { throw "Digest mismatch: $file" }
    }
    & ..\native\load.exe (Resolve-Path service.dll).Path
    if ($LASTEXITCODE) { throw 'DLL load failed' }
    & .\profile.exe  # no arguments: preview only
    if ($LASTEXITCODE) { throw 'Profile dry run failed' }
    & .\Download.ps1
    if ($LASTEXITCODE) { throw 'Data setup failed' }
    $env:KEYBOARD_NO_ASPELL = '1'
    $reply = python ..\..\tests\extracted.py
    if ($LASTEXITCODE) { throw 'Packaged engine test failed' }
    $reply
} finally { Pop-Location }
