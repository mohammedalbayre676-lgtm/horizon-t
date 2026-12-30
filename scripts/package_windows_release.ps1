param(
    [string]$RepoRoot = (Split-Path -Parent $PSScriptRoot),
    [string]$ExePath = '',
    [string]$OutputZip = '',
    [string]$TimestampUtc = '2026-11-26T00:00:00Z'
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

if (-not $ExePath) {
    $ExePath = Join-Path $RepoRoot 'target\release\terraria_rust.exe'
}
if (-not $OutputZip) {
    $OutputZip = Join-Path $RepoRoot 'target\verification\horizon-t-v1.4.5.0-windows-x86_64.zip'
}

$inputs = @(
    @{ Entry = 'LICENSE';                Source = (Join-Path $RepoRoot 'LICENSE') },
    @{ Entry = 'README.txt';             Source = (Join-Path $RepoRoot 'packaging\windows\README.txt') },
    @{ Entry = 'THIRD_PARTY_NOTICES.md'; Source = (Join-Path $RepoRoot 'THIRD_PARTY_NOTICES.md') },
    @{ Entry = 'terraria_rust.exe';      Source = $ExePath }
)

foreach ($item in $inputs) {
    if (-not (Test-Path -LiteralPath $item.Source -PathType Leaf)) {
        throw "Missing required package input: $($item.Source)"
    }
}

$fixedTime = [DateTimeOffset]::Parse($TimestampUtc, [System.Globalization.CultureInfo]::InvariantCulture)

$stageDir = Join-Path ([System.IO.Path]::GetTempPath()) ("horizon_t_pkg_stage_" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

try {
    foreach ($item in $inputs) {
        $dst = Join-Path $stageDir $item.Entry
        Copy-Item -LiteralPath $item.Source -Destination $dst -Force
        [System.IO.File]::SetLastWriteTimeUtc($dst, $fixedTime.UtcDateTime)
    }

    $outDir = Split-Path -Parent $OutputZip
    if ($outDir) {
        New-Item -ItemType Directory -Force -Path $outDir | Out-Null
    }
    if (Test-Path -LiteralPath $OutputZip) {
        Remove-Item -LiteralPath $OutputZip -Force
    }

    $sortedInputs = $inputs | Sort-Object { $_.Entry } -CaseSensitive
    $fs = [System.IO.File]::Open($OutputZip, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write, [System.IO.FileShare]::None)
    try {
        $zip = New-Object System.IO.Compression.ZipArchive($fs, [System.IO.Compression.ZipArchiveMode]::Create, $false)
        try {
            foreach ($item in $sortedInputs) {
                $stagedFile = Join-Path $stageDir $item.Entry
                $entry = $zip.CreateEntry($item.Entry, [System.IO.Compression.CompressionLevel]::Optimal)
                $entry.LastWriteTime = $fixedTime
                $entry.ExternalAttributes = 0
                $inStream = [System.IO.File]::OpenRead($stagedFile)
                try {
                    $outStream = $entry.Open()
                    try {
                        $inStream.CopyTo($outStream)
                    } finally {
                        $outStream.Dispose()
                    }
                } finally {
                    $inStream.Dispose()
                }
            }
        } finally {
            $zip.Dispose()
        }
    } finally {
        $fs.Dispose()
    }
} finally {
    if (Test-Path -LiteralPath $stageDir) {
        Remove-Item -LiteralPath $stageDir -Recurse -Force
    }
}

$exeHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $ExePath).Hash
$zipHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $OutputZip).Hash

$verifyArchive = [System.IO.Compression.ZipFile]::OpenRead($OutputZip)
try {
    $entryExe = $verifyArchive.GetEntry('terraria_rust.exe')
    if (-not $entryExe) { throw 'Packaged ZIP is missing terraria_rust.exe' }
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $es = $entryExe.Open()
        try {
            $zipExeHash = ([System.BitConverter]::ToString($sha.ComputeHash($es))).Replace('-', '')
        } finally {
            $es.Dispose()
        }
    } finally {
        $sha.Dispose()
    }
    $entryNames = ($verifyArchive.Entries | ForEach-Object { $_.FullName }) -join ','
} finally {
    $verifyArchive.Dispose()
}

if ($exeHash -ne $zipExeHash) {
    throw "EXE hash mismatch between source ($exeHash) and ZIP entry ($zipExeHash)"
}

Write-Output "PACKAGE_ZIP=$OutputZip"
Write-Output "TIMESTAMP_UTC=$TimestampUtc"
Write-Output "ENTRIES=$entryNames"
Write-Output "EXE_SHA256=$exeHash"
Write-Output "ZIP_ENTRY_EXE_SHA256=$zipExeHash"
Write-Output "ZIP_SHA256=$zipHash"
