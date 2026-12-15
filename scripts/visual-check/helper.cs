using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Windows.Forms;

// Ajuda da verificação visual: acha as janelas de um processo, põe um fundo
// liso logo atrás de cada uma (sem roubar o foco), fotografa e compara.
public class Backdrop : Form {
    protected override bool ShowWithoutActivation { get { return true; } }
    protected override CreateParams CreateParams {
        get {
            var p = base.CreateParams;
            p.ExStyle |= 0x08000000 | 0x80; // WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW
            return p;
        }
    }
}

public static class VisualCheck {
    public struct RECT { public int L, T, R, B; }
    delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int hh, uint f);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] static extern IntPtr GetWindowLongPtr(IntPtr h, int i);
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out RECT r);
    public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref POINT p);

    // Clique na central em (x, y) DIP da área cliente, por mensagem (o mouse
    // de verdade não se mexe).
    public static bool ClickSettings(int pid, double x, double y) {
        var h = SettingsOf(pid);
        if (h == IntPtr.Zero) return false;
        double k = GetDpiForWindow(h) / 96.0;
        int px = (int)(x * k), py = (int)(y * k);
        var l = new IntPtr(((py & 0xFFFF) << 16) | (px & 0xFFFF));
        PostMessageW(h, 0x201, new IntPtr(1), l);
        PostMessageW(h, 0x202, IntPtr.Zero, l);
        return true;
    }
    // Muda o tamanho da central para (w, h) pixels (testar janela larga).
    public static bool SizeSettings(int pid, int w, int h) {
        var hw = SettingsOf(pid);
        if (hw == IntPtr.Zero) return false;
        return SetWindowPos(hw, IntPtr.Zero, 0, 0, w, h, 0x0002 | 0x0004 | 0x0010);
    }
    // Rola a central: o mouse "passa" por (x, y) (DIP da área cliente) e a
    // roda gira `notches` vezes (negativo = para baixo). Só mensagens: o
    // mouse de verdade não se mexe.
    public static bool WheelSettings(int pid, double x, double y, int notches) {
        var h = SettingsOf(pid);
        if (h == IntPtr.Zero) return false;
        double k = GetDpiForWindow(h) / 96.0;
        int px = (int)(x * k), py = (int)(y * k);
        var l = new IntPtr(((py & 0xFFFF) << 16) | (px & 0xFFFF));
        PostMessageW(h, 0x200, IntPtr.Zero, l);
        int delta = notches < 0 ? -120 : 120;
        var w = new IntPtr((delta & 0xFFFF) << 16);
        for (int i = 0; i < Math.Abs(notches); i++) PostMessageW(h, 0x20A, w, l);
        return true;
    }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, System.Text.StringBuilder s, int n);

    // A central do processo `pid` (não a de outra cópia do Sonivitra aberta).
    static IntPtr SettingsOf(int pid) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            var name = new System.Text.StringBuilder(64);
            GetClassNameW(h, name, 64);
            if (p == pid && name.ToString() == "SonivitraSettings") { found = h; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    public static List<RECT> Windows(int pid) {
        var list = new List<KeyValuePair<IntPtr, RECT>>();
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            RECT r;
            if (p == pid && IsWindowVisible(h) && GetWindowRect(h, out r) && r.R - r.L > 4 && r.B - r.T > 4)
                list.Add(new KeyValuePair<IntPtr, RECT>(h, r));
            return true;
        }, IntPtr.Zero);
        // Em linhas (topos a menos de 150 px um do outro), e na linha da
        // esquerda para a direita: a mesma ordem em toda rodada.
        list.Sort((a, b) => a.Value.T.CompareTo(b.Value.T));
        var rows = new List<List<KeyValuePair<IntPtr, RECT>>>();
        foreach (var kv in list) {
            if (rows.Count == 0 || kv.Value.T - rows[rows.Count - 1][0].Value.T > 150)
                rows.Add(new List<KeyValuePair<IntPtr, RECT>>());
            rows[rows.Count - 1].Add(kv);
        }
        list.Clear();
        foreach (var row in rows) {
            row.Sort((a, b) => a.Value.L.CompareTo(b.Value.L));
            list.AddRange(row);
        }
        handles = new List<IntPtr>();
        var rects = new List<RECT>();
        foreach (var kv in list) { handles.Add(kv.Key); rects.Add(kv.Value); }
        return rects;
    }
    static List<IntPtr> handles = new List<IntPtr>();

    // Fotografa cada janela achada por `Windows` sobre um fundo liso.
    public static int Shoot(string prefix) {
        var forms = new List<Form>();
        for (int i = 0; i < handles.Count; i++) {
            RECT r; GetWindowRect(handles[i], out r);
            var f = new Backdrop {
                FormBorderStyle = FormBorderStyle.None, ShowInTaskbar = false,
                StartPosition = FormStartPosition.Manual, BackColor = Color.FromArgb(28, 28, 34),
                Bounds = new Rectangle(r.L, r.T, r.R - r.L, r.B - r.T)
            };
            // A janela de teste vai para a frente de tudo (mesmo um widget da
            // área de trabalho), e o fundo fica logo atrás dela, também por cima.
            if ((GetWindowLongPtr(handles[i], -20).ToInt64() & 0x8) == 0)
                SetWindowPos(handles[i], new IntPtr(-1), 0, 0, 0, 0, 0x1 | 0x2 | 0x10);
            f.TopMost = true;
            f.Show();
            // Logo abaixo da janela do Sonivitra, sem ativar (0x10).
            SetWindowPos(f.Handle, handles[i], r.L, r.T, r.R - r.L, r.B - r.T, 0x10);
            forms.Add(f);
        }
        for (int k = 0; k < 20; k++) { Application.DoEvents(); System.Threading.Thread.Sleep(25); }
        for (int i = 0; i < handles.Count; i++) {
            RECT r; GetWindowRect(handles[i], out r);
            using (var b = new Bitmap(r.R - r.L, r.B - r.T))
            using (var g = Graphics.FromImage(b)) {
                g.CopyFromScreen(r.L, r.T, 0, 0, b.Size);
                b.Save(prefix + "-" + i + ".png", ImageFormat.Png);
            }
        }
        foreach (var f in forms) f.Close();
        Application.DoEvents();
        return handles.Count;
    }

    // Janela da central inteira, como está na tela (ela abre na frente).
    public static bool ShootSettings(int pid, string path) {
        var h = SettingsOf(pid);
        if (h == IntPtr.Zero) return false;
        // Na frente de tudo só para a foto, sem ativar.
        SetWindowPos(h, new IntPtr(-1), 0, 0, 0, 0, 0x1 | 0x2 | 0x10);
        for (int k = 0; k < 8; k++) { Application.DoEvents(); System.Threading.Thread.Sleep(25); }
        // Só a área cliente: a moldura e o título mudam com a janela ativa.
        RECT c; GetClientRect(h, out c);
        var o = new POINT(); ClientToScreen(h, ref o);
        using (var b = new Bitmap(c.R - c.L, c.B - c.T))
        using (var g = Graphics.FromImage(b)) {
            g.CopyFromScreen(o.X, o.Y, 0, 0, b.Size);
            b.Save(path, ImageFormat.Png);
        }
        return true;
    }

    // Parte dos pixels que mudaram (algum canal com diferença > 24); -1 se o
    // tamanho mudou.
    public static double Diff(string a, string b, string heat) {
        using (var x = new Bitmap(a)) using (var y = new Bitmap(b)) {
            if (x.Width != y.Width || x.Height != y.Height) return -1;
            var rect = new Rectangle(0, 0, x.Width, x.Height);
            var dx = x.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            var dy = y.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            int n = x.Width * x.Height;
            var px = new int[n]; var py = new int[n];
            Marshal.Copy(dx.Scan0, px, 0, n); Marshal.Copy(dy.Scan0, py, 0, n);
            x.UnlockBits(dx); y.UnlockBits(dy);
            int changed = 0;
            var mark = new int[n];
            for (int i = 0; i < n; i++) {
                int d = 0;
                for (int s = 0; s < 24; s += 8) d = Math.Max(d, Math.Abs(((px[i] >> s) & 255) - ((py[i] >> s) & 255)));
                if (d > 24) { changed++; mark[i] = unchecked((int)0xFFFF2020); } else mark[i] = (py[i] & 0x00FFFFFF) | (0x40 << 24);
            }
            if (changed > 0 && !string.IsNullOrEmpty(heat)) {
                using (var h = new Bitmap(x.Width, x.Height, PixelFormat.Format32bppArgb)) {
                    var dh = h.LockBits(rect, ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);
                    Marshal.Copy(mark, 0, dh.Scan0, n); h.UnlockBits(dh);
                    h.Save(heat, ImageFormat.Png);
                }
            }
            return 100.0 * changed / n;
        }
    }
}
