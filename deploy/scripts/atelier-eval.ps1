<#
.SYNOPSIS
  Pattern CAD - private evaluation install on this Windows computer (SPIKE-004).

.DESCRIPTION
  Builds the images from this checkout with Docker Desktop, starts the
  database, control plane and web UI, and opens http://127.0.0.1:8080/ where
  you can describe a garment, enter measurements and draft a pattern live.

  Evaluation mode: localhost only, development identity, mock assistant
  (no external AI provider), internal prototype drafts that are blocked from
  production. Never use it for real customer data.

  This script never installs software. Docker Desktop must be installed and
  running first.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File deploy\scripts\atelier-eval.ps1
  powershell -ExecutionPolicy Bypass -File deploy\scripts\atelier-eval.ps1 -Action stop
#>
[CmdletBinding()]
param(
  [ValidateSet("start", "stop", "status", "logs", "delete")]
  [string]$Action = "start",
  [int]$Port = 8080,
  [switch]$NoBrowser
)

# "Continue": Windows PowerShell 5.1 turns a native command's redirected stderr
# into errors, which "Stop" would make fatal. Exit codes are checked instead.
$ErrorActionPreference = "Continue"
# ASCII only in this file: Windows PowerShell 5.1 reads BOM-less scripts as ANSI.

$ComposeDir = (Resolve-Path (Join-Path $PSScriptRoot "..\compose")).Path
$EnvFile = Join-Path $ComposeDir ".env"
$SecretsDir = Join-Path $ComposeDir "secrets"
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)

function Say([string]$Message) { Write-Host "[pattern-cad] $Message" }
function Fail([string]$Message) { Write-Host "[pattern-cad] $Message" -ForegroundColor Red; exit 1 }

function Write-PlainFile([string]$Path, [string]$Text) {
  # No BOM, LF line endings: read by docker compose and by Linux containers.
  [System.IO.File]::WriteAllText($Path, $Text.Replace("`r`n", "`n"), $Utf8NoBom)
}

function New-Secret {
  $bytes = New-Object byte[] 36
  $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
  try { $rng.GetBytes($bytes) } finally { $rng.Dispose() }
  return ([Convert]::ToBase64String($bytes) -replace "[^A-Za-z0-9]", "")
}

function Invoke-Compose {
  $composeArgs = @("compose", "--project-directory", $ComposeDir,
    "-f", (Join-Path $ComposeDir "docker-compose.yml"),
    "-f", (Join-Path $ComposeDir "docker-compose.build.yml"),
    "--env-file", $EnvFile) + $args
  & docker @composeArgs
  if ($LASTEXITCODE -ne 0) { Fail "docker compose $($args -join ' ') failed (exit $LASTEXITCODE)" }
}

function Test-Docker {
  if (-not (Get-Command docker -ErrorAction SilentlyContinue)) {
    Fail "Docker is not installed. Install Docker Desktop (https://www.docker.com/products/docker-desktop/), start it, then run this again."
  }
  & docker info *> $null
  if ($LASTEXITCODE -ne 0) {
    Fail "Docker Desktop is not running. Start Docker Desktop, wait until it says 'Engine running', then run this again."
  }
  & docker compose version *> $null
  if ($LASTEXITCODE -ne 0) { Fail "Docker Compose v2 is missing. Update Docker Desktop." }
}

function Initialize-Install {
  if (Test-Path $EnvFile) {
    $existing = Get-Content $EnvFile -Raw
    if ($existing -notmatch "(?m)^PATTERN_API_ENV=evaluation\s*$") {
      Fail "$EnvFile exists and is not an evaluation install. Use deploy/scripts/atelier.sh for that installation."
    }
    Say "Keeping the existing evaluation settings and data."
    return
  }
  Say "First run: writing evaluation settings and generating database passwords."
  $text = Get-Content (Join-Path $ComposeDir ".env.example") -Raw
  $set = @{
    "PATTERN_COMPOSE_PROJECT"      = "pattern-eval"
    "PATTERN_API_ENV"              = "evaluation"
    "PATTERN_API_AUTH_MODE"        = "dev_header"
    "PATTERN_OIDC_JWKS_FILE"       = ""
    "PATTERN_BIND_ADDRESS"         = "127.0.0.1"
    "PATTERN_HTTP_PORT"            = "$Port"
    "PATTERN_AI_MODE"              = "mock"
    "PATTERN_EVALUATION_TENANT_ID" = [guid]::NewGuid().ToString()
    "PATTERN_TENANT_NAME"          = "Evaluation"
  }
  foreach ($key in $set.Keys) {
    $text = [regex]::Replace($text, "(?m)^$key=.*$", "$key=$($set[$key])")
  }
  Write-PlainFile $EnvFile $text
  if (-not (Test-Path $SecretsDir)) { New-Item -ItemType Directory -Path $SecretsDir | Out-Null }
  foreach ($s in @("db_admin_password", "db_api_password")) {
    $p = Join-Path $SecretsDir $s
    if (-not (Test-Path $p)) { Write-PlainFile $p (New-Secret) }
  }
  $jwks = Join-Path $SecretsDir "jwks.json"
  if (-not (Test-Path $jwks)) { Write-PlainFile $jwks "{`"keys`": []}`n" }
}

function Get-InstalledPort {
  if (Test-Path $EnvFile) {
    $m = Select-String -Path $EnvFile -Pattern "^PATTERN_HTTP_PORT=(\d+)" | Select-Object -First 1
    if ($m) { return [int]$m.Matches[0].Groups[1].Value }
  }
  return $Port
}

function Wait-Healthy([int]$HttpPort) {
  $deadline = (Get-Date).AddMinutes(5)
  while ((Get-Date) -lt $deadline) {
    try {
      $r = Invoke-WebRequest -UseBasicParsing -TimeoutSec 3 "http://127.0.0.1:$HttpPort/v1/evaluation/identity"
      if ($r.StatusCode -eq 200) { return }
    } catch { }
    Start-Sleep -Seconds 3
  }
  Invoke-Compose ps
  Fail "The services did not become ready within 5 minutes. See: atelier-eval.ps1 -Action logs"
}

switch ($Action) {
  "start" {
    Test-Docker
    Initialize-Install
    Say "Building and starting (the first build compiles the pattern kernel and can take 10-20 minutes)..."
    Invoke-Compose up -d --build
    $httpPort = Get-InstalledPort
    Wait-Healthy $httpPort
    $url = "http://127.0.0.1:$httpPort/"
    Say "Ready: $url  (evaluation install - not for customer data)"
    if (-not $NoBrowser) { Start-Process $url }
  }
  "stop" {
    Test-Docker
    if (-not (Test-Path $EnvFile)) { Fail "Nothing installed yet." }
    Invoke-Compose down
    Say "Stopped. Your projects are kept; start again with this script."
  }
  "status" {
    Test-Docker
    if (-not (Test-Path $EnvFile)) { Fail "Nothing installed yet." }
    Invoke-Compose ps
  }
  "logs" {
    Test-Docker
    if (-not (Test-Path $EnvFile)) { Fail "Nothing installed yet." }
    Invoke-Compose logs --tail 200 api web migrate
  }
  "delete" {
    Test-Docker
    if (-not (Test-Path $EnvFile)) { Fail "Nothing installed yet." }
    $answer = Read-Host "This deletes the evaluation database, files and passwords. Type DELETE to continue"
    if ($answer -ne "DELETE") { Fail "Not confirmed; nothing deleted." }
    Invoke-Compose down --volumes --remove-orphans
    Remove-Item -Recurse -Force $SecretsDir, $EnvFile
    Say "Evaluation install deleted."
  }
}
