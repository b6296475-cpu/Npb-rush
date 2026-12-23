@echo off
chcp 65001 >nul
cd /d "%~dp0"
where python >nul 2>nul
if errorlevel 1 (
  echo Python tidak ditemukan. Install dari https://www.python.org/downloads/ lalu jalankan lagi.
  pause
  exit /b 1
)
python push_update.py %*
pause
