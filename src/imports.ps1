param($Compiler='rustc')
$root=& $Compiler --print sysroot
$lld="$root\lib\rustlib\x86_64-pc-windows-gnu\bin\gcc-ld\lld-link.exe"
$libs=Join-Path $env:TEMP ("awake_libs_"+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $libs | Out-Null
foreach($dll in 'gdiplus','shlwapi'){
$names=Select-String -Path "$PSScriptRoot/main.rs" -Pattern '^\s*fn ((?:Gdip|SHCreateMemStream)\w*)\(' | ForEach-Object {$_.Matches[0].Groups[1].Value} | Where-Object {($_.StartsWith("Gdip")) -eq ($dll -eq 'gdiplus')}
@("LIBRARY $dll.dll","EXPORTS")+$names | Set-Content "$libs/$dll.def" -Encoding ascii
& $lld /lib "/def:$libs/$dll.def" /machine:x64 "/out:$libs/lib$dll.a"
if($LASTEXITCODE){throw 'Cannot create import libraries'}
}
