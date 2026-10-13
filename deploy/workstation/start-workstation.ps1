<#
.SYNOPSIS
  Pattern CAD - workstation mode on this Windows computer, no Docker (SPIKE-005).

.DESCRIPTION
  Runs the prompt-to-pattern flow with the Python already on this computer:
  describe a garment, check the values, draft the pattern with the kernel.
  First run creates a private Python environment in .workstation\venv and
  installs four packages from PyPI (fastapi, uvicorn, pydantic, jsonschema).

  Needs, next to this checkout: .workstation\bin\pattern-kernel.exe and
  .workstation\web\index.html (built by tools/workstation/package.sh).
  Project names are kept in %LOCALAPPDATA%\PatternCAD\workstation.

  This computer only (127.0.0.1), no accounts, internal prototype drafts that
  are blocked from production. Not for customer data.
#>
[CmdletBinding()]
param([int]$Port = 8080, [switch]$NoBrowser)

# ASCII only: Windows PowerShell 5.1 reads BOM-less scripts as ANSI.
$ErrorActionPreference = "Continue"
$Root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$Ws = Join-Path $Root ".workstation"
$Kernel = Join-Path $Ws "bin\pattern-kernel.exe"
$Web = Join-Path $Ws "web"
$Venv = Join-Path $Ws "venv"
$Py = Join-Path $Venv "Scripts\python.exe"
$Req = Join-Path $PSScriptRoot "requirements.txt"
$Data = Join-Path $env:LOCALAPPDATA "PatternCAD\workstation"

# Progress and errors also go to .workstation\launcher.log (no measurements are ever logged).
New-Item -ItemType Directory -Force -Path $Ws | Out-Null
$Log = Join-Path $Ws "launcher.log"
Set-Content -Path $Log -Value "start $(Get-Date -Format s)" -Encoding ascii
function Say([string]$m) { Write-Host "[pattern-cad] $m"; Add-Content -Path $Log -Value $m -Encoding ascii }
function Fail([string]$m) { Write-Host "[pattern-cad] $m" -ForegroundColor Red; Add-Content -Path $Log -Value "ERROR: $m" -Encoding ascii; exit 1 }

if (-not (Test-Path $Kernel)) { Fail "Pattern kernel missing: $Kernel" }
if (-not (Test-Path (Join-Path $Web "index.html"))) { Fail "Web app missing: $Web\index.html" }

function Test-Python([string]$Exe, [string[]]$Pre) {
  try {
    $v = & $Exe @Pre -c "import sys; print('%d.%d' % sys.version_info[:2])" 2>$null | Select-Object -Last 1
  } catch { return $false }
  if ($LASTEXITCODE -ne 0 -or -not $v) { return $false }
  try { return ([version]("$v".Trim()) -ge [version]"3.12") } catch { return $false }
}

function Find-Python {
  # 1) Standard install folders (python.org installer and the Python install manager).
  $roots = @(
    (Join-Path $env:LOCALAPPDATA "Programs\Python"),
    (Join-Path $env:LOCALAPPDATA "Python"),
    $env:ProgramFiles
  )
  foreach ($r in $roots) {
    if (-not $r -or -not (Test-Path $r)) { continue }
    $found = Get-ChildItem -Path $r -Directory -ErrorAction SilentlyContinue |
      Where-Object { $_.Name -match "^(Python|pythoncore-)3\.?1[2-9]" } |
      Sort-Object Name -Descending
    foreach ($d in $found) {
      $exe = Join-Path $d.FullName "python.exe"
      if ((Test-Path $exe) -and (Test-Python $exe @())) { return @{ Exe = $exe; Pre = @() } }
    }
  }
  # 2) Microsoft Store Python (versioned app aliases).
  foreach ($n in @("python3.13.exe", "python3.12.exe")) {
    $exe = Join-Path $env:LOCALAPPDATA "Microsoft\WindowsApps\$n"
    if ((Test-Path $exe) -and (Test-Python $exe @())) { return @{ Exe = $exe; Pre = @() } }
  }
  # 3) Commands on PATH (the py launcher first). MSYS2/Cygwin Pythons are skipped:
  #    the packages have no wheels for them.
  foreach ($c in @(@("py", "-3.13"), @("py", "-3.12"), @("python3.13"), @("python3.12"), @("python"), @("python3"))) {
    $cmd = Get-Command $c[0] -ErrorAction SilentlyContinue
    if (-not $cmd -or $cmd.Source -match "msys|cygwin|mingw") { continue }
    $pre = @(); if ($c.Length -gt 1) { $pre = @($c[1..($c.Length - 1)]) }
    if (Test-Python $c[0] $pre) { return @{ Exe = $c[0]; Pre = $pre } }
  }
  return $null
}

if (-not (Test-Path $Py)) {
  $base = Find-Python
  if ($null -eq $base) {
    Say "Looked in: $env:LOCALAPPDATA\Programs\Python, $env:LOCALAPPDATA\Python, $env:ProgramFiles, Microsoft Store Python and PATH"
    Fail "Python 3.12 or newer was not found. Install it from python.org (tick 'Add to PATH')." }
  Say "First run: creating a private Python environment (one time)..."
  Say "Using Python: $($base.Exe) $($base.Pre -join ' ')"
  $pre = $base.Pre
  & $base.Exe @pre -m venv $Venv
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path $Py)) { Fail "Could not create $Venv" }
}

$stamp = Join-Path $Venv "requirements.sha256"
$want = (Get-FileHash $Req -Algorithm SHA256).Hash
$have = ""; if (Test-Path $stamp) { $have = (Get-Content $stamp -Raw).Trim() }
if ($have -ne $want) {
  Say "Installing packages (fastapi, uvicorn, pydantic, jsonschema)..."
  & $Py -m pip install --disable-pip-version-check -q -r $Req 2>&1 | ForEach-Object { "$_" } | Add-Content -Path $Log -Encoding ascii
  if ($LASTEXITCODE -ne 0) { Fail "Package install failed (is the internet reachable?)" }
  Set-Content -Path $stamp -Value $want -Encoding ascii
}

$env:PYTHONPATH = "$Root\services\api\src;$Root\services\ai-orchestrator\src"
$env:PYTHONUTF8 = "1"
Say "Starting on http://127.0.0.1:$Port/  - keep this window open; close it to stop."
$args2 = @("-m", "pattern_api.workstation", "--kernel", $Kernel, "--drafts", (Join-Path $Root "fixtures\drafts"),
           "--web", $Web, "--data", $Data, "--port", "$Port")
if (-not $NoBrowser) { $args2 += "--open" }
& $Py @args2
if ($LASTEXITCODE -ne 0) { Fail "The server stopped with an error (is port $Port already in use? try -Port 8081)." }
