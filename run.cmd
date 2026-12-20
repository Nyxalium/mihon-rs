@echo off
setlocal
cd /d "%~dp0"
set "EXE=%~dp0mihon-rs.exe"
if exist "%~dp0mihon-rs.new.exe" set "EXE=%~dp0mihon-rs.new.exe"
if exist "%~dp0mihon-rs.latest.exe" set "EXE=%~dp0mihon-rs.latest.exe"
if "%~1"=="" (
  start "" "%EXE%" "%~dp0library"
) else (
  start "" "%EXE%" "%~1"
)
