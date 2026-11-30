@echo off
rem Share Pattern CAD online through a temporary Cloudflare link with a visitor password.
rem Start Pattern CAD first.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0share-online.ps1" %*
pause
