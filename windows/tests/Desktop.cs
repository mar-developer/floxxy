// Compiled separately on GitHub's Windows VM. All simulated input and screen
// capture live here, never in the app. Targets the inbox x64 .NET Framework.
using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;
using Microsoft.Win32;

static class Desktop {
    const string User = "user32.dll";
    const string Output = "windows-results";
    const string Frame = Output + "/frame.txt";
    const string Run = @"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run";
    static readonly Color Paper = Color.FromArgb(246, 244, 239);
    static readonly Color Ink = Color.FromArgb(52, 51, 49);
    static Form target;
    static Process app;
    static Size size;
    static Point click;
    static int clicks;
    static bool reverse;
    static string exe;

    // INPUT is 40 bytes on x64. Keyboard and mouse share the union at byte 8.
    [StructLayout(LayoutKind.Explicit, Size=40)]
    struct Input {
        [FieldOffset(0)] public uint type;
        [FieldOffset(8)] public int x;
        [FieldOffset(12)] public int y;
        [FieldOffset(16)] public int data;
        [FieldOffset(20)] public uint flags;
        [FieldOffset(8)] public ushort key;
        [FieldOffset(12)] public uint keyFlags;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct PointerInfo {
        public int cb, flags;
        public IntPtr handle;
        public Point position;
    }
    delegate bool Visit(IntPtr h, IntPtr param);
    [DllImport(User)] static extern bool SetProcessDpiAwarenessContext(IntPtr mode);
    [DllImport(User)] static extern uint SendInput(uint count, Input[] packets, int bytes);
    [DllImport(User)] static extern bool GetCursorInfo(ref PointerInfo info);
    [DllImport(User)] static extern bool GetClipCursor(out Rectangle clip);
    [DllImport(User)] static extern bool DrawIconEx(IntPtr dc,int x,int y,IntPtr icon,int w,int h,int step,IntPtr brush,int flags);
    [DllImport(User)] static extern bool EnumWindows(Visit fn,IntPtr param);
    [DllImport(User)] static extern int GetWindowThreadProcessId(IntPtr h,out int pid);
    [DllImport(User)] static extern int GetClassName(IntPtr h,StringBuilder text,int size);
    [DllImport("kernel32.dll")] static extern bool QueryProcessCycleTime(IntPtr process,out ulong cycles);
    [DllImport(User)] static extern bool GetWindowRect(IntPtr h,out Rectangle rect);
    [DllImport(User)] static extern int GetWindowLong(IntPtr h,int index);
    [DllImport(User,SetLastError=true)] static extern bool GetWindowDisplayAffinity(IntPtr h,out uint affinity);
    [DllImport(User)] static extern bool IsWindowVisible(IntPtr h);
    [DllImport(User)] static extern int RegisterWindowMessage(string name);
    [DllImport(User)] static extern IntPtr GetDlgItem(IntPtr h,int id);
    [DllImport(User)] static extern IntPtr SendMessage(IntPtr h,int msg,IntPtr w,IntPtr l);
    [DllImport(User)] static extern bool PostMessage(IntPtr h,int msg,IntPtr w,IntPtr l);
    [DllImport(User)] static extern IntPtr GetForegroundWindow();
    [DllImport(User)] static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr dst,int x,int y,int w,int h,IntPtr src,int sx,int sy,int op);

    static void Log(string text) {
        Console.WriteLine(text);
        File.AppendAllText(Output + "/results.txt",text + Environment.NewLine);
    }
    static void Require(bool ok,string why) {
        if (!ok) throw new Exception(why);
    }
    static void Pump(int ms) {
        var t=Stopwatch.StartNew();
        do { Application.DoEvents(); Thread.Sleep(5); } while (t.ElapsedMilliseconds<ms);
    }
    static void Wait(Func<bool> ready,string what) {
        var t=Stopwatch.StartNew();
        while (!ready()) {
            if (app!=null && app.HasExited) throw new Exception("App exited with " + app.ExitCode + " waiting for " + what);
            Require(t.ElapsedMilliseconds<8000,"Timed out waiting for " + what);
            Pump(20);
        }
    }
    static void Send(params Input[] events) {
        Require(SendInput((uint)events.Length,events,Marshal.SizeOf(typeof(Input)))==events.Length,"SendInput failed");
    }
    static void Move(int x,int y) {
        Send(new Input { x=(x*65536+32768)/size.Width, y=(y*65536+32768)/size.Height, flags=0x8001 });
    }
    static void Hotkey() {
        Send(new Input{type=1,key=17},new Input{type=1,key=18},new Input{type=1,key=16},new Input{type=1,key=70},
             new Input{type=1,key=70,keyFlags=2},new Input{type=1,key=16,keyFlags=2},
             new Input{type=1,key=18,keyFlags=2},new Input{type=1,key=17,keyFlags=2});
    }
    static IntPtr Window(string name) {
        IntPtr found=IntPtr.Zero;
        EnumWindows(delegate(IntPtr h,IntPtr param) {
            int pid;
            GetWindowThreadProcessId(h,out pid);
            if (pid!=app.Id) return true;
            var text=new StringBuilder(128);
            GetClassName(h,text,text.Capacity);
            if (name!=null && text.ToString()!="Floxxy."+name) return true;
            found=h;
            return false;
        },IntPtr.Zero);
        return found;
    }
    static bool Visible() {return IsWindowVisible(Window("Picture"));}
    static void Command(int id) {
        Require(PostMessage(Window("Host"),0x111,new IntPtr(id),IntPtr.Zero),"WM_COMMAND failed");
    }
    static Bitmap Shot(string name) {
        var image=new Bitmap(size.Width,size.Height);
        using (var src=Graphics.FromHwnd(IntPtr.Zero))
        using (var dst=Graphics.FromImage(image)) {
            IntPtr a=src.GetHdc(),b=dst.GetHdc();
            bool ok=BitBlt(b,0,0,size.Width,size.Height,a,0,0,0x40cc0020); // SRCCOPY | CAPTUREBLT
            dst.ReleaseHdc(b);src.ReleaseHdc(a);
            Require(ok,"Screen capture failed");
        }
        image.Save(Output+"/"+name+".png",ImageFormat.Png);
        return image;
    }
    static void Start(bool trace,bool isolated=true) {
        var info=new ProcessStartInfo(exe,trace?"--test-output "+Output:"");
        info.UseShellExecute=false;
        if (isolated) info.EnvironmentVariables["LOCALAPPDATA"]=Path.GetFullPath(Output+"/profile");
        app=Process.Start(info);
        Wait(Visible,"a visible picture");
        int style=GetWindowLong(Window("Picture"),-20);
        const int required=0x80000|0x20|0x8000000|0x80|0x8;
        Require((style&required)==required,"Missing layered, transparent, no-activate, tool or topmost style");
        Log("Started process "+app.Id+" with picture extended style 0x"+style.ToString("X"));
    }
    static void Reopen(string other=null) {
        using(var duplicate=Process.Start(new ProcessStartInfo(other??exe){UseShellExecute=false})) {
            Require(duplicate.WaitForExit(3000) && duplicate.ExitCode==0 && !app.HasExited,"Second instance did not yield");
        }
        Wait(()=>Visible() && IsWindowVisible(Window("Panel")) && GetDlgItem(Window("Panel"),300)!=IntPtr.Zero,
             "original process to show both chicken and picker after second launch");
        Log("Second instance exited, original showing the chicken and picker");
        Command(33);
        Wait(()=>Window("Panel")==IntPtr.Zero,"close reopened picker");
    }
    static void Stop(bool kill) {
        if (kill) app.Kill(); else Command(15);
        Require(app.WaitForExit(6000),"Process did not exit");
        if (!kill) Require(app.ExitCode==0,"Unexpected quit code "+app.ExitCode);
        Pump(250);
        Require(Window(null)==IntPtr.Zero,"A top-level window survived exit");
        Log((kill?"Forced termination":"Quit")+" left no top-level windows owned by PID "+app.Id);
    }
    static bool Near(int a,int b) {return Math.Abs(a-b)<=2;}
    // Allow the app to atomically replace the trace during a read.
    static string[] ReadFrame() {
        using(var f=new FileStream(Frame,FileMode.Open,FileAccess.Read,FileShare.ReadWrite|FileShare.Delete))
        using(var r=new StreamReader(f)) return r.ReadToEnd().Split(' ');
    }
    static void Hold(bool enabled) {
        Require(PostMessage(Window("Host"),0x8002,new IntPtr(enabled?1:0),IntPtr.Zero),"Frame hold failed");
        Wait(()=>File.Exists(Output+"/holding")==enabled,"frame hold acknowledgement");
    }
    static uint Affinity(IntPtr window) {
        uint value;
        Require(GetWindowDisplayAffinity(window,out value),"GetWindowDisplayAffinity failed: "+Marshal.GetLastWin32Error());
        return value;
    }
    static void CheckExcluded(int left,int top,int w,int h) {
        var picture=Window("Picture");
        Rectangle r;
        Require(IsWindowVisible(picture) && GetWindowLong(picture,-21)>0,"No visible, uploaded picture");
        Require(GetWindowRect(picture,out r) && r.X==left && r.Y==top && r.Width==left+w && r.Height==top+h,
                "Held window does not match the reference frame");
        uint affinity=Affinity(picture);
        Log("Visible layered picture, default affinity 0x"+affinity.ToString("X"));
        using(var image=Shot("screenshots-off")) {
            Require(affinity==0x11,"Expected WDA_EXCLUDEFROMCAPTURE");
            for(int j=0;j<h;++j) for(int i=0;i<w;++i) {
                Color c=image.GetPixel(left+i,top+j);
                Require(c.ToArgb()==Paper.ToArgb(),"Expected background under excluded picture, got "+c);
            }
        }
        Log("Only background in the entire "+w+"x"+h+" picture rectangle");
        // Keep this frame frozen. The regular pixel comparison below must
        // now see the same chicken on the same window, without a redraw.
        Command(19);
        Wait(()=>Affinity(picture)==0,"WDA_NONE after opting in");
        Pump(200);
        Require(Window("Picture")==picture && Visible(),"Toggling screenshots replaced or hid the picture");
    }
    static Point covered;
    static Point CheckPicture(int x,int y,string name) {
        var timer=Stopwatch.StartNew();
        Move(x,y);
        Wait(delegate {
            if (!File.Exists(Frame)) return false;
            string[] f=ReadFrame();
            return f[4]==x.ToString() && f[5]==y.ToString();
        },"a frame at "+x+","+y);
        Log(name+" observed input after "+timer.ElapsedMilliseconds+" ms");
        Require(timer.ElapsedMilliseconds<1000,"Move was not observed until the two-second rest expired");
        Pump(720);
        Hold(true);
        Pump(80);
        string[] frame=ReadFrame();
        int left=int.Parse(frame[0]),top=int.Parse(frame[1]),w=int.Parse(frame[2]),h=int.Parse(frame[3]);
        byte[] pixels=File.ReadAllBytes(Output+"/picture.bgra");
        Require(pixels.Length==w*h*4,"Bad reference dimensions");
        if(name=="first") CheckExcluded(left,top,w,h);
        Require(Affinity(Window("Picture"))==0,"Picture excluded after opting in");
        int opaque=0,clear=0,best=int.MaxValue;
        using (var image=Shot(name)) {
            for(int j=0;j<h;++j) for(int i=0;i<w;++i) {
                Color c=image.GetPixel(left+i,top+j);
                int offset=(j*w+i)*4;
                int alpha=pixels[offset+3];
                if(i==0 || j==0 || i==w-1 || j==h-1) Require(alpha==0,"Picture has no clear margin");
                if (alpha==255) {
                    ++opaque;
                    int distance=Math.Abs(i-w/2)+Math.Abs(j-h/2);
                    if (distance<best) {best=distance;covered=new Point(left+i,top+j);}
                }
                if (alpha==0) ++clear;
                Require(Near(c.B,pixels[offset]+Paper.B*(255-alpha)/255)
                     && Near(c.G,pixels[offset+1]+Paper.G*(255-alpha)/255)
                     && Near(c.R,pixels[offset+2]+Paper.R*(255-alpha)/255),
                     "Mismatch at "+(left+i)+","+(top+j)+" observed "+c+" alpha "+alpha);
            }
            Require(opaque>0 && clear>0 && opaque+clear<w*h,"Expected opaque, transparent and blended pixels");
        }
        Log(name+" matched "+w+"x"+h+" at "+left+","+top+" ("+opaque+" opaque and "+clear+" clear), pointer "+x+","+y);
        return new Point(left,top);
    }
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode)]
    static extern int GetPackageFullName(IntPtr process,ref int length,StringBuilder name);

    // Drive the normal menu commands, then verify what the native controls
    // actually expose to a user. No test switches in either production app.
    static void CheckSelection(int chicken,int sizeId,string name,bool change=false) {
        OpenTray();
        if(change) Command(sizeId);
        Wait(()=>Checked(sizeId),"size "+sizeId);
        Command(11);
        Wait(()=>GetDlgItem(Window("Panel"),chicken)!=IntPtr.Zero,"chicken picker");
        CheckName(chicken,name);
        if(change) Command(chicken);
        Wait(()=>Checked(chicken),"selected "+name);
        Command(33);
        Wait(()=>Window("Panel")==IntPtr.Zero,"close picker");
        Log("Confirmed "+name+" and "+new[]{"Small","Medium","Large"}[sizeId-20]);
    }

    static void CheckStore(string expected) {
        int length=512;
        var name=new StringBuilder(length);
        Require(GetPackageFullName(app.Handle,ref length,name)==0 && name.ToString()==expected,
                "Missing package identity: "+name);
        var copies=Process.GetProcessesByName("Floxxy");
        try {
            Require(copies.Length==1 && copies[0].Id==app.Id,"Expected exactly one Floxxy");
        } finally {
            foreach(var copy in copies) copy.Dispose();
        }
        Log("Only running copy: "+name);
    }

    static void StoreTest(string[] args) {
        Move(90,640); Pump(200);
        if(args[1]=="store-slow-exit") {
            using(var host=Process.Start(new ProcessStartInfo(args[2]){UseShellExecute=false})) {
                app=host;
                Wait(()=>Window("Host")!=IntPtr.Zero,"slow free host");
                var timer=Stopwatch.StartNew();
                Start(false,false);
                Require(host.HasExited && host.ExitCode==0 && timer.ElapsedMilliseconds>=2900,
                        "Store did not wait for the slow host");
                Log("Store picture appeared after the three-second quit in "+timer.ElapsedMilliseconds+" ms");
            }
            CheckStore(args[3]);
            Stop(false);
            return;
        }
        if(args[1]=="store-fallback") {
            exe=args[2];
            Start(false,false);
            Reopen(args[0]);
            Stop(false);
            return;
        }
        if(args[1]=="store-takeover") {
            exe=args[2];
            Start(false,false);
            CheckSelection(300,21,"Ruby");
            CheckSelection(301,22,"Rusty",true);
            using(var free=app) {
                exe=args[0];
                Start(false,false);
                Require(free.HasExited && free.ExitCode==0,"Free copy did not quit normally");
                Log("Free PID "+free.Id+" exited normally before the Store picture appeared");
            }
            CheckStore(args[3]);
            CheckSelection(301,22,"Rusty");
            Reopen(); // Store over Store keeps the original process.
            CheckStore(args[3]);
            Stop(false);
            return;
        }
        Start(false,false);
        CheckStore(args[3]);
        if(args[1]=="store-blocked") {
            OpenTray();
            Require(Checked(21),"Expected default Medium after import failed");
            Stop(false);
            return;
        }
        if(args[1]=="store-import") {
            Require(Affinity(Window("Picture"))==0,"Store did not import the screenshot setting");
            OpenTray();
            CheckName(19,"Show in screenshots");
            Require(Checked(19),"Imported switch is off");
            Command(33);
            Wait(()=>Window("Panel")==IntPtr.Zero,"close Store menu");
        }
        if(args[1]=="store-migrated" || args[1]=="store-import") {
            CheckSelection(301,22,"Rusty");
            Stop(false);
            return;
        }
        if(args[1]=="store-alone") {
            CheckSelection(302,20,"Penny");
            Stop(false);
            return;
        }
        Require(args[1]=="store","Unexpected Store test mode");
        Reopen(args[2]);
        CheckStore(args[3]);
        OpenTray();
        CheckName(13,"Start with Windows");
        CheckName(19,"Show in screenshots");
        Require(!Checked(19) && Affinity(Window("Picture"))==0x11,"Old free profile did not default to exclusion");
        Command(19);
        Wait(()=>Checked(19) && Affinity(Window("Picture"))==0,"include Store pictures");
        Require(!Checked(13),"Store startup unexpectedly enabled");
        Require(Checked(22),"Wrong size after migration");
        Command(302);
        Command(20);
        Wait(()=>Checked(20),"Store size change");
        Command(14);
        Wait(()=>GetDlgItem(Window("Panel"),18)!=IntPtr.Zero,"Privacy in About");
        Pump(500);
        CheckName(16,"floxxy.reymar.app");CheckName(18,"Privacy");
        Require(GetDlgItem(Window("Panel"),17)==IntPtr.Zero,"Store has an update link");
        CheckCaption("store-about");
        Command(33); Wait(()=>Window("Panel")==IntPtr.Zero,"close About");
        OpenTray();
        Command(13); Wait(()=>Checked(13),"enable StartupTask");
        Stop(false);
        Start(false,false);
        OpenTray(); Require(Checked(13),"StartupTask did not stay enabled");
        Require(Checked(19) && Affinity(Window("Picture"))==0,"Store did not remember screenshots");
        Command(13); Wait(()=>!Checked(13),"disable StartupTask");
        Log("StartupTask off by default, enabled across restart, then disabled");
        Stop(false);
    }

    static void ScreenTest() {
        int y=size.Height/2,x=size.Width*2/3;
        string preferences=Output+"/profile/Floxxy/settings.txt";
        Directory.CreateDirectory(Path.GetDirectoryName(preferences));
        File.WriteAllText(preferences,"volume=75\npaused=true\n");
        Move(size.Width/3,y); Pump(250);
        SetForegroundWindow(target.Handle); Pump(200);
        Start(true);
        Require(File.ReadAllText(preferences)=="volume=75\n","Old pause preference was not cleared correctly");
        Log("Started visible and removed the saved pause without changing volume");
        Require(GetForegroundWindow()==target.Handle,"Overlay stole focus");
        int taskbar=RegisterWindowMessage("TaskbarCreated");
        Require(taskbar!=0 && PostMessage(Window("Host"),taskbar,IntPtr.Zero,IntPtr.Zero),"TaskbarCreated failed");
        Wait(()=>File.Exists(Output+"/taskbar.txt"),"TaskbarCreated handler");
        Require(!app.HasExited && Visible(),"TaskbarCreated closed the app");
        Log("TaskbarCreated processed with existing tray icon, picture still visible");
        var first=CheckPicture(size.Width/3,y,"first");
        Hold(false);
        var second=CheckPicture(x,y,"second");
        Require(second.X>first.X,"Picture did not follow horizontal input");
        // A real chicken can stand beside the pointer. Use an opaque pixel
        // of its actual image, with the app holding that frame for the click.
        Move(covered.X,covered.Y);
        Send(new Input{flags=2},new Input{flags=4});
        Wait(()=>clicks==1,"underlying mouse click");
        Require(click==covered,"Underlying click in wrong position");
        Pump(100);
        using (var image=Shot("click")) {
            Require(image.GetPixel(40,40).ToArgb()==Ink.ToArgb(),"Click indicator missing from underlying window");
        }
        Log("Underlying window received one click at "+click+" and painted the indicator");
        // The perimeter was verified fully transparent in CheckPicture.
        var corner=new Point(second.X,second.Y);
        Move(corner.X,corner.Y);
        Send(new Input{flags=2},new Input{flags=4});
        Wait(()=>clicks==2,"click through clear margin");
        Require(click==corner,"Transparent click in wrong position");
        Log("Underlying window received a click through the transparent corner at "+click);
        Hold(false);
        Send(new Input{flags=0x800,data=120});
        Wait(()=>File.Exists(Output+"/press.txt") && File.Exists(Output+"/wheel.txt"),"raw click and wheel");
        Require(File.ReadAllText(Output+"/press.txt")=="1" && File.ReadAllText(Output+"/wheel.txt")=="1","Wrong raw mouse values");
        Log("Raw input recorded left down and +1 wheel notch");
        Hotkey(); Wait(()=>!Visible(),"pause hotkey");
        Hotkey(); Wait(Visible,"resume hotkey");
        Require(Affinity(Window("Picture"))==0,"Resumed picture ignored screenshot setting");
        Log("Ctrl+Alt+Shift+F removed and restored the picture");
        Move(80,size.Height-100); Pump(750);
        // Send the shell's context-menu notification to the tray callback.
        Require(PostMessage(Window("Host"),0x8001,new IntPtr(400|(500<<16)),new IntPtr(0x1007b)),"Menu callback failed");
        Pump(350); Shot("menu").Dispose();
        IntPtr host = Window("Host");
        int beforeMove=GetWindowLong(host,-21);
        Move(730,y);Pump(350);
        int advanced=GetWindowLong(host,-21)-beforeMove;
        Require(advanced>1 && IsWindowVisible(Window("Panel")),"Tray panel stalled the simulation");
        Log("Steps with tray panel open during pointer move "+advanced);
        Send(new Input{type=1,key=27},new Input{type=1,key=27,keyFlags=2});
        Pump(200);
        Command(11); Wait(()=>IsWindowVisible(Window("Panel")),"picker");
        Pump(450); Shot("picker").Dispose();
        string before=File.ReadAllText(preferences);
        Require(PostMessage(GetDlgItem(Window("Panel"),301),0xf5,IntPtr.Zero,IntPtr.Zero),"Picker button click failed");
        Pump(350);
        Require(before!=File.ReadAllText(preferences),"Selection was not saved");
        Log("Picker button changed the saved selection");
        ControlsTest();
        Command(14); Wait(()=>IsWindowVisible(Window("Panel")),"About");
        Pump(300); Shot("about").Dispose();
        CheckName(16,"floxxy.reymar.app");CheckName(18,"Privacy");CheckName(17,"Check for updates");
        Point close=Midpoint(33);
        Move(close.X,close.Y);Pump(180);
        Send(new Input{flags=2});Pump(100);
        int steps=GetWindowLong(host,-21);
        Pump(350);
        Require(GetWindowLong(host,-21)>steps,"Holding Close stopped the simulation");
        Send(new Input{flags=4});Wait(()=>Window("Panel")==IntPtr.Zero,"close button");
        OpenTray();
        Point slider=Midpoint(32);
        Move(slider.X,slider.Y);Pump(150);
        Send(new Input{flags=2});Pump(70);
        Stop(false);
        Send(new Input{flags=4});
        Require(File.ReadAllText(preferences).Contains("volume=50"),"Quit did not flush pending volume");
        Log("Close button stayed responsive and Quit saved pending slider volume");
        Shot("quit").Dispose();
        Start(false);
        Require(Affinity(Window("Picture"))==0,"Free copy did not remember screenshots");
        Hotkey(); Wait(()=>!Visible(),"pause before second launch");
        Reopen();
        Command(12); Wait(()=>!Visible(),"pause before quitting");
        Stop(false);
        Require(!File.ReadAllText(preferences).Contains("paused="),"Quit saved pause");
        Start(false);
        Log("Chicken visible after quitting while paused");
        Stop(false);
    }
    static void OpenTray() {
        Require(PostMessage(Window("Host"),0x8001,new IntPtr(512|(510<<16)),new IntPtr(0x1007b)),"Tray notification failed");
        Wait(()=>IsWindowVisible(Window("Panel")),"tray panel");
        Pump(400);
    }
    static void ThemeTest(string theme) {
        Environment.SetEnvironmentVariable("DESKTOP_TEST_THEME",theme);
        Environment.SetEnvironmentVariable("DESKTOP_CAPTURE",Output);
        Move(90,640);Pump(300);Start(false);Pump(500);
        OpenTray();
        using(var a=Shot(theme+"-tray")){
            reverse=true; target.Invalidate();Pump(500);
            Rectangle tray;
            Require(GetWindowRect(Window("Panel"),out tray),"No tray rectangle");
            using(var b=Shot(theme+"-tray-reversed")){
                int changes=0,total=0;
                for(int x=tray.X+10;x<tray.Width-10;++x)
                for(int y=tray.Y+10;y<tray.Height-10;++y){
                    ++total;
                    if(a.GetPixel(x,y)!=b.GetPixel(x,y))++changes;
                }
                Log(theme+" panel when background switched: "+changes+" changed interior pixels of "+total);
                Log("Tray surface sample "+a.GetPixel(tray.X+15,tray.Y+10)+" reversed "+b.GetPixel(tray.X+15,tray.Y+10));
            }
            reverse=false;target.Invalidate();Pump(300);
        }
        Command(11); Pump(700); CheckCaption(theme+"-picker");
        Command(14); Pump(600); CheckCaption(theme+"-about");
        Stop(false);
    }
    static void CheckCaption(string name) {
        Rectangle r;
        Require(GetWindowRect(Window("Panel"),out r),"No window for "+name);
        using(var image=Shot(name)){
            // Sample the empty left margin. A caption band would show up
            // as a step in shade across the former non-client boundary.
            Color top=image.GetPixel(r.X+6,r.Y+26);
            Color body=image.GetPixel(r.X+6,r.Y+37);
            Log(name+" caption "+top+" body "+body);
            Require(Near(top.R,body.R) && Near(top.G,body.G) && Near(top.B,body.B),"Caption colour step for "+name);
        }
    }
    [DllImport("oleacc.dll")] static extern int AccessibleObjectFromWindow(
        IntPtr window, uint objectId, ref Guid iid, [MarshalAs(UnmanagedType.Interface)] out Accessibility.IAccessible accessible);
    static void CheckName(int id,string expected){
        var iid=typeof(Accessibility.IAccessible).GUID;
        Accessibility.IAccessible obj;
        int hr=AccessibleObjectFromWindow(GetDlgItem(Window("Panel"),id),0xfffffffc,ref iid,out obj);
        Marshal.ThrowExceptionForHR(hr);
        string name=obj.get_accName(0);
        Log("Accessible name "+id+" = "+name);
        Require(name!=null && name.StartsWith(expected,StringComparison.Ordinal),"Wrong accessible name for "+expected);
    }
    static Point Midpoint(int id){
        Rectangle r;
        Require(GetWindowRect(GetDlgItem(Window("Panel"),id),out r),"Control missing "+id);
        return new Point((r.X+r.Width)/2,(r.Y+r.Height)/2);
    }
    static bool Checked(int id) {
        return SendMessage(GetDlgItem(Window("Panel"),id),0xf0,IntPtr.Zero,IntPtr.Zero).ToInt32()==1;
    }
    static void Key(ushort key){
        Send(new Input{type=1,key=key},new Input{type=1,key=key,keyFlags=2});
        Pump(140);
    }
    static void ControlsTest(){
        OpenTray();
        // Explorer takes focus on press and sends the click on release.
        Require(PostMessage(Window("Panel"),6,IntPtr.Zero,IntPtr.Zero),"Cannot post deactivation");
        Pump(160);
        Require(PostMessage(Window("Host"),0x8001,new IntPtr(512|(510<<16)),new IntPtr(0x10400)),"Second tray callback failed");
        Pump(300);
        Require(Window("Panel")==IntPtr.Zero,"Second click reopened tray panel");
        Log("Tray remained dismissed after focus loss and second click");
        OpenTray();
        CheckName(32,"Volume");CheckName(10,"Sounds");CheckName(13,"Start with Windows");
        CheckName(19,"Show in screenshots");
        Require(Checked(19),"Screenshot switch is off");
        Point toggle=Midpoint(19);
        Move(toggle.X,toggle.Y);Pump(120);
        Send(new Input{flags=2},new Input{flags=4});
        Wait(()=>!Checked(19) && Affinity(Window("Picture"))==0x11,"exclude pictures on click");
        Pump(300);
        using(var menu=Shot("menu-default")) {
            Point sound=Midpoint(10);
            Require(menu.GetPixel(sound.X,sound.Y).ToArgb()!=Paper.ToArgb(),"Tray menu excluded");
        }
        Send(new Input{flags=2},new Input{flags=4});
        Wait(()=>Checked(19) && Affinity(Window("Picture"))==0,"include pictures on click");
        Point level=Midpoint(32);
        Move(level.X+50,level.Y);Pump(150);
        Send(new Input{flags=2});Pump(70);
        Move(level.X,level.Y);Pump(100);
        Send(new Input{flags=4});Pump(200);
        string prefs=Output+"/profile/Floxxy/settings.txt";
        Require(File.ReadAllText(prefs).Contains("volume=50"),"Volume drag did not save the midpoint");
        Send(new Input{flags=0x800,data=120});Pump(500);
        Require(File.ReadAllText(prefs).Contains("volume=55"),"Wheel volume was not saved");
        Key(36);Pump(300);Require(File.ReadAllText(prefs).Contains("volume=0"),"Home volume was not saved");
        Key(35);Key(33);Pump(300);Require(File.ReadAllText(prefs).Contains("volume=90"),"Page volume was not saved");
        Key(34);Pump(300);Require(File.ReadAllText(prefs).Contains("volume=100"),"End volume was not saved");
        Log("Wheel, Home, End and Page volume changes persisted");
        Point pick=Midpoint(11);
        Move(pick.X,pick.Y);Pump(150);Send(new Input{flags=2});Pump(80);
        Move(level.X,level.Y);Pump(80);Send(new Input{flags=4});Pump(150);
        Require(GetDlgItem(Window("Panel"),32)!=IntPtr.Zero,"Dragging off still chose the item");
        Move(pick.X,pick.Y);Pump(100);Send(new Input{flags=2},new Input{flags=4});
        Wait(()=>GetDlgItem(Window("Panel"),300)!=IntPtr.Zero,"picker from real click");
        Pump(500);
        CheckName(300,"Ruby");CheckName(33,"Close");
        Require(Checked(301),"Saved chicken not exposed as checked");
        Key(37);Key(32);
        Require(Checked(300) && !Checked(301),"Left and Space did not select Ruby");
        if(GetDlgItem(Window("Panel"),303)!=IntPtr.Zero){
            Key(40);Key(13);
            Require(Checked(303),"Down and Return did not select the next breed");
            Key(38);Key(13);
        }
        Log("Slider midpoint, cancelled press, picker click, radio states, arrows, Space and Return passed");
        Rectangle start,end;
        IntPtr panel=Window("Panel");
        Require(GetWindowRect(panel,out start),"Missing picker");
        int x=start.X+110,y=start.Y+15;
        Move(x,y);Pump(300);Send(new Input{flags=2});Pump(80);
        int initial=GetWindowLong(Window("Picture"),-21);
        for(int i=1;i<=18;++i){ Move(x+i*6,y+i);Pump(22); }
        int uploads=GetWindowLong(Window("Picture"),-21)-initial;
        Require(GetWindowRect(panel,out end),"Lost picker");
        Send(new Input{flags=4});Pump(200);
        Log("During title drag: panel delta "+(end.X-start.X)+" px, uploads "+uploads);
        Require(end.X-start.X>50 && uploads>1,"Title drag or picture updates stalled");
        Key(27);Wait(()=>Window("Panel")==IntPtr.Zero,"Escape");
    }
    static void Background(Graphics g,bool dark){
        g.Clear(dark?Color.FromArgb(33,35,36):Color.FromArgb(231,226,211));
        using(var green=new SolidBrush(dark?Color.FromArgb(59,90,74):Color.FromArgb(157,183,154)))
        using(var blue=new SolidBrush(dark?Color.FromArgb(58,75,96):Color.FromArgb(142,167,186)))
        using(var orange=new SolidBrush(dark?Color.FromArgb(123,74,50):Color.FromArgb(211,166,111)))
        using(var sheet=new SolidBrush(dark?Color.FromArgb(44,45,48):Color.FromArgb(251,250,247)))
        using(var line=new SolidBrush(dark?Color.FromArgb(85,87,92):Color.FromArgb(207,203,194))){
            g.FillEllipse(green,-120,-110,720,740);g.FillEllipse(blue,240,350,640,570);
            g.FillEllipse(orange,490,-100,620,730);
            for(int i=0;i<3;i++){
                int x=62+i*238,y=113+i*130;
                g.FillRectangle(sheet,x,y,416,220);
                for(int j=0;j<8;j++)g.FillRectangle(line,x+24,y+24+j*23,j==0?136:362-(j*37)%101,j==0?13:8);
            }
        }
    }
    static string Snapshot(string stage) {
        var p=new PointerInfo{cb=Marshal.SizeOf(typeof(PointerInfo))};
        Require(GetCursorInfo(ref p) && p.flags==1,"System pointer not visible at "+stage);
        Rectangle clip;
        Require(GetClipCursor(out clip),"GetClipCursor failed");
        string shape;
        using(var image=new Bitmap(64,64))
        using(var g=Graphics.FromImage(image))
        using(var stream=new MemoryStream()) {
            g.Clear(Paper);
            IntPtr dc=g.GetHdc();
            bool ok=DrawIconEx(dc,0,0,p.handle,64,64,0,IntPtr.Zero,3);
            g.ReleaseHdc(dc);
            Require(ok,"Unable to read pointer image");
            image.Save(stream,ImageFormat.Png);
            File.WriteAllBytes(Output+"/pointer-"+stage+".png",stream.ToArray());
            shape=Convert.ToBase64String(stream.ToArray());
        }
        object login=Registry.GetValue(Run,"Floxxy",null);
        string path=Output+"/profile/Floxxy/settings.txt";
        string settings=File.Exists(path)?File.ReadAllText(path):"missing";
        string state="visible handle "+p.handle+" at "+p.position+" clip "+clip+" login "+(login??"absent");
        Log(stage+" "+state);
        return state+shape+settings;
    }
    static void Measure(bool moving,bool picker) {
        var picture=Window("Picture");
        int minX=int.MaxValue,maxX=int.MinValue;
        ulong startCycles,endCycles;
        IntPtr panel=Window("Panel");
        int uploads=GetWindowLong(picture,-21);
        int paints=picker?GetWindowLong(panel,-21):0;
        var intervals=new System.Collections.Generic.List<long>();
        var gaps=new System.Collections.Generic.List<long>();
        IntPtr host=Window("Host");
        int steps=GetWindowLong(host,-21),last=steps;
        long previous=0,prior=0;
        int count=uploads;
        app.Refresh();
        Require(QueryProcessCycleTime(app.Handle,out startCycles),"Cannot read starting cycle count");
        TimeSpan start=app.TotalProcessorTime;
        var time=Stopwatch.StartNew();
        int samples=0;
        while(time.ElapsedMilliseconds<(picker?20000:45000)) {
            if (moving) {
                // Give the chicken room to change direction and run. It
                // deliberately stops short of the pointer on each approach.
                double phase=time.Elapsed.TotalSeconds*2;
                Move((int)(size.Width*(0.5+0.36*Math.Sin(phase))),size.Height/2);
            }
            Pump(15);
            Rectangle bounds;
            Require(GetWindowRect(picture,out bounds),"Picture disappeared during measurement");
            int step=GetWindowLong(host,-21);
            if(step!=last){
                long at=time.ElapsedMilliseconds;
                gaps.Add(at-prior);prior=at;last=step;
            }
            int now=GetWindowLong(picture,-21);
            if (now!=count) {
                long at=time.ElapsedMilliseconds;
                intervals.Add(at-previous);
                previous=at; count=now;
            }
            minX=Math.Min(minX,bounds.X);
            maxX=Math.Max(maxX,bounds.X);
            ++samples;
        }
        app.Refresh();
        Require(QueryProcessCycleTime(app.Handle,out endCycles),"Cannot read ending cycle count");
        double cpu=(app.TotalProcessorTime-start).TotalMilliseconds;
        double elapsed=time.Elapsed.TotalMilliseconds;
        Log(String.Format("{0}: {1} samples, {2:F3} ms CPU / {3:F3} ms wall = {4:F3}% of one logical processor. End working set {5} bytes, private {6} bytes.",
            picker?"Moving with picker":moving?"Moving":"Resting",samples,cpu,elapsed,cpu*100/elapsed,app.WorkingSet64,app.PrivateMemorySize64));
        Log("Process cycles "+(endCycles-startCycles)+", observed picture x "+minX+" to "+maxX);
        Require(count>uploads,"No changed pixel uploads during measurement");
        Require(last>steps,"Simulation did not advance");
        gaps.Sort();
        Log("Simulation steps "+(last-steps)+", sampled gap p95 "+gaps[gaps.Count*95/100]+" ms, max "+gaps[gaps.Count-1]+" ms");
        intervals.Sort();
        Log("Successful picture uploads "+(count-uploads)+", sampled gap p95 "+intervals[intervals.Count*95/100]+" ms, max "+intervals[intervals.Count-1]+" ms");
        if (picker) {
            int redraws=GetWindowLong(panel,-21)-paints;
            Log("Picker paints "+redraws);
            Require(redraws>0,"Picker never painted");
        }
        if (moving) Require(maxX-minX>size.Width/4,"Picture travelled "+(maxX-minX)+" pixels, expected more than "+size.Width/4);
    }
    static void EndAndCompare(string scenario,string baseline,Bitmap desktop) {
        Require(Visible() && Affinity(Window("Picture"))==0,"No capturable picture before kill");
        bool duringMatches=Snapshot("during-"+scenario)==baseline;
        Shot("before-kill-"+scenario).Dispose();
        Stop(true);
        bool afterMatches=Snapshot("after-"+scenario)==baseline;
        // Preserve both samples even on failure. A later match can help
        // explain a transient busy pointer, but never erases the mismatch.
        if(!duringMatches || !afterMatches){
            Pump(1000);
            Log("One second later, state matches baseline: "+(Snapshot("later-"+scenario)==baseline));
        }
        using(var image=Shot("after-kill-"+scenario)) {
            int changed=0;
            for(int i=0;i<size.Width;++i) for(int j=0;j<size.Height;++j)
                if(image.GetPixel(i,j)!=desktop.GetPixel(i,j)) ++changed;
            Log(scenario+" after termination, desktop pixels changed "+changed+" / "+size.Width*size.Height);
            Require(changed==0,"Stale desktop pixels after "+scenario);
        }
        Require(duringMatches,"State changed before "+scenario);
        Require(afterMatches,"State changed after "+scenario);
    }
    // Size the real client and preview buffers in device pixels. This
    // doesn't change Windows DPI. The lower rows may extend off-screen.
    static void ProfileTurns() {
        Environment.SetEnvironmentVariable("DESKTOP_TEST_ANIMATE","1");
        Environment.SetEnvironmentVariable("DESKTOP_CAPTURE",Output);
        foreach(int scale in new[]{100,150,200}){
            Environment.SetEnvironmentVariable("DESKTOP_TEST_SCALE",scale.ToString());
            Start(false);
            Command(11);
            Wait(()=>IsWindowVisible(Window("Panel")),"picker for timing");
            var time=Stopwatch.StartNew();
            while(time.ElapsedMilliseconds<8300){
                Move((int)(size.Width*(0.5+0.22*Math.Sin(4*time.Elapsed.TotalSeconds))),size.Height/2);
                Pump(15);
            }
            Stop(false);
            var rows=File.ReadAllLines(Output+"/turn-"+scale+".csv");
            int first=0,next=0,steps=0,stamped=0;
            ulong previous=0;
            foreach(var row in rows){
                if(row.StartsWith("step,")){
                    ++steps;
                    ulong refresh=ulong.Parse(row.Split(',')[6]);
                    if(refresh!=0) {
                        Require(refresh!=previous,"Two steps in the same refresh");
                        ++stamped;
                    }
                    previous=refresh;
                }
                if(!row.StartsWith("preview,")) continue;
                long us=long.Parse(row.Split(',')[1]);
                if(us<4000000) ++first; else if(us<8000000) ++next;
            }
            Log("Desktop steps "+steps+", with DWM refresh numbers "+stamped);
            Log("Picker "+scale+"%, full sets painted in first and second four seconds: "+first+", "+next);
            Require(first>=60 && next>=60,"Picker below 15 complete sets per second");
        }
    }
    static void KillTest() {
        int x=size.Width/2,y=size.Height/2;
        Move(x,y); Pump(400);
        var before=Snapshot("before");
        using(var desktop=Shot("desktop")){
            Start(false); Pump(400);
            Require(Snapshot("during")==before,"Pointer, login or preferences changed at launch");
            Reopen();
            // Keep this before/during/after comparison local to the exit.
            // Long-running profiling has its own independent sessions below.
            Pump(1800);
            EndAndCompare("rest",before,desktop);
            foreach(string scenario in new[]{"chase","tray","picker"}){
                // Server defaults to reduced motion. Exercise all twelve
                // moving previews without changing any system settings.
                if(scenario=="picker") {
                    Environment.SetEnvironmentVariable("DESKTOP_TEST_ANIMATE","1");
                    Log("Full picker motion requested for this process");
                }
                Start(false); Pump(400);
                if (scenario=="chase") {
                    Move(90,90); Pump(900);
                    Move(x,y); Pump(70);
                } else if (scenario=="tray"){
                    OpenTray();
                } else {
                    Command(11);Wait(()=>IsWindowVisible(Window("Panel")),"picker");
                    Pump(500);
                    Require(IsWindowVisible(Window("Panel")),"Picker vanished before termination");
                }
                EndAndCompare(scenario,before,desktop);
            }
        }
        Log("Pointer image, handle, visibility, position, clipping, Run entry and settings matched across the kill tests");
    }
    static void ProfileCost() {
        int x=size.Width/2,y=size.Height/2;
        Move(x,y);Pump(400);
        var baseline=Snapshot("profile-before");
        Start(false);Pump(400);
        Measure(true,false);
        Move(x,y);Pump(1200);
        Measure(false,false);
        bool rest=Snapshot("profile-rest")==baseline;
        Stop(false);
        Environment.SetEnvironmentVariable("DESKTOP_TEST_ANIMATE","1");
        Start(false);Pump(400);
        Command(11);Wait(()=>IsWindowVisible(Window("Panel")),"picker for CPU sample");
        Pump(500);
        Measure(true,true);
        Move(x,y);Pump(250);
        Require(IsWindowVisible(Window("Panel")),"Picker vanished during measurement");
        bool picker=Snapshot("profile-picker")==baseline;
        Stop(false);
        bool after=Snapshot("profile-after")==baseline;
        Log("Long profile state vs initial sample: rest "+rest+", picker "+picker+", after Quit "+after);
    }
    [STAThread]
    static int Main(string[] args) {
        if (Environment.GetEnvironmentVariable("GITHUB_ACTIONS")!="true") return 2;
        Directory.CreateDirectory(Output);
        try {
            Thread.CurrentThread.CurrentCulture=System.Globalization.CultureInfo.InvariantCulture;
            exe=Path.GetFullPath(args[0]);
            SetProcessDpiAwarenessContext(new IntPtr(-4));
            size=Screen.PrimaryScreen.Bounds.Size;
            Log("Primary screen "+size+", runner "+Environment.GetEnvironmentVariable("ImageOS"));
            target=new Form { FormBorderStyle=FormBorderStyle.None, StartPosition=FormStartPosition.Manual,
                Bounds=new Rectangle(Point.Empty,size), BackColor=Paper, Text="Floxxy screen test" };
            target.MouseClick+=(sender,e)=>{click=e.Location; ++clicks; target.Invalidate();};
            target.Paint+=(sender,e)=>{
                if(args[1]=="dark" || args[1]=="light"){Background(e.Graphics,(args[1]=="dark")!=reverse);return;}
                using(var brush=new SolidBrush(Ink))
                using(var font=new Font("Segoe UI",13)) {
                    if(clicks>0) e.Graphics.FillRectangle(brush,32,32,16,16);
                    e.Graphics.DrawString(clicks==0?"Floxxy screen test":"Click received at "+click.X+", "+click.Y,font,brush,58,28);
                }
            };
            target.Show(); target.Activate(); Pump(400);
            if (args[1]=="store" || args[1].StartsWith("store-",StringComparison.Ordinal)) StoreTest(args);
            else if (args[1]=="screen") ScreenTest(); else if(args[1]=="kill") KillTest(); else if(args[1]=="cost") ProfileCost(); else if(args[1]=="turns") ProfileTurns(); else ThemeTest(args[1]);
            Log("PASS "+args[1]);
            return 0;
        } catch(Exception ex) {
            Log("FAIL "+ex);
            if (target!=null) Shot("failure-"+args[1]).Dispose();
            return 1;
        } finally {
            if (app!=null && !app.HasExited) app.Kill();
            if (target!=null) target.Dispose();
        }
    }
}
