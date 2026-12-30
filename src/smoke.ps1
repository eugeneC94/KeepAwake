$ErrorActionPreference='Stop'
$code=Get-Content "$PSScriptRoot/main.rs" -Raw -Encoding utf8
$code=$code.Replace('#![windows_subsystem = "windows"]','') -replace '(?m)^\s*fn SendInput\([^\n]+;', ''
if($code -match 'fn SendInput' -or !$code.Contains('ShowWindow(h, 5);') -or !$code.Contains('a.fire()')){throw 'Unexpected source layout'}
$code+="`n"+(Get-Content "$PSScriptRoot/test.rs" -Raw -Encoding utf8).Split('[test]')[0].TrimEnd('#')
$init=@"
        assert_eq!(a.seconds(),5); for (input,value) in [("1",5),("5",5),("3600",3600),("9999",3600),("5",5)]{say(a.c[4],input);assert_eq!(a.seconds(),value);}
        assert_eq!(a.vk(),126);
        a.command(14);assert!(a.settings);
        for i in 1..=4{a.choose(12,1);assert_eq!(a.lang,i);}
        for _ in 0..4{a.choose(12,-1);}
        a.choose(13,-1);assert_eq!(a.idx(13),1);
        a.choose(13,1);assert_eq!(a.idx(13),2);
        a.command(15);assert!(!a.settings);
        a.choose(6,1);assert_eq!(a.vk(),124);
        a.choose(6,-1);assert_eq!(a.vk(),126);
        a.command(11);a.command(11);assert!(a.due.is_none());
        let t=Instant::now();let mut ticks=0;
        a.command(11);
"@
$finish=@"
        let elapsed=t.elapsed().as_millis();
        assert!(elapsed>=5000 && elapsed<6500);
        assert!(ticks>=1 && ticks<=2);
        a.fire();assert!(a.last.starts_with("上次送出"));
        assert_eq!(LOG.lock().unwrap().len(),4);
        println!("{} ms, {} timer messages, F15 plus two mouse steps",elapsed,ticks);
        a.command(11);PostQuitMessage(0);
"@
$code=$code.Replace('ShowWindow(h, 5);',$init).Replace('a.fire()',$finish).Replace('if m.h == h && m.m == 0x113 {','if m.h == h && m.m == 0x113 {ticks+=1;')
$base=Join-Path $env:TEMP "smoke_$([guid]::NewGuid().ToString('N'))"
$code=$code.Replace('include_bytes!("logo.png")', 'include_bytes!(r"'+$PSScriptRoot+'\logo.png")')
[IO.File]::WriteAllText("$base.rs",$code)
. "$PSScriptRoot/imports.ps1"
rustc -L $libs --edition 2021 "$base.rs" -o "$base.exe"
if($LASTEXITCODE){throw 'Compile failed'}
$orig=$env:LOCALAPPDATA
try{
$env:LOCALAPPDATA=$base
New-Item -ItemType Directory "$base/KeepAwakeRust" -Force|Out-Null
$cfg="$base/KeepAwakeRust/options.txt"
Set-Content $cfg '5 1 1 126 0 0 2'
& "$base.exe"
if($LASTEXITCODE -or (Get-Content $cfg) -ne '5 1 1 126 0 0 2 0'){throw 'Smoke test failed'}
}finally{$env:LOCALAPPDATA=$orig}
