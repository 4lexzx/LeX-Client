// Mods que viven en el pack (funcionan en cualquier servidor porque los dibuja
// el propio juego): color de golpe, hitbox, tu nombre en F5, brillo de
// encantamiento e interfaz transparente. Sus ajustes salen de client.json (los
// guarda la DLL); lo que cambia en vivo lo repinta la DLL sobre estas texturas.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { GLINT_ACTOR, GLINT_ITEM, HITBOX, HITBOX_SELF, NAMETAG } from '../shared/telemetry.mjs';

const MODULE = {
  hitColor: 'Color de golpe',
  hitbox: 'Hitbox',
  nametag: 'Nombre en F5',
  glint: 'Brillo de encantamiento',
  gui: 'Interfaz transparente',
};

// ARGB de la DLL -> [r, g, b, a] de 0 a 1.
export const argb = (n) => [(n >>> 16) & 255, (n >>> 8) & 255, n & 255, (n >>> 24) & 255].map((v) => v / 255);

// Ajustes de los modulos tal como los guardo la DLL. Sin archivo: lo de fabrica.
export function readModuleSettings(configPath) {
  let modules = {};
  try {
    modules = JSON.parse(readFileSync(configPath, 'utf8')).modules ?? {};
  } catch {
    // primera vez: valores por defecto
  }
  const m = (key) => modules[MODULE[key]] ?? null;
  const on = (key, fallback) => m(key)?.enabled ?? fallback;
  const set = (key, name, fallback) => m(key)?.settings?.[name] ?? fallback;
  return {
    hitColor: { enabled: on('hitColor', true), color: argb(set('hitColor', 'Color', 0xb340a6ff)), rgb: Boolean(set('hitColor', 'RGB', false)) },
    hitbox: { enabled: on('hitbox', false), color: argb(set('hitbox', 'Color', 0xffffffff)), self: Boolean(set('hitbox', 'Tu hitbox en F5', true)) },
    nametag: { enabled: on('nametag', true) },
    glint: {
      enabled: on('glint', true),
      intensity: Number(set('glint', 'Fuerza', 1)),
      tinted: Boolean(set('glint', 'Color propio', false)),
      color: argb(set('glint', 'Color', 0xffff4fd8)),
    },
    gui: { enabled: on('gui', false), opacity: Number(set('gui', 'Opacidad', 0.6)) },
  };
}

// Lo que se copia del juego instalado: el control de render del jugador en
// tercera persona y las texturas del brillo.
export function readVanillaExtras(gameDir, { findEntry, decodePng }) {
  const archive = (...p) => join(gameDir, 'data', 'resource_packs', 'vanilla', '__brarchive', ...p);
  const out = { playerControllers: null, glint: {} };
  try {
    const raw = findEntry(readFileSync(archive('render_controllers.brarchive')), 'player.render_controllers.json');
    if (raw) out.playerControllers = JSON.parse(raw.toString('utf8')).render_controllers;
  } catch {
    // sin el control del juego no se cambia el color de golpe
  }
  try {
    const misc = readFileSync(archive('textures', 'misc.brarchive'));
    for (const [key, name] of [['item', 'enchanted_item_glint.png'], ['actor', 'enchanted_actor_glint.png']]) {
      const raw = findEntry(misc, name);
      const image = raw && decodePng(raw);
      if (image) out.glint[key] = image;
    }
  } catch {
    // sin brillo del juego se usa uno generado
  }
  return out;
}

// Reescala (vecino mas cercano) a un cuadrado de lado `size`.
export function resize(src, size) {
  const data = new Uint8ClampedArray(size * size * 4);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const sx = Math.min(src.width - 1, Math.floor(((x + 0.5) * src.width) / size));
      const sy = Math.min(src.height - 1, Math.floor(((y + 0.5) * src.height) / size));
      data.set(src.data.subarray((sy * src.width + sx) * 4, (sy * src.width + sx) * 4 + 4), (y * size + x) * 4);
    }
  }
  return { width: size, height: size, data };
}

// Brillo generado si no se encontro el del juego: vetas diagonales moradas.
export function fallbackGlint(size) {
  const data = new Uint8ClampedArray(size * size * 4);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const v = 0.5 + 0.5 * Math.sin(((x + y) / size) * Math.PI * 6) * Math.cos(((x - y) / size) * Math.PI * 2);
      data.set([Math.round(140 * v), Math.round(60 * v), Math.round(200 * v), 255], (y * size + x) * 4);
    }
  }
  return { width: size, height: size, data };
}

// Mismo calculo que la DLL (Modules.cpp, tintGlint): brillo * intensidad y,
// con color propio, la luminancia del original pintada con ese color.
export function tintGlint(base, { intensity = 1, tinted = false, color = [1, 1, 1, 1] }) {
  const data = new Uint8ClampedArray(base.data.length);
  const k = Math.max(0, Math.min(2, intensity));
  for (let i = 0; i < data.length; i += 4) {
    const [r, g, b, a] = base.data.subarray(i, i + 4);
    if (tinted) {
      const l = Math.max(r, g, b);
      data[i] = l * color[0] * k;
      data[i + 1] = l * color[1] * k;
      data[i + 2] = l * color[2] * k;
    } else {
      data[i] = r * k;
      data[i + 1] = g * k;
      data[i + 2] = b * k;
    }
    data[i + 3] = a;
  }
  return { width: base.width, height: base.height, data };
}

const solid = (w, h, rgba) => {
  const data = new Uint8ClampedArray(w * h * 4);
  for (let i = 0; i < data.length; i += 4) data.set(rgba, i);
  return { width: w, height: h, data };
};
const byte = (c) => c.map((v) => Math.round(Math.max(0, Math.min(1, v)) * 255));

// Aristas de una caja de 0.6 x 1.8 bloques (como la del juego).
export function hitboxBones(name) {
  const W = 4.8;
  const H = 28.8;
  const t = 0.35;
  const cubes = [];
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) cubes.push({ origin: [sx * W - t / 2, 0, sz * W - t / 2], size: [t, H, t], uv: [0, 0] });
  for (const y of [0, H]) {
    for (const s of [-1, 1]) {
      cubes.push({ origin: [-W, y - t / 2, s * W - t / 2], size: [2 * W, t, t], uv: [0, 0] });
      cubes.push({ origin: [s * W - t / 2, y - t / 2, -W], size: [t, t, 2 * W], uv: [0, 0] });
    }
  }
  return [{ name, pivot: [0, 0, 0], cubes }];
}

// Anade todo al pack. `ctx` son las piezas de buildPack.
export function applyExtras(ctx, { modules, vanilla, encodePng, IN_WORLD, LOCAL }) {
  const { d, show, files, geometry, controllers, animations, hud } = ctx;

  // --- color de golpe: el tinte del propio juego, como un pack de texturas.
  // Se cambia el control de tercera persona del juego (no uno nuevo): si un
  // servidor trae su propio jugador, este control sigue siendo el que usa.
  const third = vanilla.playerControllers?.['controller.render.player.third_person'];
  if (modules.hitColor.enabled && third) {
    const [r, g, b, a] = modules.hitColor.color;
    const wave = (shift) => `0.5 + 0.5 * math.sin(query.life_time * 160 + ${shift})`;
    controllers['controller.render.player.third_person'] = {
      ...structuredClone(third),
      is_hurt_color: modules.hitColor.rgb
        ? { r: wave(0), g: wave(120), b: wave(240), a: a.toFixed(3) }
        : { r: r.toFixed(3), g: g.toFixed(3), b: b.toFixed(3), a: a.toFixed(3) },
    };
  }

  // --- hitbox: aristas de la caja de cada jugador. La DLL repinta su color
  // (transparente con el modulo apagado); aqui va el de client.json.
  d.geometry.lex_hb = 'geometry.lex.hitbox';
  geometry.push({
    description: { identifier: 'geometry.lex.hitbox', texture_width: 16, texture_height: 16, visible_bounds_width: 2, visible_bounds_height: 3, visible_bounds_offset: [0, 1, 0] },
    bones: hitboxBones('lexHitbox'),
  });
  const hb = modules.hitbox;
  d.textures.lex_hb = 'textures/lex/t/hb';
  d.textures.lex_hbs = 'textures/lex/t/hbs';
  files.set('textures/lex/t/hb.png', encodePng(solid(HITBOX, HITBOX, hb.enabled ? byte(hb.color) : [0, 0, 0, 0])));
  files.set('textures/lex/t/hbs.png', encodePng(solid(HITBOX_SELF, HITBOX_SELF, hb.enabled && hb.self ? byte(hb.color) : [0, 0, 0, 0])));
  // Un solo control para los demas y para ti (cada control cuesta por jugador).
  show('lex_hitbox', {
    geometry: 'Geometry.lex_hb',
    materials: [{ '*': 'Material.lex_blend' }],
    arrays: { textures: { 'Array.hb': ['Texture.lex_hb', 'Texture.lex_hbs'] } },
    textures: [`Array.hb[${LOCAL} ? 1 : 0]`],
  }, `${IN_WORLD} && (${LOCAL} ? !variable.is_first_person : (!query.is_invisible && query.distance_from_camera < 48))`);

  // --- tu nombre con el logo, encima de ti en F5 (el juego no dibuja el tuyo).
  d.geometry.lex_nt = 'geometry.lex.nametag';
  const plateW = 22.4;
  const plateH = (plateW * NAMETAG.h) / NAMETAG.w;
  geometry.push({
    description: { identifier: 'geometry.lex.nametag', texture_width: NAMETAG.w, texture_height: NAMETAG.h, visible_bounds_width: 3, visible_bounds_height: 4, visible_bounds_offset: [0, 2, 0] },
    bones: [{ name: 'lexNametag', pivot: [0, 37, 0], cubes: [{ origin: [-plateW / 2, 37 - plateH / 2, 0], size: [plateW, plateH, 0], uv: { north: { uv: [0, 0], uv_size: [NAMETAG.w, NAMETAG.h] } } }] }],
  });
  d.textures.lex_nt = 'textures/lex/t/nt';
  files.set('textures/lex/t/nt.png', encodePng(solid(NAMETAG.w, NAMETAG.h, [0, 0, 0, 0])));
  const selfF5 = `${IN_WORLD} && ${LOCAL} && !variable.is_first_person`;
  animations['animation.lex.nametag'] = {
    loop: true,
    bones: { lexNametag: { rotation: ['-query.camera_rotation(0)', '180 + query.camera_rotation(1) - query.body_y_rotation', 0], position: [0, 'query.is_sneaking ? -4 : 0', 0] } },
  };
  d.animations.lex_nt = 'animation.lex.nametag';
  d.scripts.animate.push({ lex_nt: selfF5 });
  show('lex_nametag', {
    rebuild_animation_matrices: true,
    geometry: 'Geometry.lex_nt',
    materials: [{ '*': 'Material.lex_blend' }],
    textures: ['Texture.lex_nt'],
  }, selfF5);

  // --- brillo de encantamiento: las texturas del juego con tamano propio para
  // que la DLL las repinte; de base, el color y la intensidad de client.json.
  const glints = {};
  for (const [key, size] of [['item', GLINT_ITEM], ['actor', GLINT_ACTOR]]) {
    const base = vanilla.glint[key] ? resize(vanilla.glint[key], size) : fallbackGlint(size);
    glints[key] = base;
    const look = modules.glint.enabled ? modules.glint : { intensity: 1 };
    files.set(`textures/misc/enchanted_${key}_glint.png`, encodePng(tintGlint(base, look)));
  }

  // --- interfaz transparente: la barra de objetos del HUD con menos opacidad.
  if (modules.gui.enabled) {
    const v = Math.max(0.05, Math.min(1, modules.gui.opacity));
    Object.assign(hud, {
      hotbar_slot_image: { alpha: v },
      start_cap_image: { alpha: +(0.65 * v).toFixed(3) },
      heart_image: { alpha: +(0.65 * v).toFixed(3) },
    });
  }
  return { glints };
}

// El modulo de brillo de antes ponia glint_strength a 0 en options.txt y el
// juego lo guardaba: sin brillo en ningun sitio. Se devuelve a 1 (solo si es 0).
export function fixGlintOption(files) {
  for (const path of files) {
    if (!existsSync(path)) continue;
    const text = readFileSync(path, 'utf8');
    const fixed = text.replace(/^glint_strength:0(?:\.0+)?(?=\r?$)/m, 'glint_strength:1');
    if (fixed !== text) writeFileSync(path, fixed);
  }
}
