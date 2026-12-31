# LeX Client

Cliente para Minecraft Bedrock en Windows: módulos, HUD, cosméticos 3D y su propio launcher. Está escrito en Rust.
No está afiliado a Mojang ni a Microsoft.

## Uso

Abre `LeX Client.exe` y pulsa **JUGAR**: prepara los cosméticos, abre Minecraft y entra solo.
Dentro del juego:

- **L** abre el menú: módulos, cosméticos, skins, perfiles y ajustes. La tecla se cambia en Ajustes.
- **Editar HUD** mueve cada elemento con el ratón. El tamaño se cambia tirando de una esquina.
- **TAB** enseña la lista de jugadores de tu partida.

El inicio de Minecraft es como el de Java, con tu skin al lado de los botones. Si prefieres el del juego, apaga el módulo **Inicio estilo Java**.

El HUD solo se ve dentro de un mundo o de un servidor, como en los clientes de Java.

Con `LeX Client.exe --jugar` se entra directamente, por ejemplo desde un acceso directo.

En **Cosméticos → Armas** cada herramienta puede llevar su diseño 3D, con sus golpes, su arco y sus flechas. El material se reconoce por el color de lo forjado, y el módulo **Objeto en la mano** cambia también su tamaño y su sitio.

La mascota va siempre a tu costado, también en primera persona: gira la cabeza y ahí está. Solo se luce cuando llevas un rato sin hacer nada y no hay nadie cerca.

Si cambias de paquete de texturas, LeX rehace sus cosméticos sobre el nuevo sin salir del juego.

## Partes

| Carpeta | Qué hace |
| --- | --- |
| `crates/lex-core` | Los módulos y sus ajustes, perfiles, y el canal por el que hablan el cliente y el paquete. |
| `crates/lex-cosmetics` | Capas, alas, mascotas, cabeza, cuerpo, manos, auras, estelas, efectos y armas 3D: modelos, dibujos y animaciones, hechos por código. |
| `crates/lex-pack` | Construye el paquete de recursos de LeX sobre los que ya usas y lo pone el primero. |
| `crates/lex-ui` | La interfaz: menú, HUD, editor, cosméticos y las páginas del launcher. La comparten el juego y el launcher. |
| `crates/lex-sound` | Los sonidos de combate, calculados por código. |
| `crates/lex-client` | El cliente (`LeXClient.dll`): dibuja sobre el juego en Direct3D 11 o 12 y lee su estado. |
| `crates/lex-launcher` | El programa. Lleva dentro el cliente. |

## Compilar

Hace falta Rust con el destino `x86_64-pc-windows-gnu` y MinGW-w64 (WinLibs) en el `PATH`.

```powershell
./compilar.ps1
```

Pasa las pruebas y deja el programa en `dist/LeX Client.exe`. Con `-SinPruebas` solo compila.

```powershell
./instalar.ps1
```

Lo copia a tu usuario, pone el acceso en el escritorio y en Inicio, y quita la versión anterior si la tenías.
Se desinstala desde las Aplicaciones de Windows; tus ajustes se quedan en `%APPDATA%\lex-client`.

## Servidores con paquetes propios

Los paquetes de un servidor se descargan con normalidad, pero el de LeX se queda por encima: los cosméticos, los corazones, la hitbox y el color de golpe se siguen viendo.
Los archivos del servidor no se tocan ni se descifran.
Los cosméticos solo los ves tú.

## La vida de los demás

Si el servidor envía la vida de los jugadores, se enseña esa. Si no la envía, se calcula con los golpes que se ven y su armadura, y aparece como estimada.

## Ajustes del juego

Zoom, campo de visión, visión clara y optimizador cambian las opciones del propio Minecraft. Al apagar el módulo vuelve en el momento tu valor o, si ya lo tenías igual, el que trae el juego. «Quitar LeX» lo deja todo como estaba.
Para hacerte una skin en Minecraft, el launcher cambia el archivo de tu skin personalizada y guarda una copia de la que tenías.

## Límites conocidos

- La mira y el color del encantamiento necesitan Direct3D 12.
- LeX busca lo que necesita dentro del juego por su forma. Si una versión nueva de Minecraft lo cambia, esa función se apaga y el juego sigue igual.
- Si el juego se cierra de golpe al usar una de las funciones más delicadas, LeX la deja apagada hasta la versión siguiente y lo dice en Ajustes.

## Privacidad

Solo cuentan las teclas que recibe la ventana del juego, y nunca se guardan. No hay telemetría.
Con la lista de jugadores activa, LeX anuncia en tu red local (UDP 19190) un resumen del XUID, nunca el nombre, para que otros LeX te pongan el logo.

## Licencias

Las letras del menú son Inter (SIL OFL 1.1) y los iconos, Phosphor (MIT). Sus textos están en `crates/lex-ui/assets/letras/LICENCIAS.txt`.
