param([switch]$Verwijder, [switch]$Beheer, [string]$Gebruiker, [string]$Apparaat)
$ErrorActionPreference='Stop'
$name='AirPodsSwitch-MediaTek43'
$dir=Join-Path $env:LOCALAPPDATA 'AirPodsSwitch'
$file=Join-Path $dir 'herstel.txt'
$pattern='^USB\\VID_0489&PID_E0E2&MI_00\\[A-F0-9&]{1,80}$'
if(!$Beheer){
    $sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    $argsAdmin='-NoProfile -NonInteractive -File "' + $PSCommandPath + '" -Beheer -Gebruiker ' + $sid
    if($Verwijder){
        $argsAdmin+=' -Verwijder'
    }else{
        $devices=@(Get-PnpDevice -Class Bluetooth -PresentOnly | Where-Object { $_.InstanceId -match $pattern -and $_.FriendlyName -like '*MediaTek*' })
        if($devices.Count -ne 1){throw 'Geen unieke ondersteunde MediaTek Bluetooth-adapter gevonden.'}
        $id=$devices[0].InstanceId.ToUpperInvariant()
        $argsAdmin+=' -Apparaat "'+$id+'"'
    }
    $p=Start-Process -FilePath "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -Verb RunAs -WindowStyle Hidden -ArgumentList $argsAdmin -PassThru -Wait
    if($p.ExitCode -ne 0){throw "Hersteltaak kon niet worden aangepast (code $($p.ExitCode))."}
    if($Verwijder){
        if(Test-Path -LiteralPath $file){Remove-Item -LiteralPath $file}
    }else{
        New-Item -ItemType Directory -Path $dir -Force | Out-Null
        Set-Content -LiteralPath $file -Value $id -Encoding Ascii
    }
    return
}
if($Gebruiker -notmatch '\AS-1-5-21-(\d+-){3}\d+\z'){exit 11}
$scheduler=New-Object -ComObject Schedule.Service
$scheduler.Connect()
$root=$scheduler.GetFolder('\')
$desc='AirPods Switch | MediaTek Bluetooth | Code 43 | '+$Gebruiker
$old=$root.GetTasks(1) | Where-Object Name -eq $name
if($old -and $old.Definition.RegistrationInfo.Description -ne $desc){exit 12}
if($Verwijder){
    if($old){$root.DeleteTask($name,0)}
    exit 0
}
if($Apparaat -cnotmatch $pattern -or $Apparaat.Contains([char]10)){exit 13}
$device=Get-PnpDevice -InstanceId $Apparaat -PresentOnly
if($device.Class -ne 'Bluetooth' -or $device.FriendlyName -notlike '*MediaTek*'){exit 14}
# The elevated task runs fixed code stored by Task Scheduler. No user-writable scripts.
$check='$ErrorActionPreference=''Stop''; $id='''+$Apparaat+'''; $query=[wmisearcher]''SELECT DeviceID,ConfigManagerErrorCode FROM Win32_PnPEntity WHERE PNPClass=''''Bluetooth''''''; foreach($dev in $query.Get()){ if($dev.DeviceID -eq $id -and $dev.ConfigManagerErrorCode -eq 43){ & ($env:SystemRoot+''\System32\pnputil.exe'') /restart-device $id; exit $LASTEXITCODE } }; exit 0'
$def=$scheduler.NewTask(0)
$def.RegistrationInfo.Description=$desc
$def.Principal.UserId='SYSTEM'
$def.Principal.LogonType=5
$def.Principal.RunLevel=1
$def.Settings.DisallowStartIfOnBatteries=$false
$def.Settings.StopIfGoingOnBatteries=$false
$def.Settings.AllowDemandStart=$true
$def.Settings.ExecutionTimeLimit='PT1M'
$def.Settings.MultipleInstances=2
$action=$def.Actions.Create(0)
$action.Path="$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe"
$action.WorkingDirectory="$env:SystemRoot\System32"
$action.Arguments='-NoProfile -NonInteractive -Command "'+$check+'"'
$acl="D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;GRGX;;;$Gebruiker)"
$null=$root.RegisterTaskDefinition($name,$def,6,'SYSTEM',$null,5,$acl)
exit 0
