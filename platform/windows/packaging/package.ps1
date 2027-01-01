$ErrorActionPreference='Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$commit = git rev-parse HEAD
if ($LASTEXITCODE -or $commit -notmatch '^[a-f0-9]{40}$') { throw 'Invalid revision' }
$build="$commit-$env:GITHUB_RUN_ID-$env:GITHUB_RUN_ATTEMPT"
$stage='target/engineering'; $rescue='target/recovery'
New-Item -ItemType Directory "$stage/research",$rescue | Out-Null
Copy-Item prediction.conf,target/native/TypingLab.exe,packaging/TypingLab.cmd,target/native/service.dll,target/release/engine.exe,packaging/Start-Engine.cmd,packaging/Download.ps1 $stage
# Reuse the pinned CLI's dictionaries subcommand without requiring keyboard.exe at runtime.
$env:RUSTUP_TOOLCHAIN='1.100.0'
$env:RUSTFLAGS='-C target-feature=+crt-static'
cargo build --manifest-path ../../Cargo.toml --bin keyboard --target-dir target/setup --release --offline --locked
if ($LASTEXITCODE) { throw 'P1 setup build failed' }
Remove-Item Env:RUSTFLAGS
Copy-Item target/setup/release/keyboard.exe "$stage/fusion-setup.exe"
$docs=@('research/sources.tsv','THIRD_PARTY_NOTICES.md','THIRD_PARTY_NOTICES.en.md','LICENSING.md','LICENSING.en.md','DICTIONARY_SOURCES.md','DICTIONARY_SOURCES.en.md')
New-Item -ItemType Directory "$stage/LICENSES" | Out-Null
$docs += @(Get-Content ../../packaging/licenses.list | ForEach-Object { "LICENSES/$_" })
foreach ($file in $docs) { Copy-Item -LiteralPath "../../$file" -Destination "$stage/$file" }
$header=@("#define BUILD_ID L`"$build`"",'struct Entry { const wchar_t* name; const char* sha; };','const Entry payload[] = {')
foreach ($file in 'engine.exe','service.dll') {
    $hash=(Get-FileHash "$stage/$file").Hash
    $header+="{L`"$file`", `"$hash`"},"
}
($header+'};') | Set-Content target/payload.h -Encoding ascii
cl.exe /nologo /std:c++17 /EHsc /W4 /MT /Itarget packaging/profile.cpp /Fe:target/recovery.exe
if ($LASTEXITCODE) { throw 'Recovery build failed' }
cl.exe /nologo /std:c++17 /EHsc /W4 /MT /Itarget /DALPHA_FIXTURE packaging/profile.cpp /Fe:target/fixture.exe
if ($LASTEXITCODE) { throw 'Fixture build failed' }
python tests/lifecycle.py
if ($LASTEXITCODE) { throw 'File lifecycle failed' }
$common=@('LICENSE','recovery.exe','Status.cmd','Repair.cmd','Uninstall.cmd','Clean.cmd','USER_GUIDE.md','USER_GUIDE.en.md','RECOVERY.md','RECOVERY.en.md','VERSION.txt')
foreach ($dir in $rescue,$stage) {
    Copy-Item ../../LICENSE,target/recovery.exe,USER_GUIDE.md,USER_GUIDE.en.md,RECOVERY.md,RECOVERY.en.md $dir
    foreach ($pair in 'Status status','Repair repair','Uninstall remove','Clean clean') {
        $name,$op=$pair.Split(' ')
        @('@echo off',"`"%~dp0recovery.exe`" $op",'pause') | Set-Content "$dir/$name.cmd" -Encoding ascii
    }
    @('Alpha1 ENGINEERING-UNVALIDATED | file staging only | no TSF registration',"Commit: $commit","Compatible build only: $build") | Set-Content "$dir/VERSION.txt" -Encoding ascii
    $list=$common
    if ($dir -eq $stage) { $list+='prediction.conf','TypingLab.exe','TypingLab.cmd','engine.exe','service.dll','Start-Engine.cmd','Download.ps1','fusion-setup.exe'; $list += $docs }
    $rows=foreach ($name in $list) { "$((Get-FileHash "$dir/$name").Hash)  $name" }
    $rows | Set-Content "$dir/SHA256SUMS.txt" -Encoding ascii
    Compress-Archive "$dir/*" "$dir.zip"
    Expand-Archive "$dir.zip" "$dir-extracted"
    python tests/guides.py "$dir-extracted"
    if ($LASTEXITCODE) { throw "Guide links or content differ" }
    Push-Location "$dir-extracted"
    try {
        if ((Get-ChildItem -Recurse -File).Count -ne ($list.Count+1)) { throw 'Unexpected files' }
        foreach ($row in $rows) {
            $hash,$name=$row -split '  ',2
            if ((Get-FileHash $name).Hash -ne $hash) { throw $name }
            if ($name -match '\.(dll|exe)$') {
                # A fresh Windows desktop does not necessarily have the VC++ redistributable.
                $imports = & dumpbin.exe /nologo /dependents $name
                if ($LASTEXITCODE -or !($imports -match '\.dll\s*$')) { throw "Cannot inspect $name" }
                if ($imports -match '^\s*(MSVCP|VCRUNTIME|CONCRT|VCOMP)\d+.*\.dll\s*$') {
                    throw "Unexpected Visual C++ runtime dependency in $name"
                }
                Write-Host "PASS: $name has no VC++ redistributable imports"
                $b=[IO.File]::ReadAllBytes((Resolve-Path $name).Path); $off=[BitConverter]::ToInt32($b,60)
                if ([BitConverter]::ToUInt32($b,$off) -ne 17744 -or [BitConverter]::ToUInt16($b,$off+4) -ne 34404) { throw 'Expected PE x64' }
            }
        }
        foreach ($op in 'status','repair','remove','clean') {

            & .\recovery.exe $op
            if ($LASTEXITCODE -and !($op -eq 'repair' -and $LASTEXITCODE -eq 5)) { throw 'Dry run failed' }
        }
        if ($dir -eq $stage) {
            & .\recovery.exe verify
            if ($LASTEXITCODE -ne 11) { throw 'Unsigned engineering build must fail trust preflight' }
            Write-Host 'PASS: unsigned x64 payload rejected by offline trust preflight'
            & ..\native\load.exe (Resolve-Path service.dll).Path
            if ($LASTEXITCODE) { throw 'DLL load failed' }
            & .\Download.ps1 setup --yes
            if ($LASTEXITCODE) { throw 'P1 download failed' }
            powershell.exe -NoProfile -NonInteractive -File .\Download.ps1 check
            if ($LASTEXITCODE) { throw 'P1 offline check failed' }
            python ../../../../tests/setup.py . data
            if ($LASTEXITCODE) { throw 'P1 setup regression failed' }
            $env:KEYBOARD_NO_ASPELL='1'
            python ..\..\tests\extracted.py
            if ($LASTEXITCODE) { throw 'Engine test failed' }
            $env:D=(Resolve-Path data).Path
            $env:RUSTUP_TOOLCHAIN='1.100.0'
            cargo test --manifest-path ../../../../Cargo.toml --locked --offline --release -- --include-ignored
            if ($LASTEXITCODE) { throw 'Shared core regression failed' }
        }
    } finally { Pop-Location }
}
