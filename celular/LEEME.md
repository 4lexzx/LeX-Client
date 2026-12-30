# LeX Client para celular

LeX para el Minecraft Bedrock de Android: los módulos, el HUD, los cosméticos 3D y el menú de la versión de PC, hechos para jugar con los dedos o con teclado y ratón. Está escrito en Rust.
Es un proyecto aparte: de la versión de PC solo lee lo que es común, sin cambiarlo.
No está afiliado a Mojang ni a Microsoft.

## Instalar

Solo hay que descargar [**LeX-Client.apk**](https://github.com/4lexzx/LeX-Client/releases/download/celular/LeX-Client.apk). Hace falta Android 9 o posterior, un celular de 64 bits y tener Minecraft 1.26.71 o posterior, instalado desde Google Play.

1. Abre LeX y toca **PREPARAR LEX**. Descarga LeviLauncher de su página oficial, comprueba que es el auténtico y Android te pregunta. Si pide permiso para que LeX instale apps, actívalo y vuelve; después, **Instalar**.
2. Se abre LeviLauncher: toca **Aceptar**, que es su licencia, y luego **Confirmar**, que le pone LeX. Si antes Google pregunta por un perfil de Play Juegos, no hace falta: **Cancelar**.
3. Vuelve a LeX y toca **JUGAR**.

Los dos primeros pasos son solo la primera vez. LeviLauncher es una app gratuita, de otros autores, que es la que abre Minecraft con LeX puesto.
Si ya lo usabas con otra versión de Minecraft, elige antes en él la que tienes instalada.

## Uso

Abre la app **LeX** y pulsa **JUGAR**: abre tu propio Minecraft con todo puesto.
Dentro del juego:

- El botón con el logo de LeX abre el menú: módulos, cosméticos, perfiles y ajustes.
- **Editar HUD** mueve cada elemento con el dedo. El tamaño se cambia tirando de una esquina.
- Con teclado y ratón los botones se quitan solos y todo va con teclas: **L** abre el menú, y las demás se eligen en Ajustes.

## Versiones nuevas

Al abrirse, LeX mira si hay una versión nueva en la publicación `celular` de este repositorio. La descarga, comprueba cada archivo y la deja puesta para la próxima vez que abras el juego: no hace falta ningún cable.
Con datos del celular o con una red de uso medido avisa antes de descargar. En Ajustes se elige si se ponen solas, si solo avisa o si no busca.

## Servidores

En los servidores LeX lleva un paquete ligero, solo con los cosméticos que tienes puestos y los últimos que has usado: así entran mucho antes y van más fluidos. Si dentro de uno te pones algo que no va en él, se ve al volver a entrar.
En tus mundos están todos siempre.
Los cosméticos solo los ves tú.

## Partes

| Carpeta | Qué hace |
| --- | --- |
| `lex` | LeX dentro del juego (`liblex.so`): dibuja sobre él, lee su estado y le pone el paquete de cosméticos. |
| `cosmeticos` | Los cosméticos de la versión de PC, dibujados con el procesador de un celular. |
| `sonido` | Los sonidos de combate, por AAudio. |
| `figura` | Tu personaje vivo en la portada de la app (`libfigura.so`). |
| `app` | La app de LeX: la portada, el botón JUGAR y lo que hace falta la primera vez. |
| `prueba` | Un juego y un lanzador de mentira, para probar LeX sin Minecraft. |

## Compilar

Hace falta Rust con el destino `aarch64-linux-android`, el SDK de Android con su NDK y Python.

```powershell
python hacer.py "Lo que trae esta versión."
```

Deja en `salida/` el archivo que se abre con LeviLauncher y, en `salida/publicar/`, lo que se sube para que los celulares que ya tienen LeX reciban la versión.
La app que descarga alguien nuevo se añade aparte, firmada siempre con la misma llave. La de LeX no está en este repositorio; la huella SHA-256 de su certificado es `be87973ee9b569778c5d3eb1315d1b4f95e68f8933c78c53cc45fcdcfe4204f9`.

```powershell
python hacer.py --app <llave> <archivo con su contraseña>
```

Y para subirlo todo:

```powershell
python hacer.py --publicar
```

## Límites conocidos

- Está probado con Minecraft 1.26.71. LeX busca lo que necesita dentro del juego: con una versión posterior, lo que no encuentra se queda apagado y el juego sigue igual.
- La física de los objetos en el suelo y las multitudes ligeras todavía son solo de la versión de PC.
- Si el juego se cierra de golpe al usar una de las funciones más delicadas, LeX la deja apagada hasta la versión siguiente.

## Privacidad

No hay telemetría. LeX solo se conecta a GitHub, para saber si hay una versión nueva y para descargarla, sin decir qué celular es.
Con la lista de jugadores activa, anuncia en tu red local (UDP 19190) un resumen del XUID, nunca el nombre, para que otros LeX te pongan el logo.
