@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "KEYBOARD_NO_ASPELL=1"
if not exist data\OpenCC_TSCharacters.txt (echo Missing public data. & pause & exit /b 1)
echo Typing lab only. Wait for the engine to load before typing.
echo Close the lab window and press Ctrl+C here to stop the lab engine.
if /i "%~1"=="--isolate" (
  start "" "%~dp0TypingLab.exe" --isolate
) else (
  start "" "%~dp0TypingLab.exe"
)
engine.exe --public data --pipe --typing-lab
if errorlevel 1 pause
