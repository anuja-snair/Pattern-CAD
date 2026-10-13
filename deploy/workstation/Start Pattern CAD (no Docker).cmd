@echo off
rem Pattern CAD on this computer without Docker (SPIKE-005). Needs Python 3.12+.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0start-workstation.ps1" %*
pause
