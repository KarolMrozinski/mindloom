@echo off
echo Building MindLoom...

REM Build the Rust backend
echo Building Rust components...
cargo build

REM Install Node.js dependencies 
echo Installing JavaScript dependencies...
npm install

REM Build frontend
echo Building frontend...
npm run build

echo.
echo Build complete!
pause