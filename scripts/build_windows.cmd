@echo off
echo Building Geeks OSINT for Windows (CMD / PowerShell)...
cargo build --release
if %errorlevel% neq 0 (
    echo Build failed!
    exit /b %errorlevel%
)
if not exist dist mkdir dist
copy /Y target\release\geeks-osint.exe dist\ >nul
copy /Y target\release\gosint.exe dist\ >nul
echo Build succeeded! Binaries in dist\
