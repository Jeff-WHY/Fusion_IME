# Portable CLI wrapper. The TSF engineering package uses its own wrapper.
$ErrorActionPreference = 'Stop'
$env:KEYBOARD_NO_ASPELL = '1'
$exe = Join-Path $PSScriptRoot 'keyboard.exe'
if (!(Test-Path -LiteralPath $exe)) { $exe = Join-Path $PSScriptRoot 'keyboard' }
if (!$args.Count) { & $exe dictionaries setup }
else { & $exe dictionaries @args }
exit $LASTEXITCODE
