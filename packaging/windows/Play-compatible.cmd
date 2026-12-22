@echo off
setlocal
cd /d "%~dp0"
set "RUST_LOG=warn,bevy_render::renderer=info"
set "WGPU_FORCE_FALLBACK_ADAPTER=0"
for %%B in (vulkan dx12 software) do (
    set "WGPU_BACKEND=%%B"
    if "%%B"=="software" (
        set "WGPU_BACKEND=dx12"
        set "WGPU_FORCE_FALLBACK_ADAPTER=1"
    )
    echo Trying %%B. Log: "%TEMP%\SFH3-Rust-%%B.log"
    "%~dp0SFH3-Rust.exe" %* > "%TEMP%\SFH3-Rust-%%B.log" 2>&1
    if not errorlevel 1 exit /b 0
    findstr /i /c:"Unable to find a GPU" /c:"RequestDeviceError" /c:"Failed to create wgpu surface" "%TEMP%\SFH3-Rust-%%B.log" >nul
    if errorlevel 1 (
        type "%TEMP%\SFH3-Rust-%%B.log"
        if "%~1"=="" pause
        exit /b 1
    )
)
echo No renderer could initialize. See the logs listed above.
if "%~1"=="" pause
exit /b 1
