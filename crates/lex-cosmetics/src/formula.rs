//! Las fórmulas de las animaciones, escritas como cuentas normales de Rust: lo
//! que se puede calcular ya se calcula aquí, y al juego le llega lo justo.

use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Una cuenta: un número conocido, o un texto que calculará el juego.
#[derive(Clone, Debug, PartialEq)]
pub enum M {
    N(f32),
    /// El texto, y lo que lo une por fuera: 0 una suma, 1 un producto, 2 nada.
    E(String, u8),
}
use M::{E, N};

/// Un número con los decimales justos.
fn short(v: f32) -> String {
    let t = format!("{v:.3}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.into() }
}

impl M {
    /// Entre paréntesis si lo de dentro está menos unido que `need`.
    fn tied(&self, need: u8) -> String {
        match self {
            N(v) => short(*v),
            E(t, k) if *k < need => format!("({t})"),
            E(t, _) => t.clone(),
        }
    }
    pub fn is_zero(&self) -> bool {
        matches!(self, N(v) if v.abs() < 5e-4)
    }
}
impl fmt::Display for M {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.tied(0))
    }
}
/// Para los huesos: un cero no hace falta escribirlo.
impl crate::model::Says for M {
    fn says(self) -> String {
        self.into()
    }
}
impl crate::model::Says for &M {
    fn says(self) -> String {
        self.clone().into()
    }
}
impl From<M> for String {
    fn from(m: M) -> String {
        if m.is_zero() { String::new() } else { m.to_string() }
    }
}
impl From<f32> for M {
    fn from(v: f32) -> M {
        N(v)
    }
}
impl From<&M> for M {
    fn from(v: &M) -> M {
        v.clone()
    }
}

fn plus(a: M, b: M) -> M {
    match (a, b) {
        (N(a), N(b)) => N(a + b),
        (a, b) if a.is_zero() => b,
        (a, b) if b.is_zero() => a,
        (a, N(b)) if b < 0.0 => E(format!("{} - {}", a.tied(0), short(-b)), 0),
        (a, b) => E(format!("{} + {}", a.tied(0), b.tied(0)), 0),
    }
}
fn less(a: M, b: M) -> M {
    match (a, b) {
        (N(a), N(b)) => N(a - b),
        (a, b) if b.is_zero() => a,
        (a, N(b)) => plus(a, N(-b)),
        (a, b) => E(format!("{} - {}", a.tied(0), b.tied(1)), 0),
    }
}
fn times(a: M, b: M) -> M {
    match (a, b) {
        (N(a), N(b)) => N(a * b),
        (a, b) if a.is_zero() || b.is_zero() => N(0.0),
        (N(a), b) if a == 1.0 => b,
        (a, N(b)) if b == 1.0 => a,
        // El número, siempre detrás.
        (N(a), b) => times(b, N(a)),
        (a, b) => E(format!("{} * {}", a.tied(1), b.tied(1)), 1),
    }
}

macro_rules! ops {
    ($($op:ident $name:ident $f:expr;)*) => {$(
        impl<T: Into<M>> $op<T> for M {
            type Output = M;
            fn $name(self, b: T) -> M { $f(self, b.into()) }
        }
        impl<T: Into<M>> $op<T> for &M {
            type Output = M;
            fn $name(self, b: T) -> M { $f(self.clone(), b.into()) }
        }
        impl $op<M> for f32 {
            type Output = M;
            fn $name(self, b: M) -> M { $f(N(self), b) }
        }
        impl $op<&M> for f32 {
            type Output = M;
            fn $name(self, b: &M) -> M { $f(N(self), b.clone()) }
        }
    )*};
}
ops! {
    Add add plus;
    Sub sub less;
    Mul mul times;
}
impl Div<f32> for M {
    type Output = M;
    fn div(self, b: f32) -> M {
        times(self, N(1.0 / b))
    }
}
impl Neg for M {
    type Output = M;
    fn neg(self) -> M {
        times(self, N(-1.0))
    }
}

fn call(name: &str, args: &[M]) -> M {
    let all: Vec<String> = args.iter().map(M::to_string).collect();
    E(format!("math.{name}({})", all.join(", ")), 2)
}
/// Una variable de LeX.
pub fn var(name: &str) -> M {
    E(format!("variable.lex_{name}"), 2)
}
/// Cualquier otra cosa que sepa el juego, tal cual.
pub fn raw(text: &str) -> M {
    E(format!("({text})"), 2)
}
/// Segundos de vida del jugador: el reloj de lo que no depende de lo que hagas.
pub fn life() -> M {
    E("query.life_time".into(), 2)
}
pub fn sin(a: impl Into<M>) -> M {
    match a.into() {
        N(v) => N(v.to_radians().sin()),
        a => call("sin", &[a]),
    }
}
pub fn cos(a: impl Into<M>) -> M {
    match a.into() {
        N(v) => N(v.to_radians().cos()),
        a => call("cos", &[a]),
    }
}
pub fn abs(a: impl Into<M>) -> M {
    call("abs", &[a.into()])
}
pub fn floor(a: impl Into<M>) -> M {
    call("floor", &[a.into()])
}
pub fn exp(a: impl Into<M>) -> M {
    call("exp", &[a.into()])
}
pub fn max(a: impl Into<M>, b: impl Into<M>) -> M {
    call("max", &[a.into(), b.into()])
}
pub fn min(a: impl Into<M>, b: impl Into<M>) -> M {
    call("min", &[a.into(), b.into()])
}
pub fn clamp(a: impl Into<M>, low: f32, high: f32) -> M {
    match a.into() {
        N(v) => N(v.clamp(low, high)),
        a => call("clamp", &[a, N(low), N(high)]),
    }
}
/// El ángulo, en grados, de un punto a esa altura y esa distancia.
pub fn atan2(y: impl Into<M>, x: impl Into<M>) -> M {
    call("atan2", &[y.into(), x.into()])
}
/// Lo que sobra al dividir: para lo que se repite.
pub fn rest(a: impl Into<M>, by: f32) -> M {
    call("mod", &[a.into(), N(by)])
}
/// De 0 a 1, suave por los dos lados.
pub fn smooth(a: impl Into<M>) -> M {
    call("hermite_blend", &[a.into()])
}
/// Una cosa u otra.
pub fn pick(test: impl Into<M>, yes: impl Into<M>, no: impl Into<M>) -> M {
    E(format!("({} ? {} : {})", test.into(), yes.into(), no.into()), 2)
}
pub fn below(a: impl Into<M>, b: impl Into<M>) -> M {
    E(format!("{} < {}", a.into().tied(0), b.into().tied(0)), 0)
}
pub fn equal(a: impl Into<M>, b: impl Into<M>) -> M {
    E(format!("{} == {}", a.into().tied(0), b.into().tied(0)), 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::molang::{Names, Script, Values};

    fn value(m: &M) -> f32 {
        let mut n = Names::default();
        let mut v = Values::default();
        for (name, x) in [("variable.lex_a", 3.0), ("variable.lex_b", 0.25), ("query.life_time", 10.0)] {
            v.set(n.place(name), x);
        }
        Script::new(&m.to_string(), &mut n).unwrap().value(&v)
    }

    #[test]
    fn sums_and_products_keep_their_order() {
        let (a, b) = (var("a"), var("b"));
        assert_eq!(value(&((&a + 1.0) * (&b - 2.0))), 4.0 * -1.75);
        assert_eq!(value(&(&a - (&b - 1.0))), 3.75);
        assert_eq!(value(&(-(&a + &b) * 2.0)), -6.5);
        assert_eq!(value(&(&a - &b * -2.0)), 3.5);
        assert_eq!(value(&pick(below(&b, &a), 5.0, &a)), 5.0);
        assert!((value(&sin(&a * 30.0)) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn what_is_known_is_not_written() {
        let a = var("a");
        assert_eq!((&a * 0.0 + 2.0 * M::N(3.0)).to_string(), "6");
        assert_eq!((&a * 1.0 + 0.0).to_string(), "variable.lex_a");
        assert_eq!(String::from(&a * 0.0), "");
        assert_eq!((&a - 1.5).to_string(), "variable.lex_a - 1.5");
    }
}
