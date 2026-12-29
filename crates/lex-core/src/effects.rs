//! Los efectos de poción, con el nombre que les da el juego.

use crate::value::Color;

pub struct Effect {
    /// Como lo llama el juego por dentro: su icono es `<id>_effect`.
    pub id: &'static str,
    pub name: &'static str,
    /// El color de su poción.
    pub color: Color,
}

const fn one(id: &'static str, name: &'static str, [r, g, b]: [u8; 3]) -> Effect {
    Effect { id, name, color: Color::rgb(r, g, b) }
}

/// En el orden del juego: el primero es el número 1.
pub const ALL: [Effect; 38] = [
    one("speed", "Velocidad", [0x33, 0xEB, 0xFF]),
    one("slowness", "Lentitud", [0x8B, 0xAF, 0xE0]),
    one("haste", "Prisa minera", [0xD9, 0xC0, 0x43]),
    one("mining_fatigue", "Fatiga de extracción", [0x4A, 0x42, 0x17]),
    one("strength", "Fuerza", [0xFF, 0xC7, 0x00]),
    one("instant_health", "Salud instantánea", [0xF8, 0x24, 0x23]),
    one("instant_damage", "Daño instantáneo", [0xA9, 0x65, 0x6A]),
    one("jump_boost", "Impulso en salto", [0xFD, 0xFF, 0x84]),
    one("nausea", "Náuseas", [0x55, 0x1D, 0x4A]),
    one("regeneration", "Regeneración", [0xCD, 0x5C, 0xAB]),
    one("resistance", "Resistencia", [0x91, 0x46, 0xF0]),
    one("fire_resistance", "Resistencia al fuego", [0xFF, 0x99, 0x00]),
    one("water_breathing", "Respiración acuática", [0x98, 0xDA, 0xC0]),
    one("invisibility", "Invisibilidad", [0xF6, 0xF6, 0xF6]),
    one("blindness", "Ceguera", [0x1F, 0x1F, 0x23]),
    one("night_vision", "Visión nocturna", [0xC2, 0xFF, 0x66]),
    one("hunger", "Hambre", [0x58, 0x76, 0x53]),
    one("weakness", "Debilidad", [0x48, 0x4D, 0x48]),
    one("poison", "Veneno", [0x87, 0xA3, 0x63]),
    one("wither", "Wither", [0x73, 0x61, 0x56]),
    one("health_boost", "Salud mejorada", [0xF8, 0x7D, 0x23]),
    one("absorption", "Absorción", [0x25, 0x52, 0xA5]),
    one("saturation", "Saturación", [0xF8, 0x24, 0x23]),
    one("levitation", "Levitación", [0xCE, 0xFF, 0xFF]),
    one("fatal_poison", "Veneno", [0x4E, 0x93, 0x31]),
    one("conduit_power", "Poder de conducto", [0x1D, 0xC2, 0xD1]),
    one("slow_falling", "Caída lenta", [0xF3, 0xCF, 0xB9]),
    one("bad_omen", "Mal presagio", [0x0B, 0x61, 0x38]),
    one("village_hero", "Héroe de la aldea", [0x44, 0xFF, 0x44]),
    one("darkness", "Oscuridad", [0x44, 0xFF, 0x44]),
    one("trial_omen", "Presagio de prueba", [0x16, 0xA6, 0xA6]),
    one("wind_charged", "Con carga de viento", [0xBD, 0xC9, 0xFF]),
    one("weaving", "Tejedura", [0x78, 0x69, 0x5A]),
    one("oozing", "Exudación", [0x99, 0xFF, 0xA3]),
    one("infested", "Infestado", [0x8C, 0x9B, 0x8C]),
    one("raid_omen", "Presagio de asalto", [0xDE, 0x40, 0x58]),
    one("breath_of_the_nautilus", "Respiración de nautilo", [0x00, 0xFF, 0xEE]),
    one("freezing", "Congelamiento", [0x9F, 0xFF, 0xFF]),
];

pub fn of(number: u8) -> Option<&'static Effect> {
    ALL.get(usize::from(number).checked_sub(1)?)
}
