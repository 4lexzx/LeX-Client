"""Hace LeX para el celular, listo para instalarlo y para publicarlo.

    python hacer.py [novedad]…                        lo deja todo en `salida/`
    python hacer.py --app <llave> <contraseña>        añade la app de LeX, firmada con esa llave
    python hacer.py --publicar                        sube a GitHub lo que hay en `salida/publicar/`

En `salida/` queda:

    LeX-Client.mcmod     LeX, para abrirlo con LeviLauncher
    libfigura.so         el personaje de la portada, para `app/hacer.py`
    publicar/            lo que se sube: quien ya tiene LeX recibe la versión nueva sin cable

Cada novedad es una frase corta: son las que se leen en el celular al actualizar. Antes de
publicar hay que subir el número de versión en `Cargo.toml`: a quien ya la tenga no se le ofrece.

La app (`LeX-Client.apk`) es lo que descarga alguien nuevo: ella sola trae lo que falta. Se firma
siempre con la misma llave: Android no deja actualizar una app firmada con otra. `contraseña` es el
archivo que la tiene escrita. Ninguno de los dos se guarda con el código.
"""
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE / "salida"
PHONE = "aarch64-linux-android"
#: De dónde coge LeX las versiones nuevas: siempre el mismo sitio, con lo último (`lex/src/update.rs`).
TAG = "celular"


def newest(folder):
    return max((p for p in folder.iterdir() if p.is_dir()), key=lambda p: [int(n) for n in re.findall(r"\d+", p.name)])


def for_phone():
    """Con qué se compila para el celular."""
    windows = os.name == "nt"
    sdk = Path(os.environ.get("ANDROID_HOME") or Path(os.environ.get("LOCALAPPDATA", Path.home())) / "Android" / "Sdk")
    tools = next((newest(sdk / "ndk") / "toolchains" / "llvm" / "prebuilt").iterdir()) / "bin"
    clang, ar = tools / f"{PHONE}28-clang{'.cmd' if windows else ''}", tools / f"llvm-ar{'.exe' if windows else ''}"
    name = PHONE.replace("-", "_")
    # Los avisos de Rust llevan dentro la ruta de cada archivo: sin las carpetas de quien lo hace.
    cargo = os.environ.get("CARGO_HOME") or Path.home() / ".cargo"
    hide = [(Path.home(), "casa"), (cargo, "cargo"), (HERE.parent, "lex")]
    return {
        **os.environ,
        f"CARGO_TARGET_{name.upper()}_LINKER": str(clang),
        f"CARGO_TARGET_{name.upper()}_AR": str(ar),
        f"CC_{name}": str(clang),
        f"AR_{name}": str(ar),
        "CARGO_ENCODED_RUSTFLAGS": "\x1f".join(f"--remap-path-prefix={path}={short}" for path, short in hide),
    }


def private(library):
    """Lo que no debe ir en algo que se publica: carpetas o el nombre de quien lo hace."""
    data = library.read_bytes().lower()
    user = Path.home().name.lower().encode()
    return [w.decode() for w in (b"users\\" + user, b"/home/" + user, b"/users/" + user) if w in data]


def make(news):
    subprocess.run(["cargo", "build", "--release", "--target", PHONE, "-p", "lex", "-p", "figura", "--target-dir", "target/publicar"], cwd=HERE, env=for_phone(), check=True)
    made = HERE / "target" / "publicar" / PHONE / "release"
    for name in ("liblex.so", "libfigura.so"):
        if found := private(made / name):
            sys.exit(f"{name} lleva dentro {found}: no se puede publicar")
    OUT.mkdir(exist_ok=True)
    shutil.copy(made / "libfigura.so", OUT)
    subprocess.run(["cargo", "run", "-p", "lex", "--example", "instalable", "--", made / "liblex.so", OUT / "LeX-Client.mcmod", "-", *news], cwd=HERE, check=True)


def with_app(keys, password):
    ready = OUT / "publicar"
    app, news = ready / "LeX-Client.apk", ready / "novedades.json"
    subprocess.run([sys.executable, HERE / "app" / "hacer.py", OUT / "LeX-Client.mcmod", OUT / "libfigura.so", app, keys, password], cwd=HERE, check=True)
    list_ = json.loads(news.read_text(encoding="utf-8"))
    data = app.read_bytes()
    # Así la app sabe que hay otra más nueva, y que la que descarga es esta.
    list_["app"] = {"version": list_["version"], "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
    news.write_text(json.dumps(list_, ensure_ascii=False, indent=2), encoding="utf-8")


def publish():
    ready = OUT / "publicar"
    # La lista, la última: hasta que está, nadie ve que hay algo nuevo.
    files = sorted(ready.iterdir(), key=lambda p: p.name == "novedades.json")
    if subprocess.run(["gh", "release", "view", TAG], cwd=HERE, capture_output=True).returncode:
        sys.exit(f"Falta crear la publicación «{TAG}» en GitHub")
    for one in files:
        subprocess.run(["gh", "release", "upload", TAG, one, "--clobber"], cwd=HERE, check=True)
        print("subido", one.name)


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["--publicar"]:
            publish()
        case ["--app", keys, password]:
            with_app(Path(keys).resolve(), Path(password).resolve())
        case news:
            make(news)
