using System.Windows.Forms;
using System.Drawing;
using System.IO;
using System.Web.Script.Serialization;
using System.Diagnostics;
using System;
using System.Runtime.InteropServices;

[assembly:System.Reflection.AssemblyVersion("1.1.0.0")]
[assembly:System.Reflection.AssemblyFileVersion("1.1.0.0")]
[assembly:System.Reflection.AssemblyInformationalVersion("1.1.0")]
[assembly:System.Reflection.AssemblyProduct("KeepAwake")]

public static class KeepAwakeNative
{
    public const uint INPUT_MOUSE = 0;
    public const uint INPUT_KEYBOARD = 1;
    public const uint MOUSEEVENTF_MOVE = 0x0001;
    public const uint KEYEVENTF_EXTENDEDKEY = 0x0001;
    public const uint KEYEVENTF_KEYUP = 0x0002;

    [StructLayout(LayoutKind.Sequential)]
    public struct MOUSEINPUT
    {
        public int dx;
        public int dy;
        public uint mouseData;
        public uint dwFlags;
        public uint time;
        public IntPtr dwExtraInfo;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct KEYBDINPUT
    {
        public ushort wVk;
        public ushort wScan;
        public uint dwFlags;
        public uint time;
        public IntPtr dwExtraInfo;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct HARDWAREINPUT
    {
        public uint uMsg;
        public ushort wParamL;
        public ushort wParamH;
    }

    [StructLayout(LayoutKind.Explicit)]
    public struct InputUnion
    {
        [FieldOffset(0)] public MOUSEINPUT mi;
        [FieldOffset(0)] public KEYBDINPUT ki;
        [FieldOffset(0)] public HARDWAREINPUT hi;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct INPUT
    {
        public uint type;
        public InputUnion U;
    }

    [DllImport("user32.dll", SetLastError = true)]
    private static extern uint SendInput(uint nInputs, INPUT[] pInputs, int cbSize);

    [DllImport("user32.dll")]
    private static extern uint MapVirtualKeyW(uint uCode, uint uMapType);

    private static bool IsExtendedKey(ushort vk)
    {
        return (vk >= 0x21 && vk <= 0x28) || vk == 0x2D || vk == 0x2E || vk == 0xA3 || vk == 0xA5;
    }

    public static bool SendKeyOnce(ushort vk)
    {
        ushort scan = (ushort)MapVirtualKeyW(vk, 0);
        uint ext = IsExtendedKey(vk) ? KEYEVENTF_EXTENDEDKEY : 0;

        INPUT[] inputs = new INPUT[2];
        inputs[0].type = INPUT_KEYBOARD;
        inputs[0].U.ki.wVk = vk;
        inputs[0].U.ki.wScan = scan;
        inputs[0].U.ki.dwFlags = ext;

        inputs[1].type = INPUT_KEYBOARD;
        inputs[1].U.ki.wVk = vk;
        inputs[1].U.ki.wScan = scan;
        inputs[1].U.ki.dwFlags = ext | KEYEVENTF_KEYUP;

        return SendInput(2, inputs, Marshal.SizeOf(typeof(INPUT))) == 2;
    }

    public static bool MoveMouseRelative(int dx, int dy)
    {
        INPUT[] inputs = new INPUT[1];
        inputs[0].type = INPUT_MOUSE;
        inputs[0].U.mi.dx = dx;
        inputs[0].U.mi.dy = dy;
        inputs[0].U.mi.dwFlags = MOUSEEVENTF_MOVE;

        return SendInput(1, inputs, Marshal.SizeOf(typeof(INPUT))) == 1;
    }
}
class Settings {
    public int Language, Theme;
    public int Interval=30, VkCode=126;
    public bool EnableKey=true, EnableMouse=false;
    public string JiggleLevel="弱", KeyDisplayName="F15";
    // Reject redirected settings paths before opening a user-writable file.
    static string LocalFile(){
        string root=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData,Environment.SpecialFolderOption.DoNotVerify);
        if(root.Length<3 || root[1]!=':' || new DriveInfo(root.Substring(0,3)).DriveType!=DriveType.Fixed)
            throw new IOException();
        string file=Path.Combine(root,"KeepAwake","config.json");

        string current=root.Substring(0,3);
        foreach(string part in file.Substring(3).Split('\\')){
            current=Path.Combine(current,part);
            try { if((File.GetAttributes(current)&FileAttributes.ReparsePoint)!=0) throw new IOException(); }
            catch(FileNotFoundException){break;}
            catch(DirectoryNotFoundException){break;}
        }
        return file;
    }
    public static Settings Load(){
        try {
            string file=LocalFile();
            if(File.Exists(file)&&new FileInfo(file).Length<=4096)
                return new JavaScriptSerializer{MaxJsonLength=4096,RecursionLimit=4}.Deserialize<Settings>(File.ReadAllText(file)) ?? new Settings();
        } catch(Exception) {}
        return new Settings();
    }
    public bool Save(){
        try {
            string path=LocalFile();
            Directory.CreateDirectory(Path.GetDirectoryName(path));
            File.WriteAllText(path,new JavaScriptSerializer().Serialize(this));
            return true;
        } catch(Exception){return false;}
    }
}

partial class AwakeForm : Form {
    static Color Ink=Color.FromArgb(24,42,62), Muted=Color.FromArgb(78,99,119), Teal=Color.FromArgb(0,116,107);
    readonly Settings cfg=Settings.Load();
    readonly int[] codes={126,124,125,127,135,162,160,145,144};
    readonly Timer clock=new Timer{Interval=200};
    readonly Stopwatch watch=new Stopwatch();
    NumericUpDown seconds;
    CheckBox keyboard,mouse;
    PaletteMenu key,level;
    Button capture,start,test;
    Label state,detail;
    Panel options;
    bool listening,busy;
    double next;
    string last="";

    T Place<T>(Control parent,T c,int x,int y,int w,int h,string text="") where T:Control {
        c.SetBounds(x,y,w,h); c.Text=text; parent.Controls.Add(c); return c;
    }
    Label Caption(Control p,string text,int x,int y,int w,int h,Color color,float size=10,bool bold=false){
        return Place(p,new Label{ForeColor=color,TextAlign=ContentAlignment.MiddleLeft,
            Font=new Font(Font.FontFamily,size,bold?FontStyle.Bold:FontStyle.Regular)},x,y,w,h,text);
    }
    Button ActionButton(Control p,string text,int x,int y,int w,int h,bool primary=false){
        var b=Place(p,new SoftButton{Pill=primary,FlatStyle=FlatStyle.Flat,Cursor=Cursors.Hand,BackColor=primary?Teal:Color.White,
            ForeColor=primary?Color.White:Ink},x,y,w,h,text);
        b.FlatAppearance.BorderSize=primary?0:1;
        b.FlatAppearance.BorderColor=Color.FromArgb(192,207,217);
        return b;
    }
    public AwakeForm(){
        Text="KeepAwake  v"+typeof(AwakeForm).Assembly.GetName().Version.ToString(3);
        var stream=typeof(AwakeForm).Assembly.GetManifestResourceStream("awake.ico");
        Icon=new Icon(stream,32,32);
        Font=new Font("Microsoft JhengHei UI",10);
        AutoScaleDimensions=new SizeF(96,96); AutoScaleMode=AutoScaleMode.Dpi;
        ClientSize=new Size(464,480); FormBorderStyle=FormBorderStyle.FixedSingle;
        MaximizeBox=false; StartPosition=FormStartPosition.CenterScreen;
        BackColor=Color.FromArgb(240,245,248); ForeColor=Ink;
        var head=Place(this,new Panel{BackColor=Ink},0,0,464,110);
        stream.Position=0;
        Place(head,new PictureBox{Image=Image.FromStream(typeof(AwakeForm).Assembly.GetManifestResourceStream("logo.png")),SizeMode=PictureBoxSizeMode.Zoom},12,4,72,70);
        Caption(head,"KeepAwake",85,18,166,44,Color.White,18,true);
        Caption(head,"v"+typeof(AwakeForm).Assembly.GetName().Version.ToString(3),251,23,84,36,Color.LightGray,9);
        
        state=Caption(head,"●  已停止",343,23,116,36,Color.LightGray,10,true);
        detail=Caption(head,"選好模擬方式後，按下「開始執行」。",22,70,428,30,Color.FromArgb(202,220,233));
        options=Place(this,new Panel{BackColor=Color.White},20,126,424,266);
        intervalTitle=Caption(options,"執行間隔",16,10,120,32,Ink,11,true);
        range=Caption(options,"5 至 3,600 秒",17,40,180,24,Muted,9);
        seconds=Place(options,new NumericUpDown{Minimum=5,Maximum=3600,Increment=5,TextAlign=HorizontalAlignment.Center},245,23,105,28);
        seconds.Value=cfg.Interval>=5&&cfg.Interval<=3600?cfg.Interval:30;
        unit=Caption(options,"秒",362,19,58,32,Ink);
        foreach(int y in new[]{75,173}) Place(options,new Panel{BackColor=BackColor},16,y,376,2);
        keyboard=Place(options,new CheckBox{Checked=cfg.EnableKey},17,78,200,44,"定時按鍵");
        key=Place(options,new PaletteMenu(),17,120,212,44);
        if(cfg.VkCode<1||cfg.VkCode>255) cfg.VkCode=126;

        capture=ActionButton(options,"自訂按鍵",244,120,164,44);
        mouse=Place(options,new CheckBox{Checked=cfg.EnableMouse},17,176,195,44,"滑鼠抖動");
        hint=Caption(options,"移動後嘗試回到原位",17,215,220,26,Muted,9);
        level=Place(options,new PaletteMenu(),244,198,164,44);
        level.Items.AddRange(new[]{"弱","中","強"});
        level.SelectedIndex=Math.Max(0,level.Items.IndexOf(cfg.JiggleLevel??"弱"));
        test=ActionButton(this,"測試一次",20,410,126,48);
        start=ActionButton(this,"開始執行",282,410,162,48,true);
        SetupPreferences();
        keyboard.CheckedChanged+=delegate{ RefreshControls(); };
        mouse.CheckedChanged+=delegate{ RefreshControls(); };
        key.SelectedIndexChanged+=delegate{ if(key.SelectedIndex>=0&&key.SelectedIndex<codes.Length) cfg.VkCode=codes[key.SelectedIndex]; };
        capture.Click+=delegate{ listening=!listening; RefreshControls(); };
        test.Click+=delegate{ Fire(); };
        start.Click+=delegate{
            if(clock.Enabled){ clock.Stop(); watch.Reset(); last=""; }
            else { next=(int)seconds.Value; watch.Restart(); clock.Start(); }
            RefreshControls();
        };
        clock.Tick+=delegate{ if(!busy && watch.Elapsed.TotalSeconds>=next) Fire(); else if(!busy) Countdown(); };
        FormClosing+=delegate{
            clock.Stop(); cfg.Interval=(int)seconds.Value; cfg.EnableKey=keyboard.Checked; cfg.EnableMouse=mouse.Checked;
            cfg.JiggleLevel=new[]{"弱","中","強"}[level.SelectedIndex];
            cfg.KeyDisplayName=((Keys)cfg.VkCode).ToString();
            if(!cfg.Save()) MessageBox.Show(L("無法儲存本機設定。","无法保存本地设置。","Cannot save local settings.","ローカル設定を保存できません。","로컬 설정을 저장할 수 없습니다."),"KeepAwake");
        };
        RefreshControls();
    }
    void SelectKey(int vk){
        int i=Array.IndexOf(codes,vk);
        if(key.Items.Count>codes.Length) key.Items.RemoveAt(codes.Length);
        cfg.VkCode=vk;
        key.SelectedIndex=i>=0?i:key.Items.Add(L("自訂 · ","自定义 · ","Custom · ","カスタム · ","사용자 지정 · ")+(Keys)vk);
    }
    protected override bool ProcessCmdKey(ref Message msg,Keys data){
        if(!listening) return base.ProcessCmdKey(ref msg,data);
        int vk=(int)(data&Keys.KeyCode);
        if(vk!=27&&vk>0&&vk<256) SelectKey(vk);
        listening=false; RefreshControls(); return true;
    }
    void RefreshControls(){
        bool run=clock.Enabled,valid=keyboard.Checked||mouse.Checked;
        settings.Enabled=language.Enabled=theme.Enabled=!listening&&!busy;
        options.Enabled=!run&&!busy;
        keyboard.Enabled=mouse.Enabled=seconds.Enabled=!listening;
        key.Enabled=keyboard.Checked&&!listening; capture.Enabled=keyboard.Checked;
        capture.Text=listening?L("取消偵測","取消检测","Cancel","キャンセル","취소"):L("自訂按鍵","自定义按键","Custom key","キーを指定","키 지정");
        level.Enabled=mouse.Checked&&!listening;
        test.Enabled=!busy&&!run&&valid&&!listening;
        start.Enabled=!busy&&valid&&!listening;
        start.Text=run?L("停止執行","停止运行","Stop","停止","중지"):L("開始執行","开始运行","Start","開始","시작");
        start.BackColor=run?Color.FromArgb(172,60,53):Teal;
        state.Text=run?L("●  執行中","●  运行中","●  Running","●  実行中","●  실행 중"):L("●  已停止","●  已停止","●  Stopped","●  停止中","●  중지됨");
        state.ForeColor=run?Color.Aquamarine:Color.LightGray;
        if(run) Countdown();
        else detail.Text=listening?L("請按下按鍵，按 Esc 取消。","请按下按键，按 Esc 取消。","Press a key or Esc to cancel.","キーを押してください。Esc でキャンセル。","키를 누르세요. Esc로 취소합니다."):valid?
            L("開始後，倒數結束時首次觸發。","开始后，倒计时结束时首次触发。","The first action runs after one interval.","開始後、設定した間隔が経つと初回の操作を行います。","시작 후 설정한 시간이 지나면 처음 실행됩니다."):
            L("請至少選擇一種模擬方式。","请至少选择一种模拟方式。","Select a keyboard or mouse action.","キーまたはマウスを選択してください。","키보드 또는 마우스 동작을 선택하세요.");
    }
    void Countdown(){
        detail.Text=L("下次執行還有 ","下次运行还有 ","Next in ","次の操作まで ","다음 실행까지 ")+Math.Max(0,Math.Ceiling(next-watch.Elapsed.TotalSeconds))+L(" 秒    "," 秒    "," s    "," 秒    ","초    ")+last;
    }
    // Wait for each gesture to finish before scheduling the next interval.
    async void Fire(){
        busy=true; RefreshControls(); detail.Text=L("正在送出輸入…","正在发送输入…","Sending input…","入力を送信中…","입력 전송 중…");
        bool ok=true;
        if(keyboard.Checked){
            ushort vk=(ushort)cfg.VkCode;
            ok=KeepAwakeNative.SendKeyOnce(vk);
            if(vk==20||vk==144||vk==145){
                await System.Threading.Tasks.Task.Delay(50);
                ok &= KeepAwakeNative.SendKeyOnce(vk);
            }
        }
        if(mouse.Checked&&!IsDisposed){
            int n=level.SelectedIndex;
            int[] steps=n==0?new[]{1,0,-1,0}:n==1?new[]{5,0,5,0,0,5,-5,0,-5,0,0,-5}:new[]{15,0,0,15,-15,0,0,-15};
            for(int i=0;i<steps.Length;i+=2)
                for(int j=0;j<(n==2?4:1);j++){
                    if(IsDisposed) return;
                    ok &= KeepAwakeNative.MoveMouseRelative(steps[i],steps[i+1]);
                    await System.Threading.Tasks.Task.Delay(n==0?40:n==1?25:15);
                }
        }
        if(IsDisposed) return;
        busy=false; next=watch.Elapsed.TotalSeconds+(int)seconds.Value;
        last=(ok?L("上次送出 ","上次发送 ","Last sent ","前回 ","최근 전송 "):L("輸入失敗 ","输入失败 ","Failed ","失敗 ","실패 "))+DateTime.Now.ToString("HH:mm:ss");
        RefreshControls();
        if(!clock.Enabled){ detail.Text=ok?L("測試輸入已送出。","测试输入已发送。","Test input sent.","テスト入力を送信しました。","테스트 입력을 전송했습니다."):L("輸入失敗，請確認視窗權限。","输入失败，请检查窗口权限。","Input failed. Check window permissions.","入力に失敗しました。権限をご確認ください。","입력 실패. 창 권한을 확인하세요."); last=""; }
    }
    [STAThread] static void Main(){
        Application.EnableVisualStyles();
        using(var form=new AwakeForm()) Application.Run(form);
    }
}
