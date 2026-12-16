#requires -Version 5.1
[CmdletBinding()]
param(
    [string]$Version = 'latest'
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

# Idioma de los mensajes: JAMMM_LANG, luego LC_ALL, LC_MESSAGES y LANG, y por último el
# idioma de Windows. / Message language: JAMMM_LANG, then LC_ALL, LC_MESSAGES and LANG,
# and finally the Windows language. English when none applies.
function Get-Lang {
    if ($env:JAMMM_LANG -match '^(?i)(es|en)([_.@-].*)?$') { return $Matches[1].ToLower() }
    foreach ($name in 'LC_ALL', 'LC_MESSAGES', 'LANG') {
        $value = [Environment]::GetEnvironmentVariable($name)
        if ($value) {
            if ($value -match '^(?i)es([_.@-].*)?$') { return 'es' } else { return 'en' }
        }
    }
    if ([Globalization.CultureInfo]::CurrentCulture.TwoLetterISOLanguageName -eq 'es') { return 'es' }
    return 'en'
}
$lang = Get-Lang
function Say([string]$es, [string]$en) { if ($lang -eq 'es') { return $es } else { return $en } }

if ($env:OS -ne 'Windows_NT' -or
    ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64' -and $env:PROCESSOR_ARCHITEW6432 -ne 'AMD64')) {
    throw (Say 'JammmOptimizer requiere Windows x64.' 'JammmOptimizer requires Windows x64.')
}
if ($Version -ne 'latest' -and $Version -notmatch '^v?[0-9]+\.[0-9]+\.[0-9]+$') {
    throw (Say 'Versión inválida. Usa latest o una etiqueta como v1.6.0.' 'Invalid version. Use latest or a tag such as v1.6.0.')
}

$destination = Join-Path $env:LOCALAPPDATA 'Programs\JammmOptimizer'
$source = $PSScriptRoot
$temporary = $null
$files = @('jammm.exe','jammmoptimizer.exe','imgopt.exe','libvips-42.dll',
    'libvips-LICENSES.md','libvips-versions.json','libvips-LICENSE.txt',
    'JammmOptimizer-minimalista.svg','README.md','README.en.md','AGENTS.md','AGENTS.en.md','LICENSE','THIRD_PARTY_NOTICES.md',
    'docs\agentes.md','docs\agents.en.md','docs\motor-rust.md','docs\engine.en.md',
    'skills\jammmoptimizer\SKILL.md','skills\jammmoptimizer\SKILL.en.md','skills\jammmoptimizer\agents\openai.yaml')

# Historical packages predate the translated documentation and bundled logo.
function Get-BundleFiles([string]$directory) {
    $bundleVersion = if ($Version -eq 'latest') { Get-BundleVersion $directory } else { $Version.TrimStart('v') }
    if (-not $bundleVersion) { return }
    foreach ($file in $files) {
        if ([version]$bundleVersion -lt [version]'1.6.0' -and $file -like '*.en.md') { continue }
        if ([version]$bundleVersion -lt [version]'1.6.1' -and $file -like '*.svg') { continue }
        $file
    }
}

function Test-Bundle([string]$directory) {
    foreach ($file in $files) {
        if ($file -like '*.en.md' -or $file -like '*.svg') { continue }
        if (-not (Test-Path -LiteralPath (Join-Path $directory $file) -PathType Leaf)) { return $false }
    }
    $required = @(Get-BundleFiles $directory)
    if (-not $required.Count) { return $false }
    foreach ($file in $required) {
        if (-not (Test-Path -LiteralPath (Join-Path $directory $file) -PathType Leaf)) {
            return $false
        }
    }
    return $true
}

function Expand-VerifiedArchive([string]$archive, [string]$target) {
    $checksum = "$archive.sha256"
    if (-not (Test-Path -LiteralPath $checksum -PathType Leaf)) {
        throw (Say "Falta la huella SHA-256 de $archive. Descarga también $checksum." "The SHA-256 checksum of $archive is missing. Download $checksum as well.")
    }
    $expected = (Get-Content -LiteralPath $checksum -Raw).Trim()
    $actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
    if ($actual -ine $expected) {
        throw (Say 'El archivo de Windows no coincide con su huella SHA-256.' 'The Windows package does not match its SHA-256 checksum.')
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
    $shown = if ($found) { $found } else { Say 'desconocida' 'unknown' }
    Write-Warning (Say "$label es de la versión $shown y pediste $wanted. Se descargará la release solicitada." "$label is version $shown and you asked for $wanted. The requested release will be downloaded.")
    return $false
}

try {
    $temporary = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
    [IO.Directory]::CreateDirectory($temporary) | Out-Null
    $use = $null
    if ((Test-Bundle $source) -and (Test-VersionMatch $source (Say 'La carpeta actual' 'The current folder'))) {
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
            if (Test-VersionMatch $local (Say "El paquete $archive" "The package $archive")) { $use = $local }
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
        if ($Version -ne 'latest' -and (Get-BundleVersion $downloaded) -ne $Version.TrimStart('v')) {
            throw (Say 'La versión descargada no coincide.' 'Downloaded version mismatch.')
        }
        $use = $downloaded
    }
    $source = $use
    if (-not (Test-Bundle $source)) {
        throw (Say 'Falta algún archivo del paquete. Descarga la release completa de JammmOptimizer para Windows x64.' 'A file is missing from the package. Download the complete JammmOptimizer release for Windows x64.')
    }
    if (Test-Path -LiteralPath $destination) {
        if ((Get-Item -LiteralPath $destination).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw (Say "El destino es un enlace. Revisa $destination" "The destination is a link. Check $destination")
        }
    }
    $installFiles = @(Get-BundleFiles $source)
    if (-not $installFiles.Count) { throw (Say 'No se pudo identificar la versión del paquete.' 'Could not identify the package version.') }
    foreach ($file in $installFiles) {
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
    Write-Host (Say "JammmOptimizer instalado en $destination" "JammmOptimizer installed in $destination")
    Write-Host (Say 'Entra en la carpeta de fotos y ejecuta jammm webp -q 75 --sizes 480,800' 'Go to your photos folder and run jammm webp -q 75 --sizes 480,800')
} finally {
    if ($null -ne $temporary -and (Test-Path -LiteralPath $temporary)) {
        Remove-Item -LiteralPath $temporary -Recurse -Force
    }
}
