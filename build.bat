@echo off
echo Building DupKiller...
cargo build --release
if %ERRORLEVEL% EQU 0 (
    echo Build successful! Executable is at target\release\dupkiller.exe
) else (
    echo Build failed!
    exit /b 1
)
