@echo off
rem Builds Mandragora. Usage: build [-Release] [-Test] [extra cargo args]
rem Calls build.ps1 so it works even where running .ps1 scripts is not allowed.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build.ps1" %*
exit /b %ERRORLEVEL%
