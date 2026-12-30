"""Hace la app de LeX para el celular: su icono, su portada y el botón JUGAR.

    python hacer.py <LeX-Client.mcmod> <libfigura.so> <salida.apk> <llave> [contraseña]

`libfigura.so` es la caja `figura`, que dibuja al personaje. Dentro va LeX, listo para ponerlo. Se
firma siempre con la misma llave: Android no deja actualizar una app firmada con otra. La
contraseña puede ser el archivo donde está escrita.
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
CODE = HERE.parent.parent / "crates"
SDK = Path(os.environ.get("ANDROID_HOME") or Path(os.environ["LOCALAPPDATA"]) / "Android" / "Sdk")
#: Lo que se comparte con la versión de PC: el logo y la letra.
LOGO = CODE / "lex-launcher" / "assets" / "logo-mark.png"
FONT = CODE / "lex-ui" / "assets" / "letras" / "Inter.ttf"


def newest(folder):
    return max((p for p in folder.iterdir() if p.is_dir()), key=lambda p: [int(n) for n in re.findall(r"\d+", p.name)])


def run(*command):
    subprocess.run([str(c) for c in command], check=True)


def main():
    lex, figure, out, keys, *rest = sys.argv[1:]
    version = re.search(r'^version = "([\d.]+)"', (HERE.parent / "Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
    major, minor, patch = (int(n) for n in version.split("."))
    password = rest[0] if rest else "android"
    password = f"file:{password}" if Path(password).is_file() else f"pass:{password}"
    tools, android = newest(SDK / "build-tools"), SDK / "platforms" / "android-36" / "android.jar"
    with tempfile.TemporaryDirectory() as temp:
        t = Path(temp)
        shutil.copytree(HERE / "res", t / "res")
        images = t / "res" / "drawable-nodpi"
        images.mkdir(exist_ok=True)
        shutil.copy(LOGO, images / "lobo.png")
        run(tools / "aapt2.exe", "compile", "--dir", t / "res", "-o", t / "res.zip")
        run(tools / "aapt2.exe", "link", "-o", t / "a.apk", "--manifest", HERE / "AndroidManifest.xml", "-I", android, "--java", t / "gen",
            "--version-name", version, "--version-code", major * 10000 + minor * 100 + patch, t / "res.zip")
        sources = [*(HERE / "src").rglob("*.java"), *(t / "gen").rglob("*.java")]
        run("javac", "-nowarn", "-encoding", "UTF-8", "--release", "11", "-cp", android, "-d", t / "clases", *sources)
        (t / "dex").mkdir()
        run(tools / "d8.bat", "--release", "--min-api", "28", "--lib", android, "--output", t / "dex", *(t / "clases").rglob("*.class"))
        with zipfile.ZipFile(t / "a.apk", "a", zipfile.ZIP_DEFLATED) as apk:
            apk.write(t / "dex" / "classes.dex", "classes.dex")
            apk.write(FONT, "assets/Inter.ttf")
            # Sin comprimir: se entrega tal cual, sin copiarlo antes.
            apk.write(lex, "assets/LeX-Client.mcmod", zipfile.ZIP_STORED)
            # Y la biblioteca igual: el sistema la usa desde dentro de la app.
            apk.write(figure, "lib/arm64-v8a/libfigura.so", zipfile.ZIP_STORED)
        run(tools / "zipalign.exe", "-f", "-P", "16", "4", t / "a.apk", t / "b.apk")
        run(tools / "apksigner.bat", "sign", "--ks", keys, "--ks-pass", password, "--out", t / "c.apk", t / "b.apk")
        Path(out).parent.mkdir(parents=True, exist_ok=True)
        shutil.move(t / "c.apk", out)
    print(out, round(os.path.getsize(out) / 1e6, 1), "MB", version)


main()
