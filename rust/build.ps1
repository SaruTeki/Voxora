# Build wrapper for the Voxora Rust/Tauri prototype on Windows with the GNU toolchain.
# It prepares a tools folder from the local w64devkit install (binutils, ninja,
# ccache and small Rust launchers for gcc, g++ and cmake), then runs cargo in rust/.
param([Parameter(ValueFromRemainingArguments = $true)][string[]]$CargoArgs)
$ErrorActionPreference = 'Stop'
$tools = Join-Path $env:LOCALAPPDATA 'Programs\rust-gnu-tools\bin'
$devkit = Join-Path $env:LOCALAPPDATA 'Programs\w64devkit\w64devkit\bin'
$cargo = Join-Path $env:USERPROFILE '.cargo\bin'

if (-not (Test-Path (Join-Path $devkit 'windres.exe'))) {
    throw "w64devkit introuvable dans $devkit. Installez w64devkit 2.x a cet endroit."
}
New-Item -ItemType Directory -Force -Path $tools | Out-Null
foreach ($name in @('dlltool.exe', 'windres.exe', 'as.exe', 'ar.exe', 'ninja.exe', 'ccache.exe')) {
    $target = Join-Path $tools $name
    if (-not (Test-Path $target)) {
        Copy-Item (Join-Path $devkit $name) $target
    }
}

$env:PATH = "$cargo;$tools;$env:PATH"

function New-Launcher([string]$name, [string]$source) {
    $target = Join-Path $tools $name
    if (Test-Path $target) { return }
    $rs = Join-Path $env:TEMP ("voxora-" + [guid]::NewGuid().ToString('N') + ".rs")
    try {
        Set-Content -Path $rs -Value $source -Encoding Ascii
        Push-Location $PSScriptRoot
        try {
            & rustc -O $rs -o $target
            if ($LASTEXITCODE -ne 0) { throw "rustc a echoue (code $LASTEXITCODE) pour $name." }
        } finally {
            Pop-Location
        }
    } finally {
        Remove-Item -Force -ErrorAction SilentlyContinue $rs
    }
}

# gcc/g++: skip the MSVC-only /utf-8 flag that CMake adds for whisper.cpp.
foreach ($compiler in @('gcc', 'g++')) {
    $source = @"
use std::process::Command;
fn main() {
    let real = format!(r"{}\Programs\w64devkit\w64devkit\bin\$compiler.exe", std::env::var("LOCALAPPDATA").unwrap_or_default());
    let args: Vec<_> = std::env::args_os().skip(1).filter(|a| a.to_str().map(|s| !s.eq_ignore_ascii_case("/utf-8")).unwrap_or(true)).collect();
    let status = Command::new(real).args(args).status();
    match status {
        Ok(s) => std::process::exit(s.code().unwrap_or(1)),
        Err(e) => { eprintln!("$compiler wrapper: {e}"); std::process::exit(1); }
    }
}
"@
    New-Launcher "$compiler.exe" $source
}

# cmake: use Ninja and keep the local tools folder in PATH even when cargo is
# started from an IDE without this wrapper's environment.
$cmakeSource = @'
use std::process::Command;
fn main() {
    let devkit = format!(r"{}\Programs\w64devkit\w64devkit\bin", std::env::var("LOCALAPPDATA").unwrap_or_default());
    let real = format!(r"{}\cmake.exe", devkit);
    let mut paths: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() { paths.push(dir.to_path_buf()); }
    }
    paths.push(std::path::PathBuf::from(&devkit));
    if let Some(existing) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&existing));
    }
    if let Ok(joined) = std::env::join_paths(paths) { std::env::set_var("PATH", joined); }
    if std::env::var_os("CMAKE_GENERATOR").is_none() { std::env::set_var("CMAKE_GENERATOR", "Ninja"); }
    let status = Command::new(real).args(std::env::args_os().skip(1)).status();
    match status {
        Ok(s) => std::process::exit(s.code().unwrap_or(1)),
        Err(e) => { eprintln!("cmake wrapper: {e}"); std::process::exit(1); }
    }
}
'@
New-Launcher 'cmake.exe' $cmakeSource

if (-not $env:CMAKE_GENERATOR) { $env:CMAKE_GENERATOR = 'Ninja' }
$env:PATH = "$cargo;$tools;$env:PATH"
if (-not $CargoArgs -or $CargoArgs.Count -eq 0) { $CargoArgs = @('build') }
Push-Location $PSScriptRoot
try {
    & cargo @CargoArgs
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
