# Instala LeX Client para tu usuario: lo copia, pone el acceso en el escritorio y
# en Inicio, y lo apunta en "Aplicaciones" de Windows. Quita la version vieja.
#   ./instalar.ps1             instala dist\LeX Client.exe
#   ./instalar.ps1 otro.exe    instala ese
param([string]$Programa = (Join-Path $PSScriptRoot 'dist\LeX Client.exe'))
$ErrorActionPreference = 'Stop'
$carpeta = Join-Path $env:LOCALAPPDATA 'Programs\LeX Client'
$destino = Join-Path $carpeta 'LeX Client.exe'
$apuntes = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
if (-not (Test-Path $Programa)) { throw "No esta $Programa. Compilalo antes con compilar.ps1" }

# El launcher que este abierto se cierra; Minecraft se queda como esta.
Get-Process 'LeX Client' -ErrorAction SilentlyContinue | ForEach-Object {
  [void]$_.CloseMainWindow()
  if (-not $_.WaitForExit(4000)) { $_ | Stop-Process -Force; [void]$_.WaitForExit(4000) }
}

# La version vieja. Tus ajustes no estan ahi: no se tocan.
$vieja = Get-ChildItem $apuntes | Get-ItemProperty | Where-Object { $_.UninstallString -like '*\Programs\lex-client\Uninstall LeX Client.exe*' }
foreach ($v in $vieja) {
  $quitar = [regex]::Match($v.UninstallString, '^"([^"]+)"').Groups[1].Value
  if (Test-Path $quitar) {
    Write-Host "Quitando $($v.DisplayName)..."
    # Con _?= no se copia a otro sitio para borrarse, asi que se puede esperar.
    Start-Process $quitar -ArgumentList '/currentuser', '/S', "_?=$(Split-Path $quitar)" -Wait
    $resto = Split-Path $quitar
    if ((Test-Path $resto) -and -not (Test-Path (Join-Path $resto 'LeX Client.exe'))) { Remove-Item $resto -Recurse -Force }
  }
}

New-Item -ItemType Directory -Force $carpeta | Out-Null
Copy-Item $Programa $destino -Force
Copy-Item (Join-Path $PSScriptRoot 'desinstalar.ps1') $carpeta -Force
$version = (Get-Item $destino).VersionInfo.ProductVersion

$w = New-Object -ComObject WScript.Shell
foreach ($sitio in [Environment]::GetFolderPath('Desktop'), [Environment]::GetFolderPath('Programs')) {
  $a = $w.CreateShortcut((Join-Path $sitio 'LeX Client.lnk'))
  $a.TargetPath = $destino
  $a.WorkingDirectory = $carpeta
  $a.IconLocation = "$destino,0"
  $a.Description = 'LeX Client para Minecraft Bedrock'
  $a.Save()
}

$clave = Join-Path $apuntes 'LeXClient'
New-Item $clave -Force | Out-Null
$datos = @{
  DisplayName     = 'LeX Client'
  DisplayVersion  = "$version"
  DisplayIcon     = "$destino,0"
  Publisher       = 'LeX'
  InstallLocation = $carpeta
  UninstallString = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$carpeta\desinstalar.ps1`""
}
foreach ($d in $datos.GetEnumerator()) { New-ItemProperty $clave -Name $d.Key -Value $d.Value -Force | Out-Null }
$kb = [int]((Get-ChildItem $carpeta -File | Measure-Object Length -Sum).Sum / 1KB)
foreach ($d in @{ EstimatedSize = $kb; NoModify = 1; NoRepair = 1 }.GetEnumerator()) { New-ItemProperty $clave -Name $d.Key -Value $d.Value -PropertyType DWord -Force | Out-Null }
Write-Host "Listo: LeX Client $version esta en tu escritorio."
