@echo off
setlocal
set "RUSTFLAGS=-C target-feature=+crt-static"
cd /d "%~dp0.." || exit /b 1
cargo build --release --locked --features tsf-pipe || exit /b 1
cargo build --release --locked --features ci-pipe --target-dir target\ci || exit /b 1
cd target\ci\release || exit /b 1
cl /nologo /std:c++17 /W4 /EHsc /MT /DFUSION_PIPE_TEST ..\..\..\tests\pipe_test.cpp advapi32.lib /Fe:pipe_test.exe || exit /b 1
powershell -NoProfile -NonInteractive -Command "$p=Start-Process -FilePath .\engine.exe -ArgumentList '--fixture','--pipe' -PassThru -NoNewWindow; try { .\pipe_test.exe; if ($LASTEXITCODE) {throw 'Pipe test failed'} } finally { if (!$p.HasExited) {$p.Kill(); $p.WaitForExit()} }" || exit /b 1
