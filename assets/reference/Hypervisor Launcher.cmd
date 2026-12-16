@echo off
setlocal EnableExtensions
set "TOTAL=5"
set "MSI_WAS_RUNNING=0"
tasklist /FI "IMAGENAME eq MSIAfterburner.exe" | find /I "MSIAfterburner.exe" >nul
if %errorlevel%==0 set "MSI_WAS_RUNNING=1"
if "%MSI_WAS_RUNNING%"=="1" set "TOTAL=6"
set "STEP=0"

echo ============================
echo Elevate to Admin
echo ============================
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo [0/%TOTAL%] Relaunching with administrator privileges...
    powershell -Command "Start-Process '%~f0' -Verb RunAs"
    exit /b
)

cd /d "%~dp0"

:title

cls
title DSE Universal Launcher
color 07

set /a STEP+=1
call :PRINT_STEP "%STEP%" "Checking Core Isolation (Memory Integrity)" "Green"
echo Checking if Memory Integrity is on (it would block DSE changes).

set "CI="

for /f "tokens=3" %%A in ('reg query "HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity" /v Enabled 2^>nul ^| find /i "Enabled"') do set CI=%%A
set CI=%CI: =%

echo Detected CI value: "%CI%"

if "%CI%"=="" (
echo Core Isolation key not found. Assuming it's off.
    goto CHECK_MSI
)

if /i "%CI%"=="1" goto CORE_ON
if /i "%CI%"=="0x1" goto CORE_ON

goto CHECK_MSI

:CORE_ON
echo.
call :PRINT_STEP "%STEP%" "ERROR: Core Isolation (Memory Integrity) is ON" "Red"
echo.
echo Please DISABLE Core Isolation (Memory Integrity)
echo from Windows Security - Device Security.
echo.
echo After disabling it, RESTART your PC
echo and run this script again.
echo.
pause
goto END

:CHECK_MSI
set /a STEP+=1
call :PRINT_STEP "%STEP%" "Checking MSI Afterburner status" "Green"

set "MSI_RUNNING=0"

tasklist /FI "IMAGENAME eq MSIAfterburner.exe" | find /I "MSIAfterburner.exe" >nul
if %errorlevel%==0 (
    echo MSI Afterburner is running. Closing it for a bit...
    set "MSI_RUNNING=1"
    taskkill /IM MSIAfterburner.exe /F >nul 2>&1
) else (
    powershell -NoProfile -Command "Write-Host 'MSI Afterburner isnt running' -ForegroundColor Yellow"
)

goto CONTINUE_SCRIPT


:CONTINUE_SCRIPT
set /a STEP+=1
call :PRINT_STEP "%STEP%" "Searching for game/loader executable" "Green"

set "loader="

if exist "PBZ.exe" set "loader=PBZ.exe"

if not defined loader (
    powershell -NoProfile -Command "Write-Host 'ERROR: No loader executable found!' -ForegroundColor Red"
    pause
    goto END
)
echo Loader executable found: %loader%

goto DISABLING_DSE


:DISABLING_DSE
set /a STEP+=1
call :PRINT_STEP "%STEP%" "Disabling DSE" "Green"
echo Temporarily disabling Driver Signature Enforcement.

kvc.exe dse off

start "" "%loader%"

powershell -NoProfile -Command "$bar=''; $total=3; 1..$total | ForEach-Object { $bar+='#'; Write-Host -NoNewline (\"`rLaunching %loader% [\"+$_+\"/\"+$total+\"] \"+$bar); Start-Sleep -Seconds 1 }; Write-Host"

goto ENABLING_DSE


:ENABLING_DSE
set /a STEP+=1
call :PRINT_STEP "%STEP%" "Enabling DSE" "Blue"
echo Re-enabling Driver Signature Enforcement after launch.

kvc.exe dse on

if "%MSI_RUNNING%"=="1" (
    set "TOTAL=6"
    set "STEP=6"
    call :PRINT_STEP "6" "Restoring MSI Afterburner state" "Green"

    echo Restarting MSI Afterburner...
    start "" "C:\Program Files (x86)\MSI Afterburner\MSIAfterburner.exe"
)

:END
echo.
powershell -NoProfile -Command "$bar='' ; $total=2; 1..$total | ForEach-Object { $bar+='#'; Write-Host -NoNewline (\"`rAll Done. Closing in [\"+$_+\"/\"+$total+\"] \"+$bar); Start-Sleep -Seconds 1 }; Write-Host"
endlocal
exit /b

:: ============================
:: UI HELPERS
:: ============================
:PRINT_STEP
set "STEP_NUM=%~1"
set "STEP_TITLE=%~2"
set "STEP_COLOR=%~3"
powershell -NoProfile -Command ^
 "$n='%STEP_NUM%'; $total='%TOTAL%'; $t='%STEP_TITLE%'; $c='%STEP_COLOR%';" ^
 "Write-Host ''; Write-Host ('='*80) -ForegroundColor DarkGray;" ^
 "Write-Host ('  ['+$n+'/'+$total+'] '+$t) -ForegroundColor $c;" ^
 "Write-Host ('='*80) -ForegroundColor DarkGray; Write-Host ''"
exit /b

