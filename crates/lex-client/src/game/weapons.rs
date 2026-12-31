//! Las armas con diseño (módulo «Armas 3D»): cuál le toca a cada una, qué salta al pegar
//! con ella y qué flecha lleva el arco.

use std::sync::Mutex;

use lex_cosmetics::arms::{self, Tool};
use lex_cosmetics::catalog::{self, Slot};

use super::{crowd, hands, molang, parts, wardrobe};

/// Lo que se puede encender y apagar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct How {
    pub on: bool,
    /// El golpe del diseño, en lugar del que hayas elegido.
    pub hit: bool,
    /// Y su flecha.
    pub arrow: bool,
    /// Las de los demás también se ven con lo tuyo.
    pub everyone: bool,
    /// Qué herramientas cambian, en el orden de [`Tool::ALL`].
    pub tools: [bool; 6],
}

static HOW: Mutex<How> = Mutex::new(How { on: false, hit: false, arrow: false, everyone: false, tools: [true; 6] });

pub fn configure(how: How) {
    *HOW.lock().unwrap_or_else(|e| e.into_inner()) = how;
}
fn how() -> How {
    *HOW.lock().unwrap_or_else(|e| e.into_inner())
}

/// El diseño con el que se ve una herramienta, desde 1; 0, la del juego.
pub fn design(tool: Tool, mine: bool) -> usize {
    // Con otra lista los números no serían los mismos diseños.
    chosen(how(), tool, wardrobe::worn(Slot::Arm(tool)).filter(|_| molang::same_list()), mine)
}
fn chosen(how: How, tool: Tool, worn: Option<usize>, mine: bool) -> usize {
    worn.filter(|_| how.on && how.tools[tool as usize] && (mine || how.everyone)).map_or(0, |i| i + 1)
}

/// Si lo que alguien lleva en la mano se ve con un diseño: entonces el juego no tiene que
/// dibujar lo suyo.
pub fn designed(actor: usize, tool: Tool) -> bool {
    let mine = crowd::is_me(actor);
    // Los modelos son de los jugadores: un esqueleto sigue con su arco de siempre.
    design(tool, mine) > 0 && (mine || parts::is_player(actor))
}

/// Lo que salta al pegar con ese diseño, por su número entre los golpes; `None`, el que
/// tengas elegido.
pub fn hit(tool: Tool, design: usize) -> Option<usize> {
    if how().hit { own_hit(tool, design) } else { None }
}
fn own_hit(tool: Tool, design: usize) -> Option<usize> {
    catalog::find(Slot::Hit, arms::of(tool).nth(design.checked_sub(1)?)?.hit)
}
/// Lo mismo con lo que llevas en la mano.
pub fn in_hand() -> Option<usize> {
    let tool = hands::tool()?;
    hit(tool, design(tool, true))
}

/// La flecha que toca: `bow` es el diseño del arco con el que la has tirado, o `None` si no
/// es tuya.
pub fn arrow(bow: Option<usize>) -> usize {
    flown(how(), bow, || design(Tool::Bow, true))
}
fn flown(how: How, bow: Option<usize>, now: impl FnOnce() -> usize) -> usize {
    match bow {
        _ if !how.on || !how.arrow => 0,
        Some(design) => design,
        None if how.everyone => now(),
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: How = How { on: true, hit: true, arrow: true, everyone: false, tools: [true; 6] };

    /// Solo cambia lo tuyo, y nada si está apagado o no has elegido diseño.
    #[test]
    fn only_yours_changes() {
        let sword = |how, worn, mine| chosen(how, Tool::Sword, worn, mine);
        assert_eq!(sword(ALL, Some(3), true), 4);
        assert_eq!(sword(ALL, Some(3), false), 0);
        assert_eq!(sword(How { everyone: true, ..ALL }, Some(3), false), 4);
        assert_eq!(sword(How { on: false, everyone: true, ..ALL }, Some(3), true), 0);
        assert_eq!(sword(ALL, None, true), 0);
        // La que se deja como la del juego.
        let some = How { tools: Tool::ALL.map(|t| t != Tool::Shovel), ..ALL };
        assert_eq!(chosen(some, Tool::Shovel, Some(3), true), 0);
        assert_eq!(chosen(some, Tool::Sword, Some(3), true), 4);
    }

    /// La flecha sigue siendo la del arco con el que salió, aunque ya lleves otro.
    #[test]
    fn an_arrow_keeps_the_design_of_its_bow() {
        assert_eq!(flown(ALL, Some(2), || 5), 2);
        assert_eq!(flown(ALL, Some(0), || 5), 0);
        assert_eq!(flown(ALL, None, || 5), 0);
        assert_eq!(flown(How { everyone: true, ..ALL }, None, || 5), 5);
        assert_eq!(flown(How { arrow: false, everyone: true, ..ALL }, Some(2), || 5), 0);
        assert_eq!(flown(How { on: false, ..ALL }, Some(2), || 5), 0);
    }

    /// Cada juego tiene su golpe; las hojas sueltas, el del suyo.
    #[test]
    fn every_design_has_its_own_hit() {
        for tool in Tool::ALL {
            let mut seen = std::collections::HashSet::new();
            for (i, d) in arms::of(tool).enumerate() {
                let hit = own_hit(tool, i + 1).unwrap();
                assert_eq!(catalog::of(Slot::Hit)[hit].id, d.hit);
                assert!(seen.insert(hit) || i >= arms::SETS.len(), "{}", d.id);
            }
            assert_eq!(own_hit(tool, 0), None);
            assert_eq!(own_hit(tool, 99), None);
        }
    }
}
