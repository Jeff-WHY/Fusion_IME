# Run from the extracted B2.1 folder or the repository root. PowerShell 5.1+.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$manifest = Join-Path $PSScriptRoot 'research/sources.tsv'
$data = Join-Path $PSScriptRoot 'data'
[void][IO.Directory]::CreateDirectory($data)
$rows = @(Import-Csv -LiteralPath $manifest -Delimiter "`t" -Header Name,SHA,URL)
if ($rows.Count -ne 7) { throw 'Expected seven pinned files' }
foreach ($row in $rows) {
    if ($row.Name -cnotmatch '^[a-zA-Z0-9_+-][a-zA-Z0-9_+.\-]*$' -or
        $row.SHA -cnotmatch '^[a-f0-9]{64}$' -or
        $row.URL -cnotmatch '^https://raw\.githubusercontent\.com/[^/]+/[^/]+/[a-f0-9]{40}/') {
        throw 'Invalid manifest entry'
    }
    $file = Join-Path $data $row.Name
    $temp = "$file.$PID.part"
    try {
        $source = $file
        if (!(Test-Path -LiteralPath $file)) {
            $source = $temp
            Write-Host "Downloading $($row.Name)"
            for ($attempt = 1; $attempt -le 4; $attempt++) {
                try {
                    Invoke-WebRequest -UseBasicParsing -Uri $row.URL -OutFile $temp -TimeoutSec 90
                    break
                } catch {
                    if ($attempt -eq 4 -or $_.Exception.Response.StatusCode -eq 404) { throw }
                    Start-Sleep -Seconds (2 * $attempt)
                }
            }
        }
        # Avoid module-dependent Get-FileHash in nested Windows PowerShell sessions.
        $hasher = [Security.Cryptography.SHA256]::Create()
        try {
            $hash = [BitConverter]::ToString($hasher.ComputeHash([IO.File]::ReadAllBytes($source))).Replace('-', '')
        } finally { $hasher.Dispose() }
        if ($hash -ne $row.SHA) {
            throw "SHA-256 mismatch: $file. Move any incorrect file aside and retry."
        }
        if ($source -eq $temp) { [IO.File]::Move($temp, $file) }
        Write-Host "OK: $($row.Name)"
    } finally {
        if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp }
    }
}
