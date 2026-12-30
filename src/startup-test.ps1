$ErrorActionPreference='Stop'
$id="KeepAwakeValidation_"+[guid]::NewGuid().ToString('N')
$testPath="Software\$id"
$code=Get-Content "$PSScriptRoot/main.rs" -Raw -Encoding utf8
$run='Software\Microsoft\Windows\CurrentVersion\Run'
if(!$code.Contains($run)){throw 'Unexpected registry path'}
$code=$code.Replace($run,$testPath).Replace('#![windows_subsystem = "windows"]','').Replace('include_bytes!("logo.png")','include_bytes!(r"'+$PSScriptRoot+'\logo.png")')
if($code.Contains($run)){throw 'Refusing to test against Windows startup settings'}
$code+=@"
#[test]fn login_switch(){
    assert_eq!(RUN,r"$testPath");
    unsafe {
        assert!(!startup_enabled());
        assert!(set_startup(true));
        assert!(startup_enabled());
        assert!(set_startup(false));
        assert!(!startup_enabled());
    }
}
"@
$base=Join-Path $env:TEMP "$id"
[IO.File]::WriteAllText("$base.rs",$code)
. "$PSScriptRoot/imports.ps1"
rustc -L $libs --edition 2021 --test "$base.rs" -o "$base.exe"
if($LASTEXITCODE){throw 'Compile failed'}
try{
& "$base.exe"
if($LASTEXITCODE){throw 'Login switch test failed'}
}finally{[Microsoft.Win32.Registry]::CurrentUser.DeleteSubKey($testPath,$false)}
