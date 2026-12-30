# Recreate the original Dadbazip artwork using Windows GDI+.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
function New-IconFrame([int]$size) {
    $bitmap = [Drawing.Bitmap]::new($size,$size)
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $stream = [IO.MemoryStream]::new()
    $background = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(16,27,45))
    $edge = [Drawing.Pen]::new([Drawing.Color]::FromArgb(77,181,255),3)
    $bolt = [Drawing.Drawing2D.LinearGradientBrush]::new(
        [Drawing.Point]::new(14,58),[Drawing.Point]::new(56,5),
        [Drawing.Color]::FromArgb(16,121,251),[Drawing.Color]::FromArgb(102,226,255))
    try {
        $graphics.SmoothingMode = 'AntiAlias'
        $graphics.ScaleTransform($size/64,$size/64)
        [Drawing.Point[]]$plate = '4,3','47,3','61,17','61,49','49,61','4,61'
        $graphics.FillPolygon($background,$plate)
        $graphics.DrawPolygon($edge,$plate)
        for ($j=0; $j -lt 5; $j++) {
            $graphics.FillRectangle([Drawing.Brushes]::White,(12+($j%2)*7),(10+$j*6),7,4)
        }
        [Drawing.Point[]]$flash = '55,6','23,36','32,36','9,59','51,29','40,29'
        $graphics.FillPolygon($bolt,$flash)
        $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
        return ,$stream.ToArray()
    } finally {
        foreach ($obj in $bolt,$edge,$background,$stream,$graphics,$bitmap) { $obj.Dispose() }
    }
}
$sizes = 16,24,32,48,64
$frames = foreach ($size in $sizes) { New-IconFrame $size }
$buffer = [IO.MemoryStream]::new()
$writer = [IO.BinaryWriter]::new($buffer)
try {
    $writer.Write([int16]0)
    $writer.Write([int16]1)
    $writer.Write([int16]$sizes.Length)
    $offset = 6 + 16*$sizes.Length
    for ($i=0; $i -lt $sizes.Length; $i++) {
        $writer.Write([byte]$sizes[$i])
        $writer.Write([byte]$sizes[$i])
        $writer.Write([int16]0)
        $writer.Write([int16]1)
        $writer.Write([int16]32)
        $writer.Write([int]$frames[$i].Length)
        $writer.Write([int]$offset)
        $offset += $frames[$i].Length
    }
    foreach ($frame in $frames) { $writer.Write([byte[]]$frame) }
    $writer.Flush()
    [IO.File]::WriteAllBytes("$PSScriptRoot\app\Dadbazip.ico",$buffer.ToArray())
    [IO.File]::WriteAllBytes("$PSScriptRoot\stage\Logo.png",$frames[-1])
} finally {
    $writer.Dispose()
    $buffer.Dispose()
}
