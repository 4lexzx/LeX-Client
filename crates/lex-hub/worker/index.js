// El servicio en Cloudflare. Lo que decide está en Rust (lex_hub.wasm, de `src/worker.rs`):
// aquí solo se abren las puertas y se guarda la base de datos.
import { DurableObject } from "cloudflare:workers";
import service from "./lex_hub.wasm";

const now = () => Date.now() / 1000;
const LONGEST = 16 * 1024;
// Los que caben desde un mismo sitio, para que nadie pueda ocuparlo entero.
const MOST_PER_PLACE = 100;
// Un fallo de aquí no puede cruzar por lo de Rust, que se quedaría a medias: se sigue sin ello.
// El más fácil es que la base de datos llegue a su límite del día.
const calm = (f) => (...all) => {
  try {
    return f(...all) ?? 0;
  } catch {
    return 0;
  }
};

export class Hub extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    const sql = ctx.storage.sql;
    // De quién es cada cuenta: quién la usó primero. Ninguna de las dos se puede leer: son resúmenes.
    sql.exec("CREATE TABLE IF NOT EXISTS owners (key TEXT PRIMARY KEY, owner BLOB NOT NULL, since INTEGER NOT NULL) WITHOUT ROWID");
    this.doors = new Map();
    this.next = 1;
    const decoder = new TextDecoder();
    const bytes = (at, size) => new Uint8Array(this.rust.memory.buffer, at, size);
    const read = (at, size) => decoder.decode(bytes(at, size));
    this.encoder = new TextEncoder();
    this.rust = new WebAssembly.Instance(service, {
      lex: {
        send: calm((to, at, size) => this.doors.get(to)?.socket.send(read(at, size))),
        close: calm((who, at, size) => {
          const door = this.doors.get(who);
          this.doors.delete(who);
          door?.socket.close(1008, read(at, size));
        }),
        owner: calm((at, size, to) => {
          const [row] = sql.exec("SELECT owner FROM owners WHERE key = ?", read(at, size)).toArray();
          if (row) bytes(to, 16).set(new Uint8Array(row.owner));
          return row ? 1 : 0;
        }),
        own: calm((at, size, by) => {
          sql.exec("INSERT OR IGNORE INTO owners (key, owner, since) VALUES (?, ?, ?)", read(at, size), bytes(by, 16).slice().buffer, Math.floor(now()));
        }),
      },
    }).exports;
  }

  // Si lo de Rust se rompiera, se empieza de cero: todos vuelven a entrar solos.
  tell(what, ...all) {
    try {
      this.rust[what](...all);
    } catch (e) {
      console.error(e);
      this.ctx.abort(String(e));
    }
  }

  fetch(request) {
    if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket") {
      return Response.json({ people: this.rust.people() });
    }
    // En las direcciones largas, lo que va detrás de los cuatro primeros números cambia cuando uno quiere.
    const place = request.headers.get("CF-Connecting-IP")?.split(":").slice(0, 4).join(":");
    if (place && [...this.doors.values()].filter((d) => d.place === place).length >= MOST_PER_PLACE) {
      return new Response("full", { status: 429 });
    }
    const [theirs, socket] = Object.values(new WebSocketPair());
    socket.accept();
    const id = this.next++;
    this.doors.set(id, { socket, place });
    this.tell("enter", id, now());
    const gone = () => this.doors.delete(id) && this.tell("leave", id, now());
    socket.addEventListener("message", ({ data }) => {
      if (!this.doors.has(id)) return;
      if (typeof data !== "string" || data.length > LONGEST) {
        gone();
        return socket.close(1009, "too long");
      }
      const inbox = new Uint8Array(this.rust.memory.buffer, this.rust.inbox(), LONGEST + 1);
      this.tell("hear", id, this.encoder.encodeInto(data, inbox).written, now());
    });
    socket.addEventListener("close", gone);
    socket.addEventListener("error", gone);
    this.beat ??= setInterval(() => {
      this.tell("tick", now());
      if (this.doors.size) return;
      // Sin nadie, se queda dormido.
      clearInterval(this.beat);
      this.beat = undefined;
    }, 10_000);
    return new Response(null, { status: 101, webSocket: theirs });
  }
}

// Se entra por `web/functions/v1.js`; esto es para probarlo sin ella.
export default {
  fetch(request, env) {
    if (new URL(request.url).pathname !== "/v1") return new Response("LeX Client", { status: 404 });
    return env.HUB.get(env.HUB.idFromName("all"), { locationHint: "enam" }).fetch(request);
  },
};
