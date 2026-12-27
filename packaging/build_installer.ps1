<#
.SYNOPSIS
  Builds the standalone 1-click Windows installer: packaging\output\RoseSetup.exe
  Bundles: Rose.exe (Pure Rust UI) + Official Python 3.11.9 Embeddable + pre-installed pip packages + backend + models + skills + chrome-extension.
#>
param(
    [switch]$SkipRustBuild,
    [switch]$SkipDownload
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$PackDir = $PSScriptRoot
$CacheDir = Join-Path $PackDir ".cache"
$StageDir = Join-Path $PackDir "staging"
$OutDir = Join-Path $PackDir "output"
$PyVer = "3.11.9"
$PyZipName = "python-$PyVer-embed-amd64.zip"
$PyUrl = "https://www.python.org/ftp/python/$PyVer/$PyZipName"
$PyZip = Join-Path $CacheDir $PyZipName

Write-Host "=== Rose AI Windows Installer Builder ===" -ForegroundColor Cyan
Write-Host "Repo: $RepoRoot"

# 1. Build Rose.exe (release, static CRT so Rose.exe never needs VCRUNTIME140.dll)
if (-not $SkipRustBuild) {
    Write-Host "`n[1/5] Building Rose.exe (release, +crt-static)..." -ForegroundColor Yellow
    if (-not $env:CARGO_HOME -and (Test-Path "D:\dev-cache\.cargo")) {
        $env:CARGO_HOME = "D:\dev-cache\.cargo"
        $env:RUSTUP_HOME = "D:\dev-cache\.rustup"
        $env:PATH = "$env:CARGO_HOME\bin;$env:PATH"
    }
    $prevRustFlags = $env:RUSTFLAGS
    $env:RUSTFLAGS = if ($prevRustFlags) { "$prevRustFlags -C target-feature=+crt-static" } else { "-C target-feature=+crt-static" }
    try {
        cargo build --release --manifest-path (Join-Path $RepoRoot "rust-app\Cargo.toml")
        if ($LASTEXITCODE -ne 0) { throw "Cargo build failed with exit code $LASTEXITCODE" }
    } finally {
        $env:RUSTFLAGS = $prevRustFlags
    }
}
$RoseExe = Join-Path $RepoRoot "rust-app\target\release\Rose.exe"
if (-not (Test-Path $RoseExe)) { throw "Rose.exe not found at $RoseExe" }

# 2. Download official Python embeddable zip
New-Item -ItemType Directory -Force -Path $CacheDir, $OutDir | Out-Null
if (-not (Test-Path $PyZip)) {
    if ($SkipDownload) { throw "Python embeddable zip missing and -SkipDownload set: $PyZip" }
    Write-Host "`n[2/5] Downloading $PyZipName..." -ForegroundColor Yellow
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $PyUrl -OutFile $PyZip -UseBasicParsing
} else {
    Write-Host "`n[2/5] Using cached $PyZipName" -ForegroundColor Green
}

# 3. Prepare clean staging directory
Write-Host "`n[3/5] Preparing staging folder..." -ForegroundColor Yellow
if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
$BackendDir = Join-Path $StageDir "backend"
$PyDir = Join-Path $BackendDir "python"
$SitePkgDir = Join-Path $PyDir "Lib\site-packages"
New-Item -ItemType Directory -Force -Path $BackendDir, $PyDir, $SitePkgDir | Out-Null

# Copy Rose.exe + license files
Copy-Item $RoseExe (Join-Path $StageDir "Rose.exe") -Force
Copy-Item (Join-Path $RepoRoot "LICENSE") (Join-Path $StageDir "LICENSE") -Force
Copy-Item (Join-Path $RepoRoot "NOTICE.md") (Join-Path $StageDir "NOTICE.md") -Force

# Copy backend source & assets cleanly (robocopy handles exclusions reliably on Windows)
function Copy-CleanDir([string]$Src, [string]$Dst) {
    if (-not (Test-Path $Src)) { return }
    New-Item -ItemType Directory -Force -Path $Dst | Out-Null
    $rc = robocopy $Src $Dst /E /XD __pycache__ .pytest_cache node_modules /XF *.pyc *.pyo /NFL /NDL /NJH /NJS /NC /NS /NP
    if ($LASTEXITCODE -ge 8) { throw "robocopy failed ($LASTEXITCODE): $Src -> $Dst" }
}

$VenvPy = Join-Path $RepoRoot ".venv\Scripts\python.exe"
if (-not (Test-Path $VenvPy)) { throw "Build venv python not found: $VenvPy" }

# Extract Python embeddable
Expand-Archive -Path $PyZip -DestinationPath $PyDir -Force

# Patch python311._pth so `import site`, `Lib`, `Lib\site-packages`, and backend root (`..`) are enabled
$PthFile = Join-Path $PyDir "python311._pth"
if (Test-Path $PthFile) {
    $pthLines = @(
        "python311.zip",
        ".",
        "Lib",
        "Lib\site-packages",
        "..",
        "import site"
    )
    Set-Content -Path $PthFile -Value $pthLines -Encoding ASCII
} else {
    throw "Expected python311._pth not found in $PyDir"
}

# Copy tkinter + Tcl/Tk runtime from matching base Python (embeddable zip omits tkinter, needed by desktop_hud & click_overlay)
$BasePy = (& $VenvPy -c "import sys; print(sys.base_prefix)").Trim()
Write-Host "Bundling tkinter + Tcl/Tk from $BasePy..." -ForegroundColor Yellow
$PyLibDir = Join-Path $PyDir "Lib"
New-Item -ItemType Directory -Force -Path $PyLibDir | Out-Null
foreach ($dll in @("_tkinter.pyd", "tcl86t.dll", "tk86t.dll", "zlib1.dll")) {
    $srcDll = Join-Path $BasePy "DLLs\$dll"
    if (Test-Path $srcDll) { Copy-Item $srcDll (Join-Path $PyDir $dll) -Force }
}
Copy-CleanDir (Join-Path $BasePy "Lib\tkinter") (Join-Path $PyLibDir "tkinter")
Copy-CleanDir (Join-Path $BasePy "tcl") (Join-Path $PyDir "tcl")

# Bundle app-local Microsoft VC++ CRT DLLs next to Rose.exe AND inside backend\python\
# (ensures fresh PCs without VC++ Redistributable never hit VCRUNTIME140.dll / MSVCP140.dll errors)
$CrtCandidates = @()
if (Test-Path "D:\VSBuildTools2022\VC\Redist\MSVC") {
    $CrtCandidates += Get-ChildItem "D:\VSBuildTools2022\VC\Redist\MSVC" -Directory -ErrorAction SilentlyContinue |
        Sort-Object Name -Descending |
        ForEach-Object { Join-Path $_.FullName "x64\Microsoft.VC143.CRT" }
}
$CrtCandidates += @(
    "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Redist\MSVC\*\x64\Microsoft.VC143.CRT",
    "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Redist\MSVC\*\x64\Microsoft.VC143.CRT",
    "C:\Windows\System32"
)
$CrtDir = $null
foreach ($cand in $CrtCandidates) {
    $resolved = Resolve-Path $cand -ErrorAction SilentlyContinue | Select-Object -Last 1
    if ($resolved -and (Test-Path (Join-Path $resolved.Path "vcruntime140.dll"))) {
        $CrtDir = $resolved.Path
        break
    }
}
if ($CrtDir) {
    Write-Host "Bundling VC++ CRT DLLs from $CrtDir..." -ForegroundColor Yellow
    foreach ($crtDll in @("vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll", "msvcp140_1.dll", "concrt140.dll")) {
        $src = Join-Path $CrtDir $crtDll
        if (Test-Path $src) {
            Copy-Item $src (Join-Path $PyDir $crtDll) -Force
            Copy-Item $src (Join-Path $StageDir $crtDll) -Force
        }
    }
} else {
    Write-Warning "VC++ Redistributable CRT DLL directory not found; Python native wheels may require VC++ Redistributable on clean PCs."
}

# 4. Install Python dependencies into embedded Lib\site-packages
Write-Host "`n[4/5] Installing requirements.txt into embedded Python..." -ForegroundColor Yellow
$ReqFile = Join-Path $RepoRoot "requirements.txt"
& $VenvPy -m pip install --target $SitePkgDir --only-binary=:all: --no-warn-script-location --prefer-binary -r $ReqFile
if ($LASTEXITCODE -ne 0) {
    Write-Host "Retrying pip install without --only-binary (for pure-python sdists)..." -ForegroundColor DarkYellow
    & $VenvPy -m pip install --target $SitePkgDir --no-warn-script-location --prefer-binary -r $ReqFile
    if ($LASTEXITCODE -ne 0) { throw "pip install failed with exit code $LASTEXITCODE" }
}

# Clean up __pycache__ / tests inside site-packages? Keep small & clean: remove only __pycache__ and *.pyc
Get-ChildItem -Path $SitePkgDir -Recurse -Directory -Filter "__pycache__" -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue

# Copy backend source & assets cleanly
Copy-Item (Join-Path $RepoRoot "app.py") (Join-Path $BackendDir "app.py") -Force
Copy-Item (Join-Path $RepoRoot "requirements.txt") (Join-Path $BackendDir "requirements.txt") -Force
Copy-CleanDir (Join-Path $RepoRoot "src") (Join-Path $BackendDir "src")
Copy-CleanDir (Join-Path $RepoRoot "models") (Join-Path $BackendDir "models")
Copy-CleanDir (Join-Path $RepoRoot "skills") (Join-Path $BackendDir "skills")
Copy-CleanDir (Join-Path $RepoRoot "assets") (Join-Path $BackendDir "assets")
Copy-CleanDir (Join-Path $RepoRoot "docs") (Join-Path $BackendDir "docs")
Copy-CleanDir (Join-Path $RepoRoot "chrome-extension") (Join-Path $StageDir "chrome-extension")

# Quick sanity check: embedded python can import key modules + full backend app!
Write-Host "Verifying embedded Python imports (including tkinter & src.app)..." -ForegroundColor Yellow
$EmbPy = Join-Path $PyDir "python.exe"
& $EmbPy -c "import os, sys, tkinter, websockets, sounddevice, numpy, mss, PIL, pyautogui, pyperclip, psutil, uiautomation, pynput, onnxruntime, langgraph, httpx; sys.path.insert(0, r'$BackendDir'); import src.app; print('ALL CORE + SRC.APP IMPORTS OK')"
if ($LASTEXITCODE -ne 0) { throw "Embedded Python import verification failed!" }

# 5. Compile Inno Setup installer
Write-Host "`n[5/5] Compiling RoseSetup.exe with Inno Setup..." -ForegroundColor Yellow
$Iscc = @(
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $Iscc) {
    $cmd = Get-Command iscc -ErrorAction SilentlyContinue
    if ($cmd) { $Iscc = $cmd.Source }
}
if (-not $Iscc) { throw "Inno Setup 6 ISCC.exe not found! Install via: winget install JRSoftware.InnoSetup" }

$IssFile = Join-Path $PackDir "rose.iss"
& $Iscc $IssFile
if ($LASTEXITCODE -ne 0) { throw "ISCC failed with exit code $LASTEXITCODE" }

$SetupExe = Join-Path $OutDir "RoseSetup.exe"
$Info = Get-Item $SetupExe
Write-Host "`n=== BUILD COMPLETE ===" -ForegroundColor Green
Write-Host ("Installer: {0} ({1:N2} MB)" -f $Info.FullName, ($Info.Length / 1MB)) -ForegroundColor Green
