Add-Type -AssemblyName System.Drawing
$sizes=16,20,24,32,40,48,64,96,128,256
$writer=[IO.BinaryWriter]::new([IO.File]::Create("$PSScriptRoot\awake.ico"))
$offset=6+16*$sizes.Count
$writer.Write([int]65536)
$writer.Write([uint16]$sizes.Count)
$original=[Drawing.Image]::FromFile("$PSScriptRoot\logo.png")
$images=foreach($size in $sizes){
    $bitmap=[Drawing.Bitmap]::new($size,$size)
    $g=[Drawing.Graphics]::FromImage($bitmap)
    $g.SmoothingMode='AntiAlias'
        # Fit the original outer frame inside the Windows icon canvas.
    $g.ScaleTransform(($size/216),($size/216))
    $g.TranslateTransform(-20,-19)
    $g.InterpolationMode="HighQualityBicubic"
    $g.DrawImage($original,0,0,256,256)
    $stream=[IO.MemoryStream]::new()
    $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Png)

    $writer.Write([int](($size%256)*257))
    $writer.Write([int]2097153)
    $writer.Write([int]$stream.Length)
    $writer.Write([int]$offset)
    $offset+=$stream.Length
    ,$stream.ToArray()
    $stream.Dispose();$g.Dispose();$bitmap.Dispose()
}
foreach($bytes in $images){$writer.Write([byte[]]$bytes)}
$writer.Dispose()
$original.Dispose()
