# Generates the AuraWall app icons (PNG + ICO) from code. No emoji, no external assets.
Add-Type -AssemblyName System.Drawing

$out = Join-Path $PSScriptRoot '..\src-tauri\icons'
New-Item -ItemType Directory -Force -Path $out | Out-Null

function New-IconBitmap([int]$size) {
  $bmp = New-Object System.Drawing.Bitmap $size, $size, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
  $g.Clear([System.Drawing.Color]::Transparent)

  # dark rounded tile
  $r = [float]($size * 0.22)
  $rect = New-Object System.Drawing.RectangleF 0, 0, $size, $size
  $path = New-Object System.Drawing.Drawing2D.GraphicsPath
  $d = $r * 2
  $path.AddArc(0, 0, $d, $d, 180, 90)
  $path.AddArc($size - $d, 0, $d, $d, 270, 90)
  $path.AddArc($size - $d, $size - $d, $d, $d, 0, 90)
  $path.AddArc(0, $size - $d, $d, $d, 90, 90)
  $path.CloseFigure()
  $g.FillPath((New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 20, 20, 23))), $path)

  # orange aura ring + core (accent #FF6B2C)
  $accent = [System.Drawing.Color]::FromArgb(255, 255, 107, 44)
  $pen = New-Object System.Drawing.Pen $accent, ([float]($size * 0.085))
  $pad = [float]($size * 0.27)
  $g.DrawEllipse($pen, $pad, $pad, $size - 2 * $pad, $size - 2 * $pad)
  $core = [float]($size * 0.17)
  $b = New-Object System.Drawing.SolidBrush $accent
  $g.FillEllipse($b, ($size - $core) / 2, ($size - $core) / 2, $core, $core)
  $g.Dispose()
  $bmp
}

$sizes = @{ '32x32.png' = 32; '128x128.png' = 128; '128x128@2x.png' = 256; 'icon.png' = 512 }
foreach ($k in $sizes.Keys) {
  $bmp = New-IconBitmap $sizes[$k]
  $bmp.Save((Join-Path $out $k), [System.Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose()
}

# ICO with embedded PNG frames (16, 32, 48, 256)
$icoSizes = 16, 32, 48, 256
$frames = @()
foreach ($s in $icoSizes) {
  $bmp = New-IconBitmap $s
  $ms = New-Object System.IO.MemoryStream
  $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
  $frames += , @{ size = $s; bytes = $ms.ToArray() }
  $bmp.Dispose(); $ms.Dispose()
}
$fs = [System.IO.File]::Create((Join-Path $out 'icon.ico'))
$bw = New-Object System.IO.BinaryWriter $fs
$bw.Write([uint16]0); $bw.Write([uint16]1); $bw.Write([uint16]$frames.Count)
$offset = 6 + 16 * $frames.Count
foreach ($f in $frames) {
  $dim = if ($f.size -ge 256) { 0 } else { $f.size }
  $bw.Write([byte]$dim); $bw.Write([byte]$dim); $bw.Write([byte]0); $bw.Write([byte]0)
  $bw.Write([uint16]1); $bw.Write([uint16]32)
  $bw.Write([uint32]$f.bytes.Length); $bw.Write([uint32]$offset)
  $offset += $f.bytes.Length
}
foreach ($f in $frames) { $bw.Write($f.bytes) }
$bw.Flush(); $bw.Close(); $fs.Close()

# Frontend-facing 512px icon
$pub = Join-Path $PSScriptRoot '..\public\icons'
New-Item -ItemType Directory -Force -Path $pub | Out-Null
Copy-Item (Join-Path $out 'icon.png') (Join-Path $pub 'aurawall-512.png') -Force
Get-ChildItem $out | Select-Object Name, Length | Format-Table -AutoSize | Out-String
