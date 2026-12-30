//! Lo que se le da a la tarjeta gráfica: sus programas, y los puntos de cada cara.

use lex_cosmetics::draw::Quad;

use crate::actor::Actor;
use crate::rig::{MOST, Now};

/// Las caras: cada punto va con su hueso, y con la luz que le toca a su cara: más por arriba y
/// menos por los lados y por debajo. Las cuentas son las de `lex_cosmetics::draw`. Como en el
/// juego, cuanto menos opaco es algo, más luz propia tiene.
pub const PAINT: [&str; 2] = [
    "uniform mat4 eye;
layout(std140) uniform Bones { vec4 bones[MOST * 3]; };
layout(location = 0) in vec3 at;
layout(location = 1) in vec2 place;
layout(location = 2) in vec3 side;
layout(location = 3) in vec2 kind;
EACH out vec2 spot;
flat out float lit;
void main() {
    int bone = int(kind.x) * 3;
    vec4 x = bones[bone], y = bones[bone + 1], z = bones[bone + 2], p = vec4(at, 1.0);
    gl_Position = eye * vec4(dot(x, p), dot(y, p), dot(z, p), 1.0);
    spot = place;
    vec3 a = cross(y.xyz, z.xyz), b = cross(z.xyz, x.xyz), c = cross(x.xyz, y.xyz);
    vec3 n = vec3(dot(a, side), dot(b, side), dot(c, side));
    n *= (kind.y == 0.0 ? -1.0 : -kind.y * sign(dot(x.xyz, a))) / max(length(n), 1e-6);
    float lamps = max(dot(n, vec3(0.2, 0.86, -0.47)), 0.0) + max(dot(n, vec3(-0.2, 0.86, 0.47)), 0.0);
    float own = max(min(0.46 + 0.6 * lamps, 1.0), 0.46 + 0.12 * abs(n.x));
    lit = abs(kind.y) > 1.5 ? 1.0 : own + (1.0 - own) * MORE;
}",
    "uniform sampler2D art;
EACH in vec2 spot;
flat in float lit;
out vec4 color;
void main() {
    vec4 c = textureLod(art, spot, 0.0);
    if (c.a < 0.003) discard;
    color = vec4(c.rgb * (1.0 - (1.0 - lit) * c.a), 1.0);
}",
];
/// Una sombra redonda en el suelo.
pub const SHADE: [&str; 2] = [
    "uniform mat4 eye;
uniform vec4 spot;
out vec2 off;
void main() {
    off = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    gl_Position = eye * vec4(spot.x + off.x * spot.z, 0.0, spot.y + off.y * spot.z, 1.0);
}",
    "uniform vec4 spot;
in vec2 off;
out vec4 color;
void main() { float k = max(1.0 - dot(off, off), 0.0); color = vec4(0.0, 0.0, 0.0, spot.w * k * (2.0 - k)); }",
];
/// El fondo, entero.
pub const BACK: [&str; 2] = [
    "out vec2 spot;
void main() { spot = vec2(gl_VertexID & 1, gl_VertexID >> 1); gl_Position = vec4(spot * 2.0 - 1.0, 0.0, 1.0); spot.y = 1.0 - spot.y; }",
    "uniform sampler2D art;
in vec2 spot;
out vec4 color;
void main() { color = vec4(textureLod(art, spot, 0.0).rgb, 1.0); }",
];
/// Cuadraditos de luz.
pub const DOTS: [&str; 2] = [
    "layout(location = 0) in vec3 at;
out float lit;
void main() { gl_Position = vec4(at.xy, 0.0, 1.0); lit = at.z; }",
    "in float lit;
out vec4 color;
void main() { color = vec4(vec3(0.78, 0.9, 1.0) * lit, 1.0); }",
];

/// Un punto de una cara: su sitio respecto a su hueso, su lugar en el dibujo, hacia dónde mira
/// la cara, cuál es su hueso, y cómo le da la luz: 2 si brilla, 1 si es de algo cerrado, -1 si
/// además está del revés, y 0 si se ve por los dos lados.
pub type Point = [f32; 10];
/// Lo que ocupan los huesos de una pieza. Cada una tiene que empezar en un múltiplo de 256.
pub const ROOM: usize = MOST * size_of::<Now>();
const _: () = assert!(ROOM.is_multiple_of(256));

/// Un programa, listo para compilar. `head`: la versión; `each`: dónde se mira el dibujo de cada
/// punto, si en cada una de sus muestras o en una sola.
pub fn source(head: &str, each: &str, body: &str) -> String {
    format!("#version {head} es\nprecision highp float;\n{}", body.replace("EACH ", each).replace("MOST", &MOST.to_string()).replace("MORE", MORE))
}

/// Los puntos de todas las caras, pieza por pieza.
pub fn points(actor: &Actor) -> Vec<[Point; 4]> {
    let sizes = actor.sheets().map(|all| [all[0].w as f32, all[0].h as f32]);
    actor.faces().zip(sizes).flat_map(|(all, size)| all.iter().map(move |(q, bone)| face(q, *bone, size))).collect()
}

/// Luz de más: la portada es de noche, y se le tiene que ver bien.
const MORE: &str = "0.35";

/// Los cuatro puntos de una cara, con su dibujo de 0 a 1.
fn face(q: &Quad, bone: usize, [w, h]: [f32; 2]) -> [Point; 4] {
    let [u0, v0, u1, v1] = q.uv;
    // Un pelo hacia dentro: justo en el borde saldría el dibujo de al lado.
    let [u0, v0, u1, v1] = [(u0 + 0.01) / w, (v0 + 0.01) / h, (u1 - 0.01) / w, (v1 - 0.01) / h];
    let (corners, places) = (q.corners(), [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]);
    let [a, b, _, d] = corners;
    let (u, v): ([f32; 3], [f32; 3]) = (std::array::from_fn(|i| b[i] - a[i]), std::array::from_fn(|i| d[i] - a[i]));
    let side = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let len = side.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
    let [i, j, k] = side.map(|v| v / len);
    let kind = if q.glow { 2.0 } else { f32::from(q.closed) };
    std::array::from_fn(|n| {
        let ([x, y, z], [u, v]) = (corners[n], places[n]);
        [x, y, z, u, v, i, j, k, bone as f32, kind]
    })
}
