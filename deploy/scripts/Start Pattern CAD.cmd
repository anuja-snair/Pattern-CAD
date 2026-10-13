@echo off
rem Pattern CAD evaluation on this computer (SPIKE-004). Needs Docker Desktop running.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0atelier-eval.ps1" %*
pause
