$ErrorActionPreference='Stop'
$dir=Join-Path $env:LOCALAPPDATA 'AirPodsSwitch'
$exe=Join-Path $dir 'AirPodsSwitch.exe'
if(Get-Process AirPodsSwitch -ErrorAction SilentlyContinue){throw 'Sluit AirPods Switch eerst af via het pictogram naast de klok.'}
if(Test-Path -LiteralPath (Join-Path $dir 'herstel.txt')){
    & (Join-Path $PSScriptRoot 'BluetoothHerstel.ps1') -Verwijder
}
$run='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if((Get-Item $run).GetValue('AirPods Switch') -eq ('"'+$exe+'"')){
 Remove-ItemProperty -LiteralPath $run -Name 'AirPods Switch'
}
$lnk=Join-Path ([Environment]::GetFolderPath('Programs')) 'AirPods Switch.lnk'
if((Test-Path -LiteralPath $lnk) -and ((New-Object -ComObject WScript.Shell).CreateShortcut($lnk).TargetPath -eq $exe)){
 Remove-Item -LiteralPath $lnk
}
foreach($file in 'AirPodsSwitch.exe','Handleiding.md','voorkeuren.txt','AirPods.ico'){
 $path=Join-Path $dir $file
 if(Test-Path -LiteralPath $path){Remove-Item -LiteralPath $path}
}
if((Test-Path -LiteralPath $dir) -and !(Get-ChildItem -LiteralPath $dir -Force)){Remove-Item -LiteralPath $dir}
