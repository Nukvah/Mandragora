<#
.SYNOPSIS
    Builds Mandragora on Windows.
.DESCRIPTION
    Builds the mandragora app (debug by default). Extra arguments are passed to cargo.
.EXAMPLE
    .\build.ps1              # debug build
.EXAMPLE
    .\build.ps1 -Release     # optimized build
.EXAMPLE
    .\build.ps1 -Test        # build and run the tests
#>
[CmdletBinding()]
param(
    # Build with the release profile (optimized).
    [switch]$Release,
    # Run the whole workspace's tests instead of only building the app.
    [switch]$Test,
    # Anything else is passed to cargo as is.
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$CargoArgs
)

$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "cargo was not found. Install Rust from https://rustup.rs (MSVC toolchain), then open a new terminal."
    exit 1
}

if ($Test) {
    $cmd = @('test', '--workspace')
} else {
    $cmd = @('build', '-p', 'mandragora')
}
if ($Release) { $cmd += '--release' }
if ($CargoArgs) { $cmd += $CargoArgs }

Write-Host "> cargo $($cmd -join ' ')" -ForegroundColor Cyan
& cargo @cmd
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

if (-not $Test) {
    $profileDir = if ($Release) { 'release' } else { 'debug' }
    $exe = Join-Path $PSScriptRoot "target\$profileDir\mandragora.exe"
    Write-Host "Built $exe" -ForegroundColor Green
}
