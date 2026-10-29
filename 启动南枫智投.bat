@echo off
chcp 65001 >nul
setlocal DisableDelayedExpansion
set "NANFENG_PWSH=%ProgramFiles%\PowerShell\7\pwsh.exe"
if not exist "%NANFENG_PWSH%" (
  echo 未找到 PowerShell 7。请安装后重新打开南枫智投。
  pause
  exit /b 1
)
"%NANFENG_PWSH%" -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "%~dp0scripts\start-current-windows.ps1"
exit /b %errorlevel%
