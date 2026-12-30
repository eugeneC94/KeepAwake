Push-Location $PSScriptRoot
try {
    [void][IO.Directory]::CreateDirectory("$PSScriptRoot\..\v1.0.1")
    & "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /optimize+ /win32icon:awake.ico /resource:awake.ico,awake.ico /resource:logo.png,logo.png /r:System.Web.Extensions.dll /out:..\v1.0.1\KeepAwake.exe KeepAwake.cs Interface.cs
    if ($LASTEXITCODE) { throw 'Build failed' }
} finally { Pop-Location }
