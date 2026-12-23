# Builds the release exe and installer into target\.
# Usage: powershell -ExecutionPolicy Bypass -File installer\build.ps1
#
# rustc embeds source paths (C:\Users\<name>\.cargo\...) in the exe. They are remapped
# here so the Windows user name is not published; plain `cargo build` does not do this.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = [regex]::Match((Get-Content -Raw "$root\Cargo.toml"), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $version) { throw 'No version found in Cargo.toml.' }

$makensis = (Get-Command makensis -ErrorAction SilentlyContinue).Source
if (-not $makensis) {
    $makensis = @("${env:ProgramFiles(x86)}\NSIS\makensis.exe", "$env:LOCALAPPDATA\tauri\NSIS\makensis.exe") |
        Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $makensis) { throw 'makensis (NSIS 3) not found.' }

$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
try {
    $env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=C:\build"
    cargo build --release --manifest-path "$root\Cargo.toml" --target-dir "$root\target"
    if ($LASTEXITCODE) { throw "cargo build failed ($LASTEXITCODE)." }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
}

# Stop if the profile path still got in some other way (e.g. from a build script).
$exe = "$root\target\release\brightness-tray.exe"
$bytes = [IO.File]::ReadAllBytes($exe)
foreach ($encoding in [Text.Encoding]::GetEncoding(28591), [Text.Encoding]::Unicode) {
    $text = $encoding.GetString($bytes)
    foreach ($path in $env:USERPROFILE, $env:USERPROFILE.Replace('\', '/')) {
        if ($text.IndexOf($path, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
            throw "The exe contains the user profile path; not packaging it."
        }
    }
}

$name = "$root\target\BrightnessTray_${version}_x64"
Copy-Item $exe "$name-portable.exe" -Force
& $makensis /V2 "/DVERSION=$version" "/DOUTFILE=$name-setup.exe" "$root\installer\installer.nsi"
if ($LASTEXITCODE) { throw "makensis failed ($LASTEXITCODE)." }
Get-FileHash "$name-portable.exe", "$name-setup.exe" | Format-List Path, Hash
