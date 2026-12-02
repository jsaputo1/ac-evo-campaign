# Build ACE Campaign Windows installers (MSI + NSIS).
# Requires: Node.js, Rust, Visual Studio Build Tools (C++).

$ErrorActionPreference = "Stop"

$vcvars = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
if (-not (Test-Path $vcvars)) {
  Write-Error "MSVC vcvars64.bat not found. Install Visual Studio Build Tools with the C++ workload."
}

Push-Location (Split-Path $PSScriptRoot -Parent)
try {
  npm install
  cmd /c "`"$vcvars`" && npm run tauri build"
  Write-Host "Bundles (if successful) are under src-tauri\target\release\bundle\"
}
finally {
  Pop-Location
}
