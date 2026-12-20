@echo off
setlocal
set "MINGW=%LOCALAPPDATA%\mihon-rs-tools\mingw64\bin"
if exist "%MINGW%\as.exe" set "PATH=%MINGW%;%PATH%"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
cd /d "%~dp0"
rem Prefer the GNU toolchain when it is installed (original setup); otherwise use the default one (e.g. MSVC).
set "TOOLCHAIN="
rustup toolchain list 2>nul | findstr /b /c:"stable-x86_64-pc-windows-gnu" >nul && set "TOOLCHAIN=+stable-x86_64-pc-windows-gnu"
cargo %TOOLCHAIN% build --release
if errorlevel 1 exit /b 1
copy /y target\release\mihon-rs.exe mihon-rs.exe >nul 2>&1
if not errorlevel 1 (
  if exist mihon-rs.new.exe del mihon-rs.new.exe >nul 2>&1
  if exist mihon-rs.latest.exe del mihon-rs.latest.exe >nul 2>&1
  echo Built %~dp0mihon-rs.exe
  exit /b 0
)
copy /y target\release\mihon-rs.exe mihon-rs.new.exe >nul 2>&1
if not errorlevel 1 (
  echo mihon-rs.exe is currently running/locked; copied the new build to %~dp0mihon-rs.new.exe
  exit /b 0
)
copy /y target\release\mihon-rs.exe mihon-rs.latest.exe >nul 2>&1
if not errorlevel 1 (
  echo mihon-rs.exe and mihon-rs.new.exe are currently running/locked; copied the new build to %~dp0mihon-rs.latest.exe
  exit /b 0
)
echo mihon-rs.exe, mihon-rs.new.exe and mihon-rs.latest.exe are all locked by running instances.
exit /b 1
