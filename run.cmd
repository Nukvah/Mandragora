@echo off
rem Runs Mandragora. Usage: run [-Release] [extra cargo args]
rem Calls run.ps1 so it works even where running .ps1 scripts is not allowed.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0run.ps1" %*
exit /b %ERRORLEVEL%
