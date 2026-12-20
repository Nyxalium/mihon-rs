@echo off
setlocal enabledelayedexpansion
rem Recompiles the Java bridge (src -> classes) with the bundled JRE and ecj.
set "DIR=%~dp0"
set "JAVA=%DIR%jre\bin\java.exe"
if not exist "%JAVA%" set "JAVA=java"
set "CP="
for %%f in ("%DIR%libs\*.jar") do set "CP=!CP!;%%~ff"
set "CP=!CP:~1!"
dir /s /b "%DIR%src\*.java" > "%DIR%sources.txt"
if not exist "%DIR%classes" mkdir "%DIR%classes"
"%JAVA%" -jar "%DIR%ecj.jar" -nowarn -encoding UTF-8 -source 17 -target 17 -cp "!CP!" -d "%DIR%classes" @"%DIR%sources.txt"
if errorlevel 1 exit /b 1
echo Bridge compiled to %DIR%classes
