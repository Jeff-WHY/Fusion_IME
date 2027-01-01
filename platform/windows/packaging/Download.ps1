# Engineering ZIP only. No registration, elevated privileges or network by default.
$ErrorActionPreference = 'Stop'
$env:KEYBOARD_NO_ASPELL = '1'
$tool = Join-Path $PSScriptRoot 'fusion-setup.exe'
if ($args.Count -eq 0) { & $tool dictionaries setup }
else { & $tool dictionaries @args }
exit $LASTEXITCODE
