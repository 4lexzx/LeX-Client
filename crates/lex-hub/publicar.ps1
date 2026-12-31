# Sube a Cloudflare el servicio con el que los LeX se ven los cosmeticos entre si.
#   ./publicar.ps1           pasa las pruebas, lo compila y lo sube
#   ./publicar.ps1 -Probar   lo pone en marcha en este equipo, tal como corre en Cloudflare
# La primera vez se abre el navegador: entra en tu cuenta de Cloudflare y dale permiso.
param([switch]$Probar)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..\..')
function Invoke-Step { param([scriptblock]$Do) & $Do; if ($LASTEXITCODE) { throw "Fallo: $Do" } }
Invoke-Step { cargo test -p lex-link -p lex-hub }
Invoke-Step { cargo build --release -p lex-hub --lib --target wasm32-unknown-unknown --target-dir target\wasm }
Copy-Item 'target\wasm\wasm32-unknown-unknown\release\lex_hub.wasm' 'crates\lex-hub\worker\lex_hub.wasm' -Force
Set-Location 'crates\lex-hub\worker'
Invoke-Step { node prueba.mjs }
if ($Probar) { npx --yes wrangler@4 dev; return }
npx --yes wrangler@4 whoami
if ($LASTEXITCODE) { Invoke-Step { npx --yes wrangler@4 login } }
Invoke-Step { npx --yes wrangler@4 deploy }
Write-Host 'Listo. La direccion que sale arriba, con wss:// delante y /v1 detras, es la de lex_link::ADDRESS.'
