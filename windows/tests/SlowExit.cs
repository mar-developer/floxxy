// A disposable unpackaged Floxxy host for the Windows Store takeover test.
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

static class SlowExit {
    const string User = "user32.dll";
    const string ClassName = "Floxxy.Host";
    delegate IntPtr WindowProc(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
    static readonly WindowProc dispatch = Dispatch;
    static bool closing;

    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
    struct WindowClass {
        public uint style;
        public WindowProc proc;
        public int classExtra, windowExtra;
        public IntPtr instance, icon, cursor, background, menu;
        public string name;
    }
    [DllImport("kernel32.dll")] static extern IntPtr GetModuleHandleW(IntPtr name);
    [DllImport(User)] static extern ushort RegisterClassW(ref WindowClass wc);
    [DllImport(User, CharSet=CharSet.Unicode)]
    static extern IntPtr CreateWindowEx(int ex, string cls, string title, uint style,
        int x, int y, int width, int height, IntPtr parent, IntPtr menu, IntPtr instance, IntPtr data);
    [DllImport(User)] static extern IntPtr DefWindowProcW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);

    static IntPtr Dispatch(IntPtr hwnd, uint msg, IntPtr w, IntPtr l) {
        if (msg != 0x10) return DefWindowProcW(hwnd,msg,w,l);
        closing = true;
        return IntPtr.Zero; // Acknowledge WM_CLOSE immediately.
    }

    [STAThread]
    static int Main() {
        using (var mutex = new Mutex(false, @"Local\Floxxy.Desktop")) {
            var wc = new WindowClass { name=ClassName, proc=dispatch, instance=GetModuleHandleW(IntPtr.Zero) };
            if (RegisterClassW(ref wc)==0 || CreateWindowEx(0,ClassName,"Floxxy",0x80000000,
                0,0,1,1,IntPtr.Zero,IntPtr.Zero,wc.instance,IntPtr.Zero)==IntPtr.Zero) return 1;
            var timer = Stopwatch.StartNew();
            while (!closing) {
                if (timer.ElapsedMilliseconds>15000) return 2;
                Application.DoEvents();
                Thread.Sleep(10);
            }
            Thread.Sleep(3000);
            return 0;
        }
    }
}
