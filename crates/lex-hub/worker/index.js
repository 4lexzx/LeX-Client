// El servicio en Cloudflare. Lo que decide está en Rust (lex_hub.wasm, de `src/worker.rs`):
// aquí solo se abren las puertas y se guarda la base de datos.
import { DurableObject } from "cloudflare:workers";
import service from "./lex_hub.wasm";

const now = () => Date.now() / 1000;
const LONGEST = 16 * 1024;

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
        send: (to, at, size) => {
          try {
            this.doors.get(to)?.send(read(at, size));
          } catch {
            // Se estaba yendo: su aviso de cierre viene de camino.
          }
        },
        close: (who, at, size) => this.doors.get(who)?.close(1008, read(at, size)),
        owner: (at, size, to) => {
          const [row] = sql.exec("SELECT owner FROM owners WHERE key = ?", read(at, size)).toArray();
          if (row) bytes(to, 16).set(new Uint8Array(row.owner));
          return row ? 1 : 0;
        },
        own: (at, size, by) => {
          sql.exec("INSERT OR IGNORE INTO owners (key, owner, since) VALUES (?, ?, ?)", read(at, size), bytes(by, 16).slice().buffer, Math.floor(now()));
        },
      },
    }).exports;
  }

  fetch(request) {
    if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket") {
      return Response.json({ people: this.rust.people() });
    }
    const [theirs, ours] = Object.values(new WebSocketPair());
    ours.accept();
    const id = this.next++;
    this.doors.set(id, ours);
    this.rust.enter(id, now());
    ours.addEventListener("message", ({ data }) => {
      if (typeof data !== "string" || data.length > LONGEST) return ours.close(1009, "too long");
      const inbox = new Uint8Array(this.rust.memory.buffer, this.rust.inbox(), LONGEST + 1);
      this.rust.hear(id, this.encoder.encodeInto(data, inbox).written, now());
    });
    const gone = () => {
      if (!this.doors.delete(id)) return;
      this.rust.leave(id, now());
      // Sin nadie, se queda dormido.
      if (!this.doors.size) {
        clearInterval(this.beat);
        this.beat = undefined;
      }
    };
    ours.addEventListener("close", gone);
    ours.addEventListener("error", gone);
    this.beat ??= setInterval(() => this.rust.tick(now()), 10_000);
    return new Response(null, { status: 101, webSocket: theirs });
  }
}

export default {
  fetch(request, env) {
    if (new URL(request.url).pathname !== "/v1") return new Response("LeX Client", { status: 404 });
    return env.HUB.get(env.HUB.idFromName("all"), { locationHint: "enam" }).fetch(request);
  },
};
