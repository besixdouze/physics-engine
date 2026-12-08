@echo off
rem Builds one C or C++ kill-test harness (docs/ROADMAP.md G2.7):   build_cpp.bat jolt|box3d
rem
rem cmake, ninja and cl come from the Visual Studio Build Tools. This file calls vcvars64.bat
rem inside its own cmd process, so the PATH of the user's shell is not changed.
setlocal

set "ENGINE=%~1"
if "%ENGINE%"=="jolt" set "SRCVAR=JOLT_SRC" & set "SRCDIR=JoltPhysics" & goto :known
if "%ENGINE%"=="box3d" set "SRCVAR=BOX3D_SRC" & set "SRCDIR=box3d" & goto :known
echo usage: build_cpp.bat jolt^|box3d
exit /b 2
:known

set "VCVARS=%ProgramFiles(x86)%\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
if exist "%VCVARS%" goto :found
set "VCVARS=%ProgramFiles(x86)%\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
if exist "%VCVARS%" goto :found
echo vcvars64.bat was not found under the Visual Studio Build Tools install.
exit /b 1
:found
echo build_cpp.bat: using "%VCVARS%"
call "%VCVARS%" >nul
if errorlevel 1 exit /b 1

set "HERE=%~dp0"
set "SRC=%HERE%target\src\%SRCDIR%"
set "OUT=%HERE%target\build\%ENGINE%"
if not exist "%SRC%" echo The engine source is missing: "%SRC%" (see tools\comparison\README.md) & exit /b 1

cmake -S "%HERE%%ENGINE%" -B "%OUT%" -G Ninja -DCMAKE_BUILD_TYPE=Release "-D%SRCVAR%=%SRC%" "-DFETCHCONTENT_BASE_DIR=%OUT%\_deps"
if errorlevel 1 exit /b 1
cmake --build "%OUT%"
if errorlevel 1 exit /b 1
echo build_cpp.bat: built %ENGINE% in "%OUT%"
