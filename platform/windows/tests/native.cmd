@echo off
setlocal
cd /d "%~dp0.." || exit /b 1
if not exist target\native mkdir target\native
cd target\native || exit /b 1
cl /nologo /std:c++17 /W4 /EHsc ..\..\tests\vectors.cpp /Fe:vectors.exe || exit /b 1
vectors.exe ..\..\protocol\vectors.txt || exit /b 1
cl /nologo /std:c++17 /W4 /EHsc /LD ..\..\tsf\service.cpp uuid.lib ole32.lib /Fe:service.dll || exit /b 1
cl /nologo /std:c++17 /W4 /EHsc ..\..\tests\load.cpp uuid.lib ole32.lib /Fe:load.exe || exit /b 1
load.exe "%CD%\service.dll" || exit /b 1
