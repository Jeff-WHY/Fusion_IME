@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "KEYBOARD_NO_ASPELL=1"
if not exist data\OpenCC_TSCharacters.txt (
  echo Prepare the verified public data with Download.ps1 first. See USER_GUIDE.en.md.
  pause
  exit /b 1
)
echo Fusion TSF engineering test. Switch away before stopping with Ctrl+C.
if /i "%~1"=="--memory-off" (
  engine.exe --public data --pipe --memory-off
) else (
  engine.exe --public data --pipe
)
if errorlevel 1 (
  echo Cannot start. Verify the data and check for an existing engine. Do not elevate.
  pause
  exit /b 1
)
