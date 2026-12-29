param(
    [ValidateSet('original', 'ours', 'compare', 'crop', 'frames')]
    [string]$Mode = 'compare',

    [string]$OutName = 'compare',

    [string]$OutDir = 'C:\Users\oskarlolpo\.gemini\antigravity\brain\10047d1d-a70f-4fe2-96b1-8bbc180b64c8\scratch',

    # For -Mode crop: "x,y,w,h" in pixels (negative x or y means offset from right/bottom edge)
    [string]$Rect = '',
    [string]$OrigRect = '',
    [string]$OursRect = '',

    [Alias('Zoom')]
    [ValidateRange(1, 8)]
    [int]$Scale = 3,

    [ValidateSet('both', 'original', 'ours')]
    [string]$Target = 'both',

    # For -Mode frames
    [ValidateRange(1, 30)]
    [int]$Count = 5,

    [ValidateRange(50, 5000)]
    [int]$IntervalMs = 400
)

$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing

if (-not ('Win32Capture' -as [type])) {
    Add-Type @"
using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class Win32Capture
{
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT
    {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool PrintWindow(IntPtr hWnd, IntPtr hdcBlt, uint nFlags);

    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr dpiContext);

    public const uint PW_RENDERFULLCONTENT = 2;

    public static void EnablePerMonitorDpi()
    {
        try
        {
            SetProcessDpiAwarenessContext(new IntPtr(-4));
        }
        catch { }
    }

    public static Bitmap CaptureWindow(IntPtr hWnd, out int width, out int height)
    {
        RECT rect;
        if (!GetWindowRect(hWnd, out rect))
        {
            throw new InvalidOperationException("GetWindowRect failed for hwnd " + hWnd);
        }
        width = rect.Right - rect.Left;
        height = rect.Bottom - rect.Top;
        if (width <= 0 || height <= 0)
        {
            throw new InvalidOperationException(string.Format("Invalid window rect {0}x{1} for hwnd {2}", width, height, hWnd));
        }

        Bitmap bmp = new Bitmap(width, height, PixelFormat.Format32bppArgb);
        using (Graphics g = Graphics.FromImage(bmp))
        {
            g.Clear(Color.FromArgb(255, 18, 18, 18));
            IntPtr hdc = g.GetHdc();
            try
            {
                bool ok = PrintWindow(hWnd, hdc, PW_RENDERFULLCONTENT);
                if (!ok)
                {
                    PrintWindow(hWnd, hdc, 0);
                }
            }
            finally
            {
                g.ReleaseHdc(hdc);
            }
        }
        return bmp;
    }

    public static Bitmap CropAndZoom(Bitmap src, int x, int y, int w, int h, int scale)
    {
        if (x < 0) x = Math.Max(0, src.Width + x);
        if (y < 0) y = Math.Max(0, src.Height + y);
        x = Math.Max(0, Math.Min(x, src.Width - 1));
        y = Math.Max(0, Math.Min(y, src.Height - 1));
        w = Math.Max(1, Math.Min(w, src.Width - x));
        h = Math.Max(1, Math.Min(h, src.Height - y));

        int outW = w * scale;
        int outH = h * scale;
        Bitmap dst = new Bitmap(outW, outH, PixelFormat.Format32bppArgb);
        using (Graphics g = Graphics.FromImage(dst))
        {
            g.InterpolationMode = InterpolationMode.NearestNeighbor;
            g.PixelOffsetMode = PixelOffsetMode.Half;
            g.DrawImage(src, new Rectangle(0, 0, outW, outH), new Rectangle(x, y, w, h), GraphicsUnit.Pixel);
        }
        return dst;
    }
}
"@ -ReferencedAssemblies System.Drawing
}

[Win32Capture]::EnablePerMonitorDpi()

if (-not (Test-Path $OutDir)) {
    New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
}

function Find-TargetWindow {
    param([string]$ProcessName)
    $procs = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 }
    if (-not $procs) {
        return $null
    }
    $p = $procs | Select-Object -First 1
    return [PSCustomObject]@{
        Id    = $p.Id
        Name  = $p.ProcessName
        Hwnd  = [IntPtr]$p.MainWindowHandle
        Title = $p.MainWindowTitle
    }
}

function Parse-Rect {
    param([string]$Spec)
    if ([string]::IsNullOrWhiteSpace($Spec)) {
        throw "Crop mode requires -Rect 'x,y,w,h' (or -OrigRect / -OursRect)."
    }
    $parts = $Spec -split ',' | ForEach-Object { [int]$_.Trim() }
    if ($parts.Count -ne 4) {
        throw "Invalid rect '$Spec'. Expected 'x,y,w,h'."
    }
    return $parts
}

$needOrig = ($Mode -eq 'original') -or ($Mode -eq 'compare') -or ($Mode -eq 'frames' -and ($Target -eq 'both' -or $Target -eq 'original')) -or ($Mode -eq 'crop' -and ($Target -eq 'both' -or $Target -eq 'original'))
$needOurs = ($Mode -eq 'ours') -or ($Mode -eq 'compare') -or ($Mode -eq 'frames' -and ($Target -eq 'both' -or $Target -eq 'ours')) -or ($Mode -eq 'crop' -and ($Target -eq 'both' -or $Target -eq 'ours'))

$origProc = $null
$oursProc = $null

if ($needOrig) {
    $origProc = Find-TargetWindow -ProcessName 'Яндекс Музыка'
    if (-not $origProc) {
        throw "Original Electron window ('Яндекс Музыка.exe') not found with a visible MainWindowHandle."
    }
}

if ($needOurs) {
    $oursProc = Find-TargetWindow -ProcessName 'ym-gpui'
    if (-not $oursProc) {
        throw "Our Rust window ('ym-gpui.exe') not found with a visible MainWindowHandle."
    }
}

if ($Mode -eq 'frames') {
    for ($i = 1; $i -le $Count; $i++) {
        $ow = 0; $oh = 0; $rw = 0; $rh = 0
        if ($origProc) {
            $b = [Win32Capture]::CaptureWindow($origProc.Hwnd, [ref]$ow, [ref]$oh)
            try {
                $p = Join-Path $OutDir ("{0}_f{1}_original.png" -f $OutName, $i)
                $b.Save($p, [System.Drawing.Imaging.ImageFormat]::Png)
                Write-Host "Frame $i original (${ow}x${oh}): $p"
            } finally { $b.Dispose() }
        }
        if ($oursProc) {
            $b = [Win32Capture]::CaptureWindow($oursProc.Hwnd, [ref]$rw, [ref]$rh)
            try {
                $p = Join-Path $OutDir ("{0}_f{1}_ours.png" -f $OutName, $i)
                $b.Save($p, [System.Drawing.Imaging.ImageFormat]::Png)
                Write-Host "Frame $i ours (${rw}x${rh}): $p"
            } finally { $b.Dispose() }
        }
        if ($i -lt $Count) {
            Start-Sleep -Milliseconds $IntervalMs
        }
    }
    exit 0
}

$origBmp = $null
$oursBmp = $null
$origW = 0; $origH = 0
$oursW = 0; $oursH = 0

try {
    if ($origProc) {
        $origBmp = [Win32Capture]::CaptureWindow($origProc.Hwnd, [ref]$origW, [ref]$origH)
        Write-Host ("Original: PID={0} HWND={1} Size={2}x{3} Title='{4}'" -f $origProc.Id, $origProc.Hwnd, $origW, $origH, $origProc.Title)
        if ($Mode -eq 'original') {
            $outPath = Join-Path $OutDir ($OutName + '.png')
            $origBmp.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
            Write-Host "Saved: $outPath"
        }
    }

    if ($oursProc) {
        $oursBmp = [Win32Capture]::CaptureWindow($oursProc.Hwnd, [ref]$oursW, [ref]$oursH)
        Write-Host ("Ours:     PID={0} HWND={1} Size={2}x{3} Title='{4}'" -f $oursProc.Id, $oursProc.Hwnd, $oursW, $oursH, $oursProc.Title)
        if ($Mode -eq 'ours') {
            $outPath = Join-Path $OutDir ($OutName + '.png')
            $oursBmp.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
            Write-Host "Saved: $outPath"
        }
    }

    if ($Mode -eq 'compare') {
        $origPath = Join-Path $OutDir ($OutName + '_original.png')
        $oursPath = Join-Path $OutDir ($OutName + '_ours.png')
        $cmpPath  = Join-Path $OutDir ($OutName + '.png')

        $origBmp.Save($origPath, [System.Drawing.Imaging.ImageFormat]::Png)
        $oursBmp.Save($oursPath, [System.Drawing.Imaging.ImageFormat]::Png)

        $gap = 8
        $headerH = 28
        $totalW = $origW + $gap + $oursW
        $totalH = $headerH + [Math]::Max($origH, $oursH)

        $cmpBmp = New-Object System.Drawing.Bitmap($totalW, $totalH, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        try {
            $g = [System.Drawing.Graphics]::FromImage($cmpBmp)
            try {
                $g.Clear([System.Drawing.Color]::FromArgb(255, 24, 24, 24))
                $font = New-Object System.Drawing.Font('Segoe UI', 10, [System.Drawing.FontStyle]::Bold)
                $brush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 230, 230, 230))
                $dividerBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 254, 212, 43))
                try {
                    $g.DrawString("ORIGINAL (Electron) ${origW}x${origH}", $font, $brush, 8, 5)
                    $g.DrawString("OURS (ym-gpui) ${oursW}x${oursH}", $font, $brush, ($origW + $gap + 8), 5)
                    $g.FillRectangle($dividerBrush, $origW + 3, 0, 2, $totalH)
                    $g.DrawImage($origBmp, 0, $headerH, $origW, $origH)
                    $g.DrawImage($oursBmp, $origW + $gap, $headerH, $oursW, $oursH)
                }
                finally {
                    $font.Dispose()
                    $brush.Dispose()
                    $dividerBrush.Dispose()
                }
            }
            finally {
                $g.Dispose()
            }
            $cmpBmp.Save($cmpPath, [System.Drawing.Imaging.ImageFormat]::Png)
            Write-Host "Saved original: $origPath"
            Write-Host "Saved ours:     $oursPath"
            Write-Host "Saved compare:  $cmpPath"
        }
        finally {
            $cmpBmp.Dispose()
        }
    }

    if ($Mode -eq 'crop') {
        $origCrop = $null
        $oursCrop = $null
        try {
            if ($needOrig) {
                $rStr = if (-not [string]::IsNullOrWhiteSpace($OrigRect)) { $OrigRect } else { $Rect }
                $r = Parse-Rect $rStr
                $origCrop = [Win32Capture]::CropAndZoom($origBmp, $r[0], $r[1], $r[2], $r[3], $Scale)
            }
            if ($needOurs) {
                $rStr = if (-not [string]::IsNullOrWhiteSpace($OursRect)) { $OursRect } else { $Rect }
                $r = Parse-Rect $rStr
                $oursCrop = [Win32Capture]::CropAndZoom($oursBmp, $r[0], $r[1], $r[2], $r[3], $Scale)
            }

            $outPath = Join-Path $OutDir ($OutName + '.png')
            if ($Target -eq 'original') {
                $origCrop.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
                Write-Host "Saved crop (original ${Scale}x): $outPath"
            }
            elseif ($Target -eq 'ours') {
                $oursCrop.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
                Write-Host "Saved crop (ours ${Scale}x): $outPath"
            }
            else {
                $gap = 8
                $headerH = 26
                $totalW = $origCrop.Width + $gap + $oursCrop.Width
                $totalH = $headerH + [Math]::Max($origCrop.Height, $oursCrop.Height)
                $cmpBmp = New-Object System.Drawing.Bitmap($totalW, $totalH, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
                try {
                    $g = [System.Drawing.Graphics]::FromImage($cmpBmp)
                    try {
                        $g.Clear([System.Drawing.Color]::FromArgb(255, 24, 24, 24))
                        $font = New-Object System.Drawing.Font('Segoe UI', 9, [System.Drawing.FontStyle]::Bold)
                        $brush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 230, 230, 230))
                        $dividerBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 254, 212, 43))
                        try {
                            $g.DrawString("ORIGINAL (${Scale}x)", $font, $brush, 6, 4)
                            $g.DrawString("OURS (${Scale}x)", $font, $brush, ($origCrop.Width + $gap + 6), 4)
                            $g.FillRectangle($dividerBrush, $origCrop.Width + 3, 0, 2, $totalH)
                            $g.DrawImage($origCrop, 0, $headerH, $origCrop.Width, $origCrop.Height)
                            $g.DrawImage($oursCrop, $origCrop.Width + $gap, $headerH, $oursCrop.Width, $oursCrop.Height)
                        }
                        finally {
                            $font.Dispose()
                            $brush.Dispose()
                            $dividerBrush.Dispose()
                        }
                    }
                    finally {
                        $g.Dispose()
                    }
                    $cmpBmp.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
                    Write-Host "Saved side-by-side crop (${Scale}x): $outPath"
                }
                finally {
                    $cmpBmp.Dispose()
                }
            }
        }
        finally {
            if ($origCrop) { $origCrop.Dispose() }
            if ($oursCrop) { $oursCrop.Dispose() }
        }
    }
}
finally {
    if ($origBmp) { $origBmp.Dispose() }
    if ($oursBmp) { $oursBmp.Dispose() }
}
