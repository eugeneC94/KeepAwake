$ErrorActionPreference='Stop'
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class UiProbe {
[DllImport("user32")] public static extern bool IsIconic(IntPtr h);
[DllImport("user32")] public static extern bool ShowWindow(IntPtr w,int c);
[DllImport("user32")] public static extern IntPtr GetWindow(IntPtr h,int c);
[DllImport("user32",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr prev,string c,string t);
public static IntPtr Popup(IntPtr owner){IntPtr w=IntPtr.Zero;while((w=FindWindowEx(IntPtr.Zero,w,"AwakeChoices",null))!=IntPtr.Zero){if(GetWindow(w,4)==owner)return w;}return IntPtr.Zero;}
[DllImport("user32")] public static extern IntPtr GetDlgItem(IntPtr w,int id);
[DllImport("user32")] public static extern bool IsWindowEnabled(IntPtr w);
[DllImport("user32")] public static extern bool IsWindowVisible(IntPtr w);
[DllImport("user32")] public static extern int GetGuiResources(IntPtr p,int f);
[DllImport("user32")] public static extern int SendMessage(IntPtr h,int m,int w,int l);
[DllImport("user32")] public static extern bool PostMessage(IntPtr h,int m,int w,int l);
[DllImport("user32")] public static extern bool RedrawWindow(IntPtr h, IntPtr r,IntPtr u,int flags);
}
"@
function Find-Control([int]$id){
$control=[UiProbe]::GetDlgItem($h,$id)
if($control -eq [IntPtr]::Zero){throw "Missing control $id"}
return $control
}
function Press-Control([int]$id){
[void][UiProbe]::SendMessage((Find-Control $id),245,0,0)
Start-Sleep -Milliseconds 240
}
function Measure-Handles{
$q.Refresh()
[pscustomobject]@{GDI=[UiProbe]::GetGuiResources($q.Handle,0);USER=[UiProbe]::GetGuiResources($q.Handle,1);PrivateKiB=$q.PrivateMemorySize64/1KB}
}
$original=$env:LOCALAPPDATA
$env:LOCALAPPDATA=Join-Path $env:TEMP ("KeepAwakeTest_"+[guid]::NewGuid().ToString("N"))
New-Item -Type Directory -Force "$env:LOCALAPPDATA\KeepAwakeRust"|Out-Null
$cfg="$env:LOCALAPPDATA\KeepAwakeRust\options.txt"
Set-Content $cfg '30 1 0 126 0 0 2'
$q=[Diagnostics.Process]::Start("$PSScriptRoot\..\v1.1.0\KeepAwake.exe")
try{
Start-Sleep -Milliseconds 700
$q.Refresh()
$h=$q.MainWindowHandle
if($h -eq [IntPtr]::Zero){throw 'No UI'}
Press-Control 5
if([UiProbe]::IsWindowEnabled((Find-Control 11))){throw 'Start should be disabled'}
Press-Control 8
if(![UiProbe]::IsWindowEnabled((Find-Control 9))){throw 'Mouse level missing'}
Press-Control 5
foreach($id in 6,9,12,13){
if($id -eq 12){Press-Control 14}
$btn=Find-Control $id
if(![UiProbe]::IsWindowVisible($btn)){throw 'Hidden menu'}
foreach($pass in 1,2,3){
Press-Control $id
$pop=[UiProbe]::Popup($h)
if($pop -eq [IntPtr]::Zero){throw "Menu $id failed to open"}
[void][UiProbe]::PostMessage($pop,512,0,3276810)
[void][UiProbe]::PostMessage($btn,513,1,655370)
[void][UiProbe]::PostMessage($btn,514,0,655370)
Start-Sleep -Milliseconds 240
if([UiProbe]::Popup($h) -ne [IntPtr]::Zero){throw "Menu $id reopened"}
}
if($q.HasExited){throw "Menu $id failed"}
}
Press-Control 13
$pop=[UiProbe]::Popup($h)
if($pop -eq [IntPtr]::Zero){throw 'Open theme'}
[void][UiProbe]::PostMessage($pop,513,1,3276810)
[void][UiProbe]::PostMessage($pop,514,0,3276810)
Start-Sleep -Milliseconds 250
if([UiProbe]::Popup($h) -ne [IntPtr]::Zero){throw 'Theme not committed'}
Press-Control 25
Press-Control 15
[void][UiProbe]::ShowWindow($h,6)
Start-Sleep -Milliseconds 400
if(![UiProbe]::IsWindowVisible($h) -or ![UiProbe]::IsIconic($h)){throw 'Taskbar minimize failed'}
[void][UiProbe]::ShowWindow($h,9)
Start-Sleep -Milliseconds 250
[void][UiProbe]::PostMessage($h,0x112,0xf060,0)
Start-Sleep -Milliseconds 400
if($q.HasExited -or [UiProbe]::IsWindowVisible($h)){throw 'Close to tray failed'}
[void][UiProbe]::PostMessage($h,0x8050,1,0x202)
Start-Sleep -Milliseconds 400
if(![UiProbe]::IsWindowVisible($h)){throw 'Restore from tray failed'}
if(![UiProbe]::IsWindowVisible((Find-Control 8))){throw 'Settings still open'}
foreach($count in 10,100,100){
for($j=0;$j -lt $count;$j++){[void][UiProbe]::RedrawWindow($h,[IntPtr]::Zero,[IntPtr]::Zero,389)}
Start-Sleep -Milliseconds 240
Measure-Handles
}
Press-Control 14
Press-Control 25
Press-Control 15
[void][UiProbe]::ShowWindow($h,6)
Start-Sleep -Milliseconds 300
if(![UiProbe]::IsWindowVisible($h) -or ![UiProbe]::IsIconic($h)){throw 'Normal minimize failed'}
[void][UiProbe]::ShowWindow($h,9)
[void]$q.CloseMainWindow()
if(!$q.WaitForExit(2500)){throw 'Cannot close window'}
if((Get-Content $cfg) -ne '30 1 1 126 0 0 1 0'){throw 'Settings mismatch'}
'UI smoke passed'
}finally{if(!$q.HasExited){$q.Kill()};$env:LOCALAPPDATA=$original}
