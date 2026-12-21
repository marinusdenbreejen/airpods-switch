$ErrorActionPreference='Stop'
$dir=Join-Path $env:LOCALAPPDATA 'AirPodsSwitch'
$exe=Join-Path $dir 'AirPodsSwitch.exe'
$run='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if(Get-Process AirPodsSwitch -ErrorAction SilentlyContinue){throw 'Sluit AirPods Switch eerst af.'}
New-Item -ItemType Directory -Force -Path $dir | Out-Null
foreach($file in 'AirPodsSwitch.exe','Handleiding.md','AirPods.ico'){
 Copy-Item -LiteralPath (Join-Path $PSScriptRoot $file) -Destination $dir -Force
}
$lnk=Join-Path ([Environment]::GetFolderPath('Programs')) 'AirPods Switch.lnk'
$link=(New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
$link.TargetPath=$exe
$link.IconLocation="$dir\AirPods.ico,0"
$link.WorkingDirectory=$dir
$link.Save()
New-ItemProperty -Path $run -Name 'AirPods Switch' -PropertyType String -Value ('"'+$exe+'"') -Force | Out-Null
$p=Start-Process -FilePath $exe -WorkingDirectory $dir -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 3
if($p.HasExited){throw "Start mislukt"}
Get-ChildItem 'HKCU:\Control Panel\NotifyIconSettings' | ForEach-Object {
 if($_.GetValue('ExecutablePath') -like '*\AirPodsSwitch\AirPodsSwitch.exe'){
 New-ItemProperty -LiteralPath $_.PSPath -Name IsPromoted -Value 1 -PropertyType DWord -Force | Out-Null
 }
}
Get-Process -Id $p.Id | Select-Object Id,Path,Responding
