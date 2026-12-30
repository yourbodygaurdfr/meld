#Requires -Version 5.1
$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $PSScriptRoot

function Compress-GzipFile([string]$SourcePath, [string]$DestPath) {
    $inBytes = [System.IO.File]::ReadAllBytes($SourcePath)
    $outStream = [System.IO.File]::Create($DestPath)
    try {
        $gzip = New-Object System.IO.Compression.GZipStream($outStream, [System.IO.Compression.CompressionLevel]::Optimal)
        try {
            $gzip.Write($inBytes, 0, $inBytes.Length)
        } finally {
            $gzip.Dispose()
        }
    } finally {
        $outStream.Dispose()
    }
}

Write-Host "==> [1/3] Building Meld Studio UI (React 19 + Vite + Tailwind v4)..." -ForegroundColor Cyan
Push-Location -LiteralPath (Join-Path $RootDir "meld-preview")
try {
    $ErrorActionPreference = "Continue"
    npm ci --no-audit --no-fund
    if ($LASTEXITCODE -ne 0) { throw "npm ci failed" }
    npm run build
    if ($LASTEXITCODE -ne 0) { throw "npm run build failed" }
    $ErrorActionPreference = "Stop"
} finally {
    Pop-Location
}

Write-Host "==> [2/3] Compressing embedded Studio assets..." -ForegroundColor Cyan
Copy-Item -LiteralPath (Join-Path $RootDir "meld-preview\dist\index.html") -Destination (Join-Path $RootDir "meld-app\assets\index.html") -Force
Compress-GzipFile (Join-Path $RootDir "meld-preview\dist\assets\app.js") (Join-Path $RootDir "meld-app\assets\app.js.gz")
Compress-GzipFile (Join-Path $RootDir "meld-preview\dist\assets\app.css") (Join-Path $RootDir "meld-app\assets\app.css.gz")

Write-Host "==> [3/3] Compiling standalone Meld.exe..." -ForegroundColor Cyan
Push-Location -LiteralPath (Join-Path $RootDir "meld-app")
try {
    $ErrorActionPreference = "Continue"
    $targets = (rustup target list --installed 2>$null)
    if (($targets -match "x86_64-pc-windows-gnu") -and ($null -ne (Get-Command "windres" -ErrorAction SilentlyContinue))) {
        cargo build --release --target x86_64-pc-windows-gnu
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
        $builtExe = Join-Path $RootDir "meld-app\target\x86_64-pc-windows-gnu\release\meld.exe"
    } else {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
        $builtExe = Join-Path $RootDir "meld-app\target\release\meld.exe"
    }
    $ErrorActionPreference = "Stop"
} finally {
    Pop-Location
}

$ReleaseDir = Join-Path $RootDir "release"
New-Item -ItemType Directory -Force -Path $ReleaseDir | Out-Null
$OutExe = Join-Path $ReleaseDir "Meld.exe"
Copy-Item -LiteralPath $builtExe -Destination $OutExe -Force

$hash = (Get-FileHash -LiteralPath $OutExe -Algorithm SHA256).Hash.ToLower()
"$hash  Meld.exe" | Set-Content -LiteralPath (Join-Path $ReleaseDir "SHA256SUMS.txt") -Encoding ASCII

$sizeKb = [Math]::Round((Get-Item -LiteralPath $OutExe).Length / 1024, 1)
Write-Host "==> Done! Built $OutExe ($sizeKb KB | SHA256: $hash)" -ForegroundColor Green
