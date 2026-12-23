@echo off
setlocal

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%I in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VS=%%I"

if not defined VS (
    echo Nie znaleziono Visual C++ Build Tools.
    echo Zainstaluj zestaw "Desktop development with C++".
    pause
    exit /b 1
)

call "%VS%\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1

start "Numerical methods" cmd /k ""%USERPROFILE%\.cargo\bin\cargo.exe" run"
