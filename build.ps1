<#
.SYNOPSIS
  Builds Infringe for Windows: fetches the pinned Godot (SHA512-checked) and its
  Windows export templates if they're missing, imports the project, exports the
  "Windows Desktop" preset to build\windows\Infringe.exe and zips it.

.EXAMPLE
  .\build.ps1                 # export a release build (debug menu included: dev_menu feature)
  .\build.ps1 -Run            # ... then launch it
  .\build.ps1 -DebugBuild     # export with the debug template (asserts, script errors in the console)
  .\build.ps1 -Godot C:\Tools\Godot_v4.7.2-stable_win64_console.exe   # use your own Godot

  If PowerShell refuses to run scripts:
    powershell -ExecutionPolicy Bypass -File .\build.ps1
#>
[CmdletBinding()]
param(
  [string]$Godot = "",       # path to a Godot 4.7.2 editor exe (the _console one is best)
  [switch]$DebugBuild,       # --export-debug instead of --export-release
  [switch]$Run,              # launch the build after exporting
  [switch]$NoZip,            # skip the zip
  [switch]$Bench             # launch the build's physics bench after exporting (implies -Run)
)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"   # Invoke-WebRequest is ~10x slower with the progress bar
$Root = $PSScriptRoot
Set-Location $Root

# The pinned version lives in tools/_env.sh only; read it from there.
$envSh = Get-Content (Join-Path $Root "tools/_env.sh") -Raw
if ($envSh -notmatch 'GODOT_VERSION="([^"]+)"') { throw "Couldn't read GODOT_VERSION from tools/_env.sh" }
$Version = $Matches[1]                         # e.g. 4.7.2-stable
$TplVersion = $Version -replace '-', '.'       # e.g. 4.7.2.stable
$Base = "https://github.com/godotengine/godot/releases/download/$Version"
$GodotDir = Join-Path $env:LOCALAPPDATA "Godot-$Version"
$TplDir = Join-Path $env:APPDATA "Godot\export_templates\$TplVersion"

function Get-Sums {
  $sumsPath = Join-Path $GodotDir "SHA512-SUMS.txt"
  if (-not (Test-Path $sumsPath)) {
    Write-Host "build: fetching SHA512-SUMS.txt"
    Invoke-WebRequest -UseBasicParsing -Uri "$Base/SHA512-SUMS.txt" -OutFile $sumsPath
  }
  $sums = @{}
  foreach ($line in Get-Content $sumsPath) {
    $parts = $line -split '\s+', 2
    if ($parts.Count -eq 2) { $sums[$parts[1].Trim()] = $parts[0].Trim().ToLower() }
  }
  return $sums
}

function Get-Checked([string]$File) {
  $sums = Get-Sums
  if (-not $sums.ContainsKey($File)) { throw "$File is not in SHA512-SUMS.txt" }
  $path = Join-Path $GodotDir $File
  $ok = (Test-Path $path) -and ((Get-FileHash $path -Algorithm SHA512).Hash.ToLower() -eq $sums[$File])
  if (-not $ok) {
    Write-Host "build: downloading $File"
    for ($try = 1; $try -le 4; $try++) {
      try { Invoke-WebRequest -UseBasicParsing -Uri "$Base/$File" -OutFile $path; break }
      catch { if ($try -eq 4) { throw }; Start-Sleep -Seconds (2 * $try) }
    }
    if ((Get-FileHash $path -Algorithm SHA512).Hash.ToLower() -ne $sums[$File]) {
      Remove-Item $path -Force
      throw "SHA512 mismatch for $File (deleted; run again)"
    }
  }
  Write-Host "build: $File OK (SHA512)"
  return $path
}

New-Item -ItemType Directory -Force -Path $GodotDir, $TplDir | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem

# 1. The editor.
if (-not $Godot) {
  $Godot = Join-Path $GodotDir "Godot_v${Version}_win64_console.exe"
  if (-not (Test-Path $Godot)) {
    $zip = Get-Checked "Godot_v${Version}_win64.exe.zip"
    Expand-Archive -Path $zip -DestinationPath $GodotDir -Force
    Remove-Item $zip -Force
  }
}
if (-not (Test-Path $Godot)) { throw "Godot not found at $Godot" }
$have = (& $Godot --headless --version 2>$null | Select-Object -Last 1)
Write-Host "build: Godot $have ($Godot)"
if ($have -notlike "$($Version -replace '-stable','').stable*") {
  Write-Warning "This project is pinned to $Version; $Godot reports '$have'."
}

# 2. Export templates (only the Windows ones: the full .tpz unpacks to ~1 GB).
if (-not (Test-Path (Join-Path $TplDir "windows_release_x86_64.exe"))) {
  $tpz = Get-Checked "Godot_v${Version}_export_templates.tpz"
  $want = @("version.txt", "windows_release_x86_64.exe", "windows_debug_x86_64.exe",
            "windows_release_x86_64_console.exe", "windows_debug_x86_64_console.exe")
  $archive = [System.IO.Compression.ZipFile]::OpenRead($tpz)
  try {
    foreach ($e in $archive.Entries) {
      if ($e.FullName -like "templates/*" -and $want -contains $e.Name) {
        [System.IO.Compression.ZipFileExtensions]::ExtractToFile($e, (Join-Path $TplDir $e.Name), $true)
      }
    }
  } finally { $archive.Dispose() }
  Remove-Item $tpz -Force
  Write-Host "build: templates in $TplDir"
}

# 3. Import, then export.
New-Item -ItemType Directory -Force -Path (Join-Path $Root "build") | Out-Null
New-Item -ItemType File -Force -Path (Join-Path $Root "build/.gdignore") | Out-Null
Write-Host "build: importing (the first run takes a while)"
& $Godot --headless --path $Root --import 2>&1 | Out-Null

$outDir = Join-Path $Root "build/windows"
if (Test-Path $outDir) { Remove-Item $outDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$out = Join-Path $outDir "Infringe.exe"
$mode = if ($DebugBuild) { "--export-debug" } else { "--export-release" }
Write-Host "build: exporting Windows Desktop ($mode)"
$log = & $Godot --headless --path $Root $mode "Windows Desktop" $out 2>&1
$log | Where-Object { "$_" -match "ERROR|WARNING" } | ForEach-Object { Write-Host "  $_" }
if (-not (Test-Path $out) -or (Get-Item $out).Length -eq 0) {
  $log | ForEach-Object { Write-Host "  $_" }
  throw "build: $out was not produced"
}
$size = "{0:N0} MB" -f ((Get-ChildItem $outDir -Recurse | Measure-Object Length -Sum).Sum / 1MB)
Write-Host "build: $out ($size)"

# 4. Zip, named like tools/build: Infringe-windows-<version>-<git rev>.zip
if (-not $NoZip) {
  $gameVer = "0.0.0"
  $m = Select-String -Path (Join-Path $Root "project.godot") -Pattern '^config/version="(.*)"'
  if ($m) { $gameVer = $m.Matches[0].Groups[1].Value }
  $rev = "nogit"
  try { $r = (& git -C $Root rev-parse --short HEAD 2>$null); if ($LASTEXITCODE -eq 0 -and $r) { $rev = $r.Trim() } } catch {}
  Get-ChildItem (Join-Path $Root "build") -Filter "Infringe-windows-*.zip" | Remove-Item -Force
  $zipOut = Join-Path $Root "build/Infringe-windows-$gameVer-$rev.zip"
  Compress-Archive -Path (Join-Path $outDir "*") -DestinationPath $zipOut -Force
  Write-Host "build: zipped -> $zipOut"
}

# 5. Optionally play it.
if ($Bench) {
  Write-Host "build: running the bench (writes infringe_bench.txt next to the exe)"
  & (Join-Path $outDir "Infringe.console.exe") -- bench
} elseif ($Run) {
  Start-Process -FilePath $out -WorkingDirectory $outDir
}
Write-Host "build: done"
