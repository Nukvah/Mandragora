<#
.SYNOPSIS
    Builds (if needed) and runs Mandragora on Windows.
.DESCRIPTION
    Runs the mandragora app with cargo, in debug by default.
    Arguments after -- are passed to the app itself.
.EXAMPLE
    .\run.ps1                # debug build
.EXAMPLE
    .\run.ps1 -Release       # optimized build, what you want for real use
#>
[CmdletBinding()]
param(
    # Run the release (optimized) build.
    [switch]$Release,
    # Anything else is passed to cargo run as is, e.g. -- <app arguments>.
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$CargoArgs
)

$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "cargo was not found. Install Rust from https://rustup.rs (MSVC toolchain), then open a new terminal."
    exit 1
}

# Full backtraces make a crash report useful.
if (-not $env:RUST_BACKTRACE) { $env:RUST_BACKTRACE = '1' }

$cmd = @('run', '-p', 'mandragora')
if ($Release) { $cmd += '--release' }
if ($CargoArgs) { $cmd += $CargoArgs }

Write-Host "> cargo $($cmd -join ' ')" -ForegroundColor Cyan
& cargo @cmd
exit $LASTEXITCODE
