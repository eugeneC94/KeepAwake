Add-Type -AssemblyName System.Drawing
$sizes=16,20,24,32,40,48,64,96,128,256
$writer=[IO.BinaryWriter]::new([IO.File]::Create("$PSScriptRoot\awake.ico"))
$offset=6+16*$sizes.Count
$writer.Write([int]65536)
$writer.Write([uint16]$sizes.Count)
$images=foreach($size in $sizes){
    $bitmap=[Drawing.Bitmap]::new($size,$size)
    $g=[Drawing.Graphics]::FromImage($bitmap)
    $g.SmoothingMode='AntiAlias'
    $g.ScaleTransform(($size/256),($size/256))
    $path=[Drawing.Drawing2D.GraphicsPath]::new()
    # A full-height bolt with an amber rim for contrast on light backgrounds.
    $path.AddPolygon([Drawing.Point[]]@(
        [Drawing.Point]::new(137,5),[Drawing.Point]::new(205,5),
        [Drawing.Point]::new(143,103),[Drawing.Point]::new(221,103),
        [Drawing.Point]::new(58,250),[Drawing.Point]::new(111,143),
        [Drawing.Point]::new(36,143)))
    $brush=[Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.Rectangle]::new(0,0,256,256),[Drawing.Color]::FromArgb(255,242,149),[Drawing.Color]::FromArgb(255,152,19),75.0)
    $pen=[Drawing.Pen]::new([Drawing.Color]::FromArgb(218,124,10),7)
    $pen.LineJoin='Round'
    $g.DrawPath($pen,$path)
    $g.FillPath($brush,$path)
    $stream=[IO.MemoryStream]::new()
    $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
    if($size -eq 96){[IO.File]::WriteAllBytes("$PSScriptRoot\logo.png",$stream.ToArray())}
    $writer.Write([int](($size%256)*257))
    $writer.Write([int]2097153)
    $writer.Write([int]$stream.Length)
    $writer.Write([int]$offset)
    $offset+=$stream.Length
    ,$stream.ToArray()
    $stream.Dispose();$pen.Dispose();$brush.Dispose();$path.Dispose();$g.Dispose();$bitmap.Dispose()
}
foreach($bytes in $images){$writer.Write([byte[]]$bytes)}
$writer.Dispose()
