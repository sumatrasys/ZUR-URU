@echo off
:: This script builds URU Windows GUI from WSL-accessible project directory
:: Run this from Windows PowerShell/cmd as Administrator

set PROJECT_DIR=D:\saleesh\Projects\PC\URU\platforms\windows\Uru.App
set OUT_X64=D:\saleesh\Projects\PC\URU\release_windows
set OUT_ARM64=D:\saleesh\Projects\PC\URU\release_windows_arm64

echo [1/2] Building win-x64...
dotnet publish "%PROJECT_DIR%\UruApp.csproj" -c Release -r win-x64 --self-contained true /p:PublishSingleFile=true -o "%OUT_X64%"
if errorlevel 1 goto :err

echo [2/2] Building win-arm64...
dotnet publish "%PROJECT_DIR%\UruApp.csproj" -c Release -r win-arm64 --self-contained true /p:PublishSingleFile=true -o "%OUT_ARM64%"
if errorlevel 1 goto :err

echo Done! Binaries in:
echo   %OUT_X64%
echo   %OUT_ARM64%
pause
exit /b 0

:err
echo Build failed!
pause
exit /b 1
