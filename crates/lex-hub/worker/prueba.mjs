// Prueba el servicio tal como va a Cloudflare, con lo justo de Cloudflare imitado: `node prueba.mjs`.
// Hace falta haberlo compilado antes; `publicar.ps1` hace las dos cosas.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { DatabaseSync } from "node:sqlite";

registerHooks({
  resolve: (name, context, next) =>
    name === "cloudflare:workers"
      ? { url: "data:text/javascript,export class DurableObject { constructor(ctx, env) { this.ctx = ctx; this.env = env; } }", shortCircuit: true }
      : next(name, context),
  load: (url, context, next) =>
    url.endsWith(".wasm")
      ? { format: "module", shortCircuit: true, source: `import { readFileSync } from "node:fs"; export default new WebAssembly.Module(readFileSync(new URL(${JSON.stringify(url)})));` }
      : next(url, context),
});

// Dos puntas unidas, como las de Cloudflare: lo que entra por una sale por la otra.
class Socket extends EventTarget {
  accept() {}
  send(data) {
    if (this.closed) throw new Error("cerrado");
    queueMicrotask(() => this.other.dispatchEvent(Object.assign(new Event("message"), { data })));
  }
  close(code = 1000, reason = "") {
    if (this.closed) return;
    this.closed = this.other.closed = { code, reason };
    for (const s of [this, this.other]) queueMicrotask(() => s.dispatchEvent(Object.assign(new Event("close"), { code, reason })));
  }
}
globalThis.WebSocketPair = class {
  constructor() {
    [this[0], this[1]] = [new Socket(), new Socket()];
    [this[0].other, this[1].other] = [this[1], this[0]];
  }
};
globalThis.Response = class {
  constructor(body, init = {}) {
    Object.assign(this, { body, status: init.status ?? 200, webSocket: init.webSocket });
  }
  static json(value) {
    return new this(value);
  }
};

// El reloj lo mueve la prueba.
const clock = Date.now;
let [ahead, beat] = [0, undefined];
Date.now = () => clock() + ahead;
globalThis.setInterval = (f) => ((beat = f), 1);
globalThis.clearInterval = () => (beat = undefined);

const database = new DatabaseSync(":memory:");
let broken = false;
const sql = {
  exec(query, ...values) {
    if (broken) throw new Error("se ha llegado al límite de hoy");
    const all = database.prepare(query);
    const rows = /^SELECT/.test(query) ? all.all(...values.map((v) => (v instanceof ArrayBuffer ? new Uint8Array(v) : v))) : (all.run(...values.map((v) => (v instanceof ArrayBuffer ? new Uint8Array(v) : v))), []);
    // Cloudflare devuelve los datos sueltos como ArrayBuffer.
    return { toArray: () => rows.map((r) => Object.fromEntries(Object.entries(r).map(([k, v]) => [k, v instanceof Uint8Array ? v.slice().buffer : v]))) };
  },
};

const { Hub, default: worker } = await import("./index.js");
let hub = new Hub({ storage: { sql } }, {});
const env = { HUB: { idFromName: (name) => name, get: () => hub } };
const ask = (path, upgrade, from) => worker.fetch({ url: `https://lex.example${path}`, headers: new Map([...(upgrade ? [["Upgrade", "websocket"]] : []), ...(from ? [["CF-Connecting-IP", from]] : [])]) }, env);

assert.equal((await ask("/")).status, 404);
assert.deepEqual((await ask("/v1")).body, { people: 0 });

const pause = (ms = 5) => new Promise((done) => setTimeout(done, ms));
async function join(secret, me, look, add) {
  const answer = await ask("/v1", true);
  assert.equal(answer.status, 101);
  const heard = [];
  answer.webSocket.addEventListener("message", (e) => heard.push(JSON.parse(e.data)));
  const say = (m) => answer.webSocket.send(JSON.stringify(m));
  say({ t: "hello", v: 1, secret: secret.padEnd(32, "-"), me, look });
  say({ t: "see", add });
  await pause();
  return { say, heard, socket: answer.webSocket, last: () => heard.at(-1) };
}
const [ana, beto] = ["x0000000000000001", "u0000000000000002"];
const a = await join("ana", [ana], { cape: "cape-a" }, [beto]);
assert.deepEqual(a.heard, [{ t: "hello", v: 1, people: 1 }]);
const b = await join("beto", [beto], { wings: "wings-b" }, [ana]);
assert.deepEqual(b.last(), { t: "seen", who: { [ana]: 1 }, look: { 1: { cape: "cape-a" } } });
assert.deepEqual(a.last(), { t: "seen", who: { [beto]: 2 }, look: { 2: { wings: "wings-b" } } });
b.say({ t: "look", look: { wings: "wings-c", head: "con espacios" } });
await pause();
assert.deepEqual(a.last(), { t: "seen", look: { 2: { wings: "wings-c" } } });
assert.deepEqual((await ask("/v1")).body, { people: 2 });
assert.equal(database.prepare("SELECT count(*) AS n FROM owners").get().n, 2);

// Se reinicia: la base de datos sigue sabiendo de quién es cada cuenta.
hub = new Hub({ storage: { sql } }, {});
const lie = await join("otro", [ana], { cape: "cape-mala" }, []);
const truth = await join("ana", [ana], { cape: "cape-a" }, []);
const see = await join("carla", ["x0000000000000003"], {}, [ana]);
assert.deepEqual(see.last().look, { 2: { cape: "cape-a" } });
truth.socket.close();
lie.say("a".repeat(20_000));
await pause();
assert.equal(lie.socket.closed.code, 1009);
// Demasiado seguido.
for (let i = 0; i < 100; i++) see.say({});
await pause();
assert.equal(see.socket.closed.reason, "slow down");
assert.deepEqual((await ask("/v1")).body, { people: 0 });
for (const s of [a, b]) s.socket.close();
await pause();
beat();
assert.deepEqual([hub.beat, hub.doors.size], [undefined, 0]);

// Desde un mismo sitio no caben todos, y quien no dice nada se va.
const mute = [];
for (let i = 0; i < 100; i++) mute.push(await ask("/v1", true, `2001:db8:1:2:${i}::1`));
assert.equal((await ask("/v1", true, "2001:db8:1:2:ffff::1")).status, 429);
assert.equal((await ask("/v1", true, "192.0.2.7")).status, 101);
ahead += 30_000;
beat();
assert.deepEqual([hub.beat, hub.doors.size, mute[0].webSocket.closed.reason], [undefined, 0, "silence"]);

// Sin base de datos se sigue igual.
broken = true;
const [dani, eva] = ["x0000000000000004", "x0000000000000005"];
const d = await join("dani", [dani], { cape: "cape-d" }, [eva]);
const e = await join("eva", [eva], { cape: "cape-e" }, [dani]);
assert.deepEqual([d.last().look, e.last().look].map((l) => Object.values(l)[0].cape), ["cape-e", "cape-d"]);
broken = false;
for (const s of [d, e]) s.socket.close();
await pause();
ahead += 60_000;
beat();

// Cuánto cuesta un servidor lleno: cuarenta personas que se ven todas.
const key = (i) => `x${(0x1000 + i).toString(16).padStart(16, "0")}`;
const begin = performance.now();
const crowd = [];
for (let i = 0; i < 40; i++) crowd.push(await join(`persona ${i}`, [key(i)], { cape: `cape-${i}` }, Array.from({ length: 40 }, (_, k) => key(k)).filter((k) => k !== key(i))));
await pause(20);
assert.equal(crowd[0].heard.length, 1 + 39);
const cost = performance.now() - begin - 40 * 5 - 20;
const start = performance.now();
for (let i = 0; i < 2000; i++) hub.rust.tick(Date.now() / 1000);
console.log(`bien: 40 que se ven, ${(cost / 40).toFixed(2)} ms cada uno que entra; cada repaso, ${((performance.now() - start) / 2000).toFixed(4)} ms; memoria ${hub.rust.memory.buffer.byteLength / 1024} KB`);
process.exit(0);
