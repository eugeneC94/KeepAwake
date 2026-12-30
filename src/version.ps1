function New-VersionBlock([string]$key,[byte[]]$data,[int]$kind,[byte[]]$children){
[byte[]]$bytes=@(0,0)+[BitConverter]::GetBytes([uint16]($data.Length/(1+$kind)))+[BitConverter]::GetBytes([uint16]$kind)+[Text.Encoding]::Unicode.GetBytes($key+[char]0)
while($bytes.Length%4){$bytes+=0}
$bytes+=$data
if($children.Length){while($bytes.Length%4){$bytes+=0};$bytes+=$children}
$bytes[0],$bytes[1]=[BitConverter]::GetBytes([uint16]$bytes.Length)
return ,$bytes
}
[byte[]]$fixed=@()
foreach($word in 4277077181,65536,65537,0,65537,0,63,0,262148,1,0,0,0){$fixed+=[BitConverter]::GetBytes([uint32]$word)}
[byte[]]$values=@()
$info=[ordered]@{FileDescription='KeepAwake';FileVersion='1.1.0.0';ProductName='KeepAwake';ProductVersion='1.1.0';OriginalFilename='KeepAwake.exe';Comments='Rust + Win32 + GDI+'}
foreach($entry in $info.GetEnumerator()){
while($values.Length%4){$values+=0}
$values+=New-VersionBlock $entry.Key ([Text.Encoding]::Unicode.GetBytes($entry.Value+[char]0)) 1 @()
}
$table=New-VersionBlock '040904B0' @() 1 $values
$strings=New-VersionBlock 'StringFileInfo' @() 1 $table
while($strings.Length%4){$strings+=0}
$translation=New-VersionBlock 'Translation' @(9,4,176,4) 0 @()
$var=New-VersionBlock 'VarFileInfo' @() 1 $translation
$version=New-VersionBlock 'VS_VERSION_INFO' $fixed 0 ($strings+$var)
if(![AppIcon]::UpdateResource($h,16,1,0,$version,$version.Length)){throw 'Version resource failed'}
