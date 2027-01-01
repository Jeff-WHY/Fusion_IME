@echo off
setlocal
pushd "%~dp0" || exit /b 1
set "KEYBOARD_NO_ASPELL=1"
".\keyboard.exe" dictionaries setup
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
