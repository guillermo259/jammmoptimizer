#requires -Version 5.1
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

if ($env:OS -ne 'Windows_NT' -or
    ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64' -and $env:PROCESSOR_ARCHITEW6432 -ne 'AMD64')) {
    throw 'JammmOptimizer requiere Windows x64.'
}

$destination = Join-Path $env:LOCALAPPDATA 'Programs\JammmOptimizer'
$archive = Join-Path $PSScriptRoot 'packages\JammmOptimizer-windows-x64.zip'
$source = $PSScriptRoot
$temporary = $null
$files = @('jammm.exe','jammmoptimizer.exe','imgopt.exe','libvips-42.dll',
    'libvips-LICENSES.md','libvips-versions.json','libvips-LICENSE.txt',
    'README.md','AGENTS.md','LICENSE','docs\agentes.md','docs\motor-rust.md',
    'skills\jammmoptimizer\SKILL.md','skills\jammmoptimizer\agents\openai.yaml')
try {
    if (Test-Path -LiteralPath $archive -PathType Leaf) {
        $expected = (Get-Content -LiteralPath "$archive.sha256" -Raw).Trim()
        if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $expected) {
            throw 'El archivo de Windows no coincide con su huella SHA-256.'
        }
        $temporary = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
        Expand-Archive -LiteralPath $archive -DestinationPath $temporary
        $source = $temporary
    }
    foreach ($file in $files) {
        if (-not (Test-Path -LiteralPath (Join-Path $source $file) -PathType Leaf)) {
            throw "Falta $file. Descarga el paquete completo de JammmOptimizer para Windows x64."
        }
    }
    if (Test-Path -LiteralPath $destination) {
        if ((Get-Item -LiteralPath $destination).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "El destino es un enlace. Revisa $destination"
        }
    }
    foreach ($file in $files) {
        $target = Join-Path $destination $file
        [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target)) | Out-Null
        Copy-Item -LiteralPath (Join-Path $source $file) -Destination $target -Force
    }
    $userPath = [Environment]::GetEnvironmentVariable('Path','User')
    if (($userPath -split ';') -notcontains $destination) {
        $entries = @($userPath, $destination) | Where-Object { $_ }
        [Environment]::SetEnvironmentVariable('Path',($entries -join ';'),'User')
    }
    if (($env:Path -split ';') -notcontains $destination) {
        $env:Path = "$destination;$env:Path"
    }
    Write-Host "JammmOptimizer instalado en $destination"
    Write-Host 'Entra en la carpeta de fotos y ejecuta jammm webp -q 75 --sizes 480,800'
} finally {
    if ($null -ne $temporary -and (Test-Path -LiteralPath $temporary)) {
        Remove-Item -LiteralPath $temporary -Recurse -Force
    }
}
