$ErrorActionPreference='Stop'
$code=Get-Content "$PSScriptRoot\main.rs" -Raw -Encoding utf8
$code=$code.Replace('#![windows_subsystem = "windows"]','') -replace '(?m)^\s*fn SendInput\([^\n]+;', ''
if($code -match 'fn SendInput'){throw 'Input import still present'}
$code+="`n"+(Get-Content "$PSScriptRoot\test.rs" -Raw -Encoding utf8)
$base=Join-Path $env:TEMP "awake_$([guid]::NewGuid().ToString('N'))"
$code=$code.Replace('include_bytes!("logo.png")', 'include_bytes!(r"'+$PSScriptRoot+'\logo.png")')
[IO.File]::WriteAllText("$base.rs",$code)
. "$PSScriptRoot/imports.ps1"
rustc -L $libs --edition 2021 --test "$base.rs" -o "$base.exe"
if($LASTEXITCODE){throw 'Compile failed'}
& "$base.exe"
if($LASTEXITCODE){throw 'Test failed'}
