//! Los cosméticos de LeX son los de la versión de PC, leídos tal cual. Su dibujo pide
//! operaciones del procesador de un PC, que los de los celulares no tienen: aquí
//! están hechas con las suyas, y dan lo mismo.

// En esta caja `std` es ella misma: tiene todo lo de siempre y, donde falta,
// también `std::arch::x86_64`.
extern crate self as std;
extern crate std as real;

pub use real::*;

#[cfg(not(target_arch = "x86_64"))]
pub mod arch {
    pub use crate::real::arch::*;
    #[cfg(target_arch = "aarch64")]
    pub use crate::neon as x86_64;
    #[cfg(not(target_arch = "aarch64"))]
    pub use crate::plain as x86_64;
}
#[cfg(target_arch = "aarch64")]
pub mod neon;
#[cfg(any(test, not(any(target_arch = "x86_64", target_arch = "aarch64"))))]
pub mod plain;

#[path = "../../../crates/lex-cosmetics/src/lib.rs"]
mod all;
pub use all::*;

#[cfg(test)]
mod same;
