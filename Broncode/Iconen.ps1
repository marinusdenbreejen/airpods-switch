Add-Type -AssemblyName System.Drawing
foreach($color in @('e2e8f0','36e49a','ffbc44','ff6262','409aff')){
 $bmp=[Drawing.Bitmap]::new(64,64)
 $g=[Drawing.Graphics]::FromImage($bmp)
 $g.SmoothingMode='AntiAlias'
 $ink=[Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml('#142139'))
 $fill=[Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml('#'+$color))
 $g.FillEllipse($ink,0,0,64,64)
 foreach($x in 0,1){
 $g.FillEllipse($fill,6,12,23,22)
 $g.FillRectangle($fill,18,24,11,25)
 $g.FillEllipse($fill,18,43,11,11)
 $g.FillEllipse($ink,10,18,6,10)
 $g.TranslateTransform(64,0)
 $g.ScaleTransform(-1,1)
 }
 $bmp.Save("$PSScriptRoot\src\$color.png",[Drawing.Imaging.ImageFormat]::Png)
 $g.Dispose()
 $bmp.Dispose()
 $ink.Dispose()
 $fill.Dispose()
}
