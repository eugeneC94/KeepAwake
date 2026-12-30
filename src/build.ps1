param([string]$Compiler="rustc")
$ErrorActionPreference='Stop'
[void][IO.Directory]::CreateDirectory("$PSScriptRoot\..\v1.1.0")
$exe=[IO.Path]::GetFullPath("$PSScriptRoot\..\v1.1.0\KeepAwake.exe")
. "$PSScriptRoot/imports.ps1" $Compiler
& $Compiler -L $libs --edition 2021 -C opt-level=z -C panic=abort -C lto -C strip=symbols "$PSScriptRoot\main.rs" -o $exe
if($LASTEXITCODE){throw 'Build failed'}
if(-not ('AppIcon' -as [type])){
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class AppIcon {
[DllImport("kernel32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr BeginUpdateResource(string path,bool delete);
[DllImport("kernel32.dll",CharSet=CharSet.Unicode)] public static extern bool UpdateResource(IntPtr h,IntPtr kind,IntPtr id,ushort lang,byte[] bytes,int len);
[DllImport("kernel32.dll",CharSet=CharSet.Unicode)] public static extern bool EndUpdateResource(IntPtr h,bool discard);
}
"@
}
$b=[IO.File]::ReadAllBytes("$PSScriptRoot\awake.ico")
$h=[AppIcon]::BeginUpdateResource($exe,$false)
if(!$h.ToInt64()){throw 'Resource open failed'}
$ok=$false
try{
[byte[]]$group=$b[0..5]
$n=0
for($i=6;$i -lt 6+16*[BitConverter]::ToUInt16($b,4);$i+=16){
if($b[$i] -notin 16,24,32,48,64){continue}
$n++
$len=[BitConverter]::ToInt32($b,$i+8)
$pos=[BitConverter]::ToInt32($b,$i+12)
$group+=$b[$i..($i+11)]+[BitConverter]::GetBytes([uint16]$n)
if(![AppIcon]::UpdateResource($h,3,$n,0,$b[$pos..($pos+$len-1)],$len)){throw 'Icon failed'}
}
. "$PSScriptRoot/version.ps1"
$group[4]=$n
$ok=$n -gt 0 -and [AppIcon]::UpdateResource($h,14,1,0,$group,$group.Length)
}finally{if(![AppIcon]::EndUpdateResource($h,!$ok) -or !$ok){throw 'Icon update failed'}}
