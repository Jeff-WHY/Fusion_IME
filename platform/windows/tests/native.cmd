@echo off
setlocal
cd /d "%~dp0.." || exit /b 1
if not exist target\native mkdir target\native
cd target\native || exit /b 1
cl /nologo /std:c++17 /W4 /EHsc ..\..\tests\keys.cpp /Fe:keys.exe || exit /b 1
keys.exe || exit /b 1
cl /nologo /std:c++17 /W4 /EHsc ..\..\tests\lifecycle.cpp /Fe:lifecycle.exe || exit /b 1
lifecycle.exe || exit /b 1
cl /nologo /std:c++17 /W4 /EHsc ..\..\tests\vectors.cpp /Fe:vectors.exe || exit /b 1
vectors.exe ..\..\protocol\vectors.txt || exit /b 1
cl /nologo /std:c++17 /W4 /EHsc /LD ..\..\tsf\service.cpp uuid.lib ole32.lib oleaut32.lib advapi32.lib user32.lib /Fe:service.dll /link /DEF:..\..\tsf\service.def || exit /b 1
cl /nologo /std:c++17 /W4 /EHsc ..\..\tests\load.cpp uuid.lib ole32.lib /Fe:load.exe || exit /b 1
load.exe "%CD%\service.dll" || exit /b 1
cl /nologo /std:c++17 /MT /W4 /EHsc ..\..\lab\typing.cpp uuid.lib ole32.lib oleaut32.lib advapi32.lib user32.lib gdi32.lib msctf.lib /Fe:TypingLab.exe /link /SUBSYSTEM:WINDOWS || exit /b 1
