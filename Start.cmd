@echo off
setlocal
pushd "%~dp0" || exit /b 1
powershell.exe -NoProfile -File ".\Download.ps1"
if errorlevel 1 goto failure
".\keyboard.exe"
if errorlevel 1 goto failure
popd
exit /b 0
:failure
echo Setup or launch failed. See TESTING.en.md or TESTING.md.
pause
popd
exit /b 1
