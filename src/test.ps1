$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    $temp=New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))
    $stub=@"
public static class KeepAwakeNative {
    public static int keys,moves,x,y;
    public static bool SendKeyOnce(ushort code){keys++;return true;}
    public static bool MoveMouseRelative(int dx,int dy){moves++;x+=dx;y+=dy;return true;}
}
class Settings
"@
    $code=(Get-Content KeepAwake.cs -Raw -Encoding UTF8) -replace '(?s)public static class KeepAwakeNative.*?class Settings',$stub
    $code=$code.Replace('Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData,Environment.SpecialFolderOption.DoNotVerify)','AppDomain.CurrentDomain.BaseDirectory.TrimEnd((char)92)')
    $code+=@"
partial class AwakeForm {
    static void Check(bool pass){if(!pass)throw new Exception("Assertion failed");}
    void Finish(){
        var timeout=Stopwatch.StartNew();
        while(busy && timeout.ElapsedMilliseconds<3000){Application.DoEvents();System.Threading.Thread.Sleep(5);}
        Check(!busy);
    }
    [STAThread] public static void Verify(){
        Application.EnableVisualStyles();
        using(var f=new AwakeForm()){
            f.keyboard.Checked=false;
            Check(!f.start.Enabled&&!f.test.Enabled);
            f.mouse.Checked=true;
            for(int i=0;i<3;i++){
                f.level.SelectedIndex=i;
                KeepAwakeNative.moves=0;
                f.Fire();f.Finish();
                Check(KeepAwakeNative.moves==new[]{2,6,16}[i] && KeepAwakeNative.x==0 && KeepAwakeNative.y==0);
            }
            f.mouse.Checked=false;f.keyboard.Checked=true;
            f.SelectKey(145);f.Fire();f.Finish();Check(KeepAwakeNative.keys==2);
            f.SelectKey(126);f.Fire();Check(KeepAwakeNative.keys==3);
            f.SelectKey(65);
            for(int i=0;i<5;i++)for(int j=0;j<3;j++){
                f.language.SelectedIndex=i;f.theme.SelectedIndex=j;
                Check(f.cfg.VkCode==65 && f.cfg.Theme==j && f.cfg.Language==i);
            }
            foreach(var control in new[]{f.key,f.language,f.level,f.theme}){
                var flags=System.Reflection.BindingFlags.NonPublic|System.Reflection.BindingFlags.Instance;
                var type=control.GetType();
                using(var popup=(ContextMenuStrip)type.GetMethod("CreatePopup",flags).Invoke(control,null)){
                    popup.Size=popup.GetPreferredSize(System.Drawing.Size.Empty);
                    popup.PerformLayout();
                    Check(popup.Width==control.Width);
                }
                int previous=control.SelectedIndex;
                var pending=type.GetField("closingClick",flags);
                pending.SetValue(control,true);
                type.GetMethod("OnClick",flags).Invoke(control,new object[]{new MouseEventArgs(MouseButtons.Left,1,5,5,0)});
                Check(!(bool)pending.GetValue(control) && type.GetField("current",flags).GetValue(control)==null);
                Check(control.SelectedIndex==previous);
            }
            f.seconds.Value=5; f.seconds.Value=3600;
            f.OnFormClosing(new FormClosingEventArgs(CloseReason.UserClosing,false));
        }
        using(var f=new AwakeForm()){
            Check(f.seconds.Value==3600 && f.cfg.VkCode==65 && f.cfg.Language==4 && f.cfg.Theme==2);
        }
        string path=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"KeepAwake","config.json");
        File.WriteAllText(path,"{invalid");
        Check(Settings.Load().Interval==30);
        File.WriteAllText(path,"{\"Interval\":-2,\"Theme\":77,\"Language\":5,\"VkCode\":400}");
        using(var f=new AwakeForm())Check(f.seconds.Value==30 && f.cfg.Theme==0 && f.cfg.Language==0 && f.cfg.VkCode==126);
        Console.WriteLine("PASS");
    }
}
class Tests { [STAThread] static void Main(){AwakeForm.Verify();} }
"@
    Set-Content "$temp\Test.cs" $code -Encoding UTF8
    & "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /main:Tests /resource:awake.ico,awake.ico /resource:logo.png,logo.png /r:System.Web.Extensions.dll /out:"$temp\Test.exe" "$temp\Test.cs" Interface.cs
    if($LASTEXITCODE){throw 'Compilation failed'}
    & "$temp\Test.exe"
    if($LASTEXITCODE){throw 'Tests failed'}
} finally {Pop-Location}
