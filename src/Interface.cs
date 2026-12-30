using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;
using Microsoft.Win32;

class SoftButton:Button {
    public bool Pill;
    public bool ShowGear;
    // Draw eight symmetric teeth and a circular hub at the current button scale.
    static void DrawGear(Graphics g,float cx,float cy,float size,Color color){
        var points=new PointF[32];
        for(int i=0;i<32;i++){
            double a=(i-1.5)*Math.PI/16;
            float r=size*((i%4==1||i%4==2)?.46f:.35f);
            points[i]=new PointF(cx+r*(float)Math.Cos(a),cy+r*(float)Math.Sin(a));
        }
        using(var pen=new Pen(color,size*.078f)){
            pen.LineJoin=LineJoin.Round;
            g.DrawPolygon(pen,points);
            float r=size*.155f;
            g.DrawEllipse(pen,cx-r,cy-r,2*r,2*r);
        }
    }
    bool down,hover;
    protected override void OnMouseDown(MouseEventArgs e){down=true;base.OnMouseDown(e);Invalidate();}
    protected override void OnMouseUp(MouseEventArgs e){down=false;base.OnMouseUp(e);Invalidate();}
    protected override void OnMouseEnter(EventArgs e){hover=true;base.OnMouseEnter(e);Invalidate();}
    protected override void OnMouseLeave(EventArgs e){hover=down=false;base.OnMouseLeave(e);Invalidate();}
    protected override void OnKeyDown(KeyEventArgs e){down=e.KeyCode==Keys.Space;base.OnKeyDown(e);Invalidate();}
    protected override void OnKeyUp(KeyEventArgs e){down=false;base.OnKeyUp(e);Invalidate();}
    protected override void OnPaint(PaintEventArgs e){
        var g=e.Graphics;
        g.Clear(Parent.BackColor);
        g.SmoothingMode=SmoothingMode.AntiAlias;
        int d=Pill?Height-2:Height*2/3;
        Color bg=down?ControlPaint.Dark(BackColor,.15f):hover?ControlPaint.Light(BackColor,.12f):BackColor;
        using(var shape=new GraphicsPath()){
            shape.AddArc(1,1,d,d,180,90);
            shape.AddArc(Width-d-1,1,d,d,270,90);
            shape.AddArc(Width-d-1,Height-d-1,d,d,0,90);
            shape.AddArc(1,Height-d-1,d,d,90,90);
            shape.CloseFigure();
            using(var brush=new SolidBrush(Enabled?bg:Color.FromArgb(90,BackColor))) g.FillPath(brush,shape);
        }
        var color=Enabled?ForeColor:Color.Silver;
        var bounds=ClientRectangle;
        var flags=TextFormatFlags.HorizontalCenter|TextFormatFlags.VerticalCenter|TextFormatFlags.SingleLine;
        if(ShowGear){
            flags|=TextFormatFlags.NoPadding;
            int size=(int)Math.Round(Height*.45),gap=Height/5;
            int width=TextRenderer.MeasureText(g,Text,Font,Size.Empty,flags).Width;
            int left=(Width-size-gap-width)/2;
            DrawGear(g,left+size/2f,Height/2f,size,color);
            bounds=new Rectangle(left+size+gap-2,0,width+4,Height);
        }
        TextRenderer.DrawText(g,Text,Font,bounds,color,flags);
        if(Focused&&ShowFocusCues)ControlPaint.DrawFocusRectangle(g,Rectangle.Inflate(ClientRectangle,-14,-7),ForeColor,bg);
    }
}

partial class AwakeForm {
    Label intervalTitle,range,unit,hint,languageTitle,themeTitle;
    Panel preferences,head; Button closeSettings;
    PaletteMenu language,theme;
    Button settings;
    readonly Timer monitor=new Timer{Interval=2000};
    bool dark;
    string L(string tw,string cn,string en,string ja,string ko){
        switch(cfg.Language){case 1:return cn;case 2:return en;case 3:return ja;case 4:return ko;default:return tw;}
    }
    PaletteMenu CreateMenu(int y){
        return Place(preferences,new PaletteMenu(),22,y,380,46);
    }
    void SetupPreferences(){
        preferences=Place(this,new Panel{Visible=false},20,126,424,266);
        settings=ActionButton(head,"",326,17,118,44);
        ((SoftButton)settings).ShowGear=true;
        closeSettings=ActionButton(preferences,"×",365,5,46,44);
        closeSettings.Font=new Font("Segoe UI",17);
        closeSettings.Click+=delegate{settings.PerformClick();settings.Focus();};
        settings.Click+=delegate{
            bool open=!preferences.Visible;
            options.Visible=!open; preferences.Visible=open;
            if(open)preferences.BringToFront();
            UpdateSettingsTitle();
        };
        languageTitle=Caption(preferences,"",24,14,316,32,Ink,11,true);
        language=CreateMenu(55);
        themeTitle=Caption(preferences,"",24,132,364,32,Ink,11,true);
        theme=CreateMenu(173);
        language.Items.AddRange(new[]{"繁體中文","简体中文","English","日本語","한국어"});
        language.SelectedIndex=cfg.Language=cfg.Language>=0&&cfg.Language<=4?cfg.Language:0;
        if(cfg.Theme<0||cfg.Theme>2) cfg.Theme=0;
        language.SelectedIndexChanged+=delegate{
            cfg.Language=language.SelectedIndex;
            Translate();
        };
        theme.SelectedIndexChanged+=delegate{
            if(theme.SelectedIndex>=0){cfg.Theme=theme.SelectedIndex;ApplyTheme();}
        };
        monitor.Tick+=delegate{if(cfg.Theme==0&&dark!=SystemDark())ApplyTheme();};
        monitor.Start();
        Disposed+=delegate{monitor.Dispose();clock.Dispose();};
        Translate();
    }
    void UpdateSettingsTitle(){
        settings.Text=L("設定","设置","Settings","設定","설정");
        settings.ForeColor=Color.White;
        settings.BackColor=Color.FromArgb(52,70,89);
        closeSettings.AccessibleName=L("關閉設定","关闭设置","Close settings","設定を閉じる","설정 닫기");
    }
    void Translate(){
        UpdateSettingsTitle();
        languageTitle.Text=L("語言","语言","Language","言語","언어");
        themeTitle.Text=L("外觀","外观","Appearance","外観","화면 모드");
        intervalTitle.Text=L("執行間隔","运行间隔","Interval","実行間隔","실행 간격");
        range.Text=L("5 至 3,600 秒","5 至 3,600 秒","5 to 3,600 seconds","5～3,600 秒","5~3,600초");
        unit.Text=L("秒","秒","sec","秒","초");
        keyboard.Text=L("定時按鍵","定时按键","Simulate keystrokes","キー入力","키 입력");
        mouse.Text=L("滑鼠抖動","鼠标抖动","Move mouse","マウス移動","마우스 이동");
        hint.Text=L("移動後嘗試回到原位","移动后尝试回到原位","Try to return to start","元の位置に戻します","원래 위치로 복귀 시도");
        test.Text=L("測試一次","测试一次","Test once","テスト","테스트");
        int n=level.SelectedIndex,vk=cfg.VkCode;
        level.Items.Clear();
        level.Items.AddRange(new[]{L("弱","弱","Low","弱","약"),L("中","中","Medium","中","중"),L("強","强","High","強","강")});
        level.SelectedIndex=Math.Max(0,n);
        key.Items.Clear();
        key.Items.AddRange(new[]{L("F15（推薦）","F15（推荐）","F15 (recommended)","F15（推奨）","F15 (권장)"),"F13","F14","F16","F24",
            L("左 Ctrl","左 Ctrl","Left Ctrl","左 Ctrl","왼쪽 Ctrl"),L("左 Shift","左 Shift","Left Shift","左 Shift","왼쪽 Shift"),"Scroll Lock × 2","Num Lock × 2"});
        SelectKey(vk);
        theme.Items.Clear();
        theme.Items.AddRange(new[]{L("隨系統","跟随系统","System","システム設定","시스템 설정"),L("淺色模式","浅色模式","Light","ライト","라이트"),L("深色模式","深色模式","Dark","ダーク","다크")});
        theme.SelectedIndex=cfg.Theme;
        last="";
        RefreshControls();
    }
    static bool SystemDark(){
        try {return (int)Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize","AppsUseLightTheme",1)==0;}
        catch(Exception){return false;}
    }
    void ApplyTheme(){
        dark=cfg.Theme==2||(cfg.Theme==0&&SystemDark());
        BackColor=dark?Color.FromArgb(15,25,37):Color.FromArgb(239,244,248);
        ForeColor=dark?Color.WhiteSmoke:Ink;
        preferences.BackColor=options.BackColor=dark?Color.FromArgb(32,47,63):Color.White;
        foreach(Control c in options.Controls) if(c is Panel)c.BackColor=BackColor;
        foreach(var label in new[]{intervalTitle,unit,themeTitle,languageTitle})label.ForeColor=ForeColor;
        range.ForeColor=hint.ForeColor=dark?Color.LightSteelBlue:Muted;
        foreach(Control c in new Control[]{language,theme,key,level,seconds}){
            c.BackColor=dark?Color.FromArgb(49,67,87):Color.FromArgb(241,246,249);
            c.ForeColor=ForeColor;

        }
        closeSettings.BackColor=test.BackColor=capture.BackColor=dark?Color.FromArgb(33,77,83):Color.FromArgb(215,240,237);
        closeSettings.ForeColor=test.ForeColor=capture.ForeColor=dark?Color.Aquamarine:Color.FromArgb(0,95,90);
        Invalidate(true);
    }
}




// Keep the native keyboard-accessible menu and paint a compact outlined trigger.
class PaletteMenu:Button {
    public readonly System.Collections.ArrayList Items=new System.Collections.ArrayList();
    public event EventHandler SelectedIndexChanged;
    int index=-1;
    bool hover;
    public int SelectedIndex {
        get{return index;}
        set{
            index=value;
            Text=value<0?"":Items[value].ToString();
            Invalidate();
            if(SelectedIndexChanged!=null)SelectedIndexChanged(this,EventArgs.Empty);
        }
    }
    public PaletteMenu(){
        Cursor=Cursors.Hand;
        FlatStyle=FlatStyle.Flat;
        AccessibleRole=AccessibleRole.ComboBox;
    }
    protected override void OnMouseEnter(EventArgs e){base.OnMouseEnter(e);hover=true;Invalidate();}
    protected override void OnMouseLeave(EventArgs e){base.OnMouseLeave(e);hover=false;Invalidate();}
    protected override bool ProcessCmdKey(ref Message msg,Keys keys){
        if(keys==Keys.F4||keys==(Keys.Alt|Keys.Down)){PerformClick();return true;}
        if(keys==Keys.Down||keys==Keys.Up){
            SelectedIndex=Math.Max(0,Math.Min(Items.Count-1,index+(keys==Keys.Down?1:-1)));
            return true;
        }
        return base.ProcessCmdKey(ref msg,keys);
    }
    ContextMenuStrip current;
    bool closingClick;

    // WinForms dismisses a popup on mouse-down, before Button raises Click on mouse-up.
    // Consume only the click that closed this trigger, never the next keyboard action.
    protected override void OnMouseUp(MouseEventArgs e){
        try {base.OnMouseUp(e);}
        finally {closingClick=false;}
    }
    protected override void OnClick(EventArgs e){
        bool dismiss=closingClick && e is MouseEventArgs;
        closingClick=false;
        if(dismiss)return;
        if(current!=null){current.Close();return;}
        base.OnClick(e);
        var popup=CreatePopup();
        current=popup;
        popup.Closed+=delegate(object sender,ToolStripDropDownClosedEventArgs args){
            current=null;
            closingClick=args.CloseReason==ToolStripDropDownCloseReason.AppClicked
                && ClientRectangle.Contains(PointToClient(Control.MousePosition))
                && (Control.MouseButtons & MouseButtons.Left)!=0;
            if(IsHandleCreated&&!IsDisposed)BeginInvoke(new Action(popup.Dispose));
            else popup.Dispose();
        };
        popup.Show(this,new Point(0,Height+3));
    }
    // Match the actual trigger width after Windows has applied DPI scaling.
    ContextMenuStrip CreatePopup(){
        var popup=new ContextMenuStrip{Font=Font,BackColor=BackColor,ForeColor=ForeColor,
            MinimumSize=new Size(Width,0),MaximumSize=new Size(Width,0),Padding=new Padding(1),
            ShowImageMargin=false,ShowCheckMargin=false,Renderer=new MenuColors()};
        for(int j=0;j<Items.Count;j++){
            int choice=j;
            var item=new ToolStripMenuItem((choice==index?"✓   ":"     ")+Items[j]){
                AutoSize=false,Margin=Padding.Empty,Width=Width-2,Height=Height,ForeColor=ForeColor,BackColor=BackColor,
                TextAlign=ContentAlignment.MiddleLeft};
            item.Click+=delegate{SelectedIndex=choice;};
            popup.Items.Add(item);
        }
        return popup;
    }
    protected override void OnPaint(PaintEventArgs e){
        Graphics g=e.Graphics;
        g.Clear(Parent.BackColor);
        g.SmoothingMode=SmoothingMode.AntiAlias;
        int d=Height-4,x=Width-Height/2-4,y=Height/2;
        bool dark=Parent.BackColor.GetBrightness()<.5f;
        Color accent=dark?Color.LightSkyBlue:Color.FromArgb(14,90,160);
        Color ink=Enabled?ForeColor:(dark?Color.LightSlateGray:Color.Gray);
        bool active=Enabled&&(hover||Focused);
        using(var p=new GraphicsPath())
        using(var pen=new Pen(active?accent:dark?Color.SlateGray:Color.FromArgb(174,188,203),active?2:1)){
            p.AddArc(2,2,d,d,90,180);
            p.AddArc(Width-d-2,2,d,d,270,180);p.CloseFigure();
            if(active)using(var b=new SolidBrush(Color.FromArgb(24,accent)))g.FillPath(b,p);
            g.DrawPath(pen,p);
            pen.Color=Enabled?accent:ink;pen.Width=2;
            g.DrawLines(pen,new[]{new Point(x-5,y-2),new Point(x,y+3),new Point(x+5,y-2)});
        }
        TextRenderer.DrawText(g,Text,Font,new Rectangle(10,0,Width-42,Height),ink,
            TextFormatFlags.HorizontalCenter|TextFormatFlags.VerticalCenter|TextFormatFlags.EndEllipsis);
    }
    class MenuColors:ToolStripProfessionalRenderer {
        protected override void OnRenderMenuItemBackground(ToolStripItemRenderEventArgs e){
            using(var b=new SolidBrush(e.Item.Selected?ControlPaint.Dark(e.Item.BackColor,.08f):e.Item.BackColor))
                e.Graphics.FillRectangle(b,new Rectangle(Point.Empty,e.Item.Size));
        }
    }
}
