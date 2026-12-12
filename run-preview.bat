@echo off
cd /d "%~dp0"
echo Obsi Client preview (mode browser, mock backend): http://localhost:1420
python -m http.server 1420 --directory src
pause
