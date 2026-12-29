# Quita LeX Client de este usuario. Tus ajustes y cosmeticos elegidos se quedan en
# %APPDATA%\lex-client por si vuelves; borra esa carpeta si no los quieres.
$ErrorActionPreference = 'Stop'
$carpeta = Join-Path $env:LOCALAPPDATA 'Programs\LeX Client'
$programa = Join-Path $carpeta 'LeX Client.exe'
Get-Process 'LeX Client' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $programa } | ForEach-Object { $_ | Stop-Process -Force; [void]$_.WaitForExit(4000) }
$w = New-Object -ComObject WScript.Shell
foreach ($sitio in [Environment]::GetFolderPath('Desktop'), [Environment]::GetFolderPath('Programs')) {
  $a = Join-Path $sitio 'LeX Client.lnk'
  # Solo el suyo: puede haber otro acceso con ese nombre.
  if ((Test-Path $a) -and $w.CreateShortcut($a).TargetPath -eq $programa) { Remove-Item $a -Force }
}
Remove-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\LeXClient' -Recurse -Force -ErrorAction SilentlyContinue
Set-Location $env:TEMP
if (Test-Path $carpeta) { Remove-Item $carpeta -Recurse -Force }
Write-Host 'LeX Client ya no esta.'
