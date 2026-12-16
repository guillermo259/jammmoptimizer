#requires -Version 5.1
[CmdletBinding()]
param(
    [string]$Version = 'latest'
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

if ($env:OS -ne 'Windows_NT' -or
    ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64' -and $env:PROCESSOR_ARCHITEW6432 -ne 'AMD64')) {
    throw 'JammmOptimizer requiere Windows x64.'
}
if ($Version -ne 'latest' -and $Version -notmatch '^v?[0-9A-Za-z._-]+$') {
    throw 'Versión inválida. Usa latest o una etiqueta como v1.3.1.'
}

$destination = Join-Path $env:LOCALAPPDATA 'Programs\JammmOptimizer'
$source = $PSScriptRoot
$temporary = $null
$files = @('jammm.exe','jammmoptimizer.exe','imgopt.exe','libvips-42.dll',
    'libvips-LICENSES.md','libvips-versions.json','libvips-LICENSE.txt',
    'README.md','AGENTS.md','LICENSE','THIRD_PARTY_NOTICES.md','docs\agentes.md','docs\motor-rust.md',
    'skills\jammmoptimizer\SKILL.md','skills\jammmoptimizer\agents\openai.yaml')

function Test-Bundle([string]$directory) {
    foreach ($file in $files) {
        if (-not (Test-Path -LiteralPath (Join-Path $directory $file) -PathType Leaf)) {
            return $false
        }
    }
    return $true
}

function Expand-VerifiedArchive([string]$archive, [string]$target) {
    $checksum = "$archive.sha256"
    if (-not (Test-Path -LiteralPath $checksum -PathType Leaf)) {
        throw "Falta la huella SHA-256 de $archive. Descarga también $checksum."
    }
    $expected = (Get-Content -LiteralPath $checksum -Raw).Trim()
    $actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
    if ($actual -ine $expected) {
        throw 'El archivo de Windows no coincide con su huella SHA-256.'
    }
    Expand-Archive -LiteralPath $archive -DestinationPath $target
}

# Versión del jammm.exe de un paquete, por ejemplo 1.3.1. Devuelve $null si no se puede leer.
function Get-BundleVersion([string]$directory) {
    $exe = Join-Path $directory 'jammm.exe'
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { return $null }
    try {
        $line = (& $exe --version 2>$null | Select-Object -First 1)
    } catch {
        return $null
    }
    if ("$line" -match '(\d+\.\d+\.\d+)\s*$') { return $Matches[1] }
    return $null
}

# Con latest se acepta cualquier paquete local. Con una versión explícita debe coincidir.
function Test-VersionMatch([string]$directory, [string]$label) {
    if ($Version -eq 'latest') { return $true }
    $wanted = $Version.TrimStart('v')
    $found = Get-BundleVersion $directory
    if ($found -eq $wanted) { return $true }
    $shown = if ($found) { $found } else { 'desconocida' }
    Write-Warning "$label es de la versión $shown y pediste $wanted. Se descargará la release solicitada."
    return $false
}

try {
    $temporary = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
    [IO.Directory]::CreateDirectory($temporary) | Out-Null
    $use = $null
    if ((Test-Bundle $source) -and (Test-VersionMatch $source 'La carpeta actual')) {
        $use = $source
    }
    if (-not $use) {
        $archive = @(
            (Join-Path $PSScriptRoot 'packages\JammmOptimizer-windows-x64.zip'),
            (Join-Path $PSScriptRoot 'JammmOptimizer-windows-x64.zip')
        ) | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
        if ($archive) {
            $local = Join-Path $temporary 'local'
            Expand-VerifiedArchive $archive $local
            if (Test-VersionMatch $local "El paquete $archive") { $use = $local }
        }
    }
    if (-not $use) {
        [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
        $base = if ($Version -eq 'latest') {
            'https://github.com/guillermo259/jammmoptimizer/releases/latest/download'
        } else {
            "https://github.com/guillermo259/jammmoptimizer/releases/download/$Version"
        }
        $archive = Join-Path $temporary 'JammmOptimizer-windows-x64.zip'
        Invoke-WebRequest -UseBasicParsing -Uri "$base/JammmOptimizer-windows-x64.zip" -OutFile $archive
        Invoke-WebRequest -UseBasicParsing -Uri "$base/JammmOptimizer-windows-x64.zip.sha256" -OutFile "$archive.sha256"
        $downloaded = Join-Path $temporary 'download'
        Expand-VerifiedArchive $archive $downloaded
        $use = $downloaded
    }
    $source = $use
    if (-not (Test-Bundle $source)) {
        throw 'Falta algún archivo del paquete. Descarga la release completa de JammmOptimizer para Windows x64.'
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
