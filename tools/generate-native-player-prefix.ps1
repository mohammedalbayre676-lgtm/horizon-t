# Generates an original synthetic v315 prefix fixture with .NET, not a retail save.
# No personal game files or game assets are read. The opaque tail is deliberately fake.
$ErrorActionPreference = 'Stop'
$stream = [IO.MemoryStream]::new()
$writer = [IO.BinaryWriter]::new($stream)
$cipher = $null
try {
    $writer.Write([int]315)
    $writer.Write([Text.Encoding]::ASCII.GetBytes('relogic'))
    $writer.Write([byte]3)
    $writer.Write([uint32]7)
    $writer.Write(([uint64]1 -shl 40))
    $writer.Write([string]'Fixture315')
    $writer.Write([byte]0)
    $writer.Write([long]120000000)
    $writer.Write([int]17)
    $writer.Write([byte[]]@(2, 5, 0x55, 0xaa, 4, 3)) # Dye, team, visibility, misc, skin.
    foreach ($value in @(100, 100, 20, 20)) { $writer.Write([int]$value) }
    $writer.Write([byte[]]@(1, 0, 1, 1, 0, 1, 0, 1, 0, 1, 1))
    foreach ($value in @(19, 2, 3)) { $writer.Write([int]$value) }
    $writer.Write([byte[]](1..21))
    for ($slot=0; $slot -lt 30; $slot++) {
        $id = switch ($slot) { 0 {89} 9 {54} 10 {237} 13 {53} 20 {1007} default {0} }
        $writer.Write([int]$id)
        $writer.Write([byte]0)
    }
    for ($slot=0; $slot -lt 58; $slot++) {
        $record = switch ($slot) {
            0 { @(3507, 1, 44, 1) }
            1 { @(3509, 1, 0, 0) }
            2 { @(3506, 1, 0, 0) }
            49 { @(2, 9999, 0, 0) }
            50 { @(71, 99, 0, 1) }
            54 { @(40, 42, 0, 0) }
            default { @(0, 0, 0, 0) }
        }
        $writer.Write([int]$record[0]); $writer.Write([int]$record[1])
        $writer.Write([byte]$record[2]); $writer.Write([byte]$record[3])
    }
    $writer.Write([Text.Encoding]::ASCII.GetBytes('OPAQUE-FIXTURE-NOT-A-COMPLETE-SAVE'))
    $writer.Flush()
    $plain = $stream.ToArray()
    $aes = [Security.Cryptography.Aes]::Create()
    try {
        $aes.Key = [Text.Encoding]::Unicode.GetBytes('h3y_gUyZ')
        $aes.IV = $aes.Key
        $aes.Mode = 'CBC'; $aes.Padding = 'PKCS7'
        $cipher = $aes.CreateEncryptor().TransformFinalBlock($plain, 0, $plain.Length)
    } finally { $aes.Dispose() }
} finally { $writer.Dispose(); $stream.Dispose() }
$destination = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../crates/player/tests/fixtures/native-v315-prefix.hex'))
[IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($destination)) | Out-Null
[IO.File]::WriteAllText($destination, [Convert]::ToHexString($cipher) + [Environment]::NewLine, [Text.Encoding]::ASCII)
Write-Output "Generated synthetic encrypted prefix: $destination"
