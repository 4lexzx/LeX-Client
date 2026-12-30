"""Hace el .apk de la aplicación de prueba con lo que ya está compilado.

    python -I hacer.py <liblex.so> <salida.apk> <almacén de claves> [recursos] [abi]

`recursos`: una carpeta con `resource_packs/`, `fonts/`… de un Minecraft que tengas
instalado, para probar los cosméticos. Es solo para este equipo: no se reparte.
"""
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
SDK = Path(os.environ.get("ANDROID_HOME") or Path(os.environ["LOCALAPPDATA"]) / "Android" / "Sdk")
TARGETS = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}


def newest(folder):
    return max((p for p in folder.iterdir() if p.is_dir()), key=lambda p: [int(n) for n in "".join(c if c.isdigit() else " " for c in p.name).split()])


def run(*command):
    subprocess.run([str(c) for c in command], check=True)


def main():
    lex, out, keys, *rest = sys.argv[1:]
    assets = Path(rest[0]) if rest and rest[0] != "-" else None
    abi = rest[1] if len(rest) > 1 else "arm64-v8a"
    tools, android = newest(SDK / "build-tools"), SDK / "platforms" / "android-36" / "android.jar"
    built = HERE.parent / "target" / "prueba" / TARGETS[abi] / "debug"
    with tempfile.TemporaryDirectory() as temp:
        raw, lined = Path(temp) / "a.apk", Path(temp) / "b.apk"
        run(tools / "aapt2.exe", "link", "-o", raw, "--manifest", HERE / "AndroidManifest.xml", "-I", android)
        with zipfile.ZipFile(raw, "a", zipfile.ZIP_DEFLATED) as apk:
            for name, path in [("libminecraftpe.so", built / "libminecraftpe.so"), ("libpreloader.so", built / "libpreloader.so"), ("liblex.so", Path(lex))]:
                apk.write(path, f"lib/{abi}/{name}")
            for p in sorted(assets.rglob("*")) if assets else []:
                if p.is_file():
                    apk.write(p, "assets/assets/" + p.relative_to(assets).as_posix())
        run(tools / "zipalign.exe", "-f", "-P", "16", "4", raw, lined)
        run(tools / "apksigner.bat", "sign", "--ks", keys, "--ks-pass", "pass:pruebas", "--out", Path(temp) / "c.apk", lined)
        shutil.move(Path(temp) / "c.apk", out)
    print(out, os.path.getsize(out) >> 10, "KB")


main()
