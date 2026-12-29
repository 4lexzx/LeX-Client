//! El lenguaje de las animaciones de Bedrock, lo justo para que la vista previa
//! se mueva igual que el juego con las mismas fórmulas.

use std::collections::HashMap;

#[derive(Clone, Debug)]
enum Node {
    Number(f32),
    Name(usize),
    Call(Function, Vec<Node>),
    Two(Op, Box<Node>, Box<Node>),
    Not(Box<Node>),
    Minus(Box<Node>),
    Pick(Box<Node>, Box<Node>, Box<Node>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Less,
    More,
    LessEq,
    MoreEq,
    Equal,
    Differ,
    And,
    Or,
    /// `??`: lo de la derecha si lo de la izquierda no existe.
    Else,
}

#[derive(Clone, Copy, Debug)]
enum Function {
    Sin,
    Cos,
    Abs,
    Min,
    Max,
    Clamp,
    Mod,
    Floor,
    Ceil,
    Sqrt,
    Pow,
    Exp,
    Lerp,
    Atan2,
    Sign,
    Hermite,
}

/// Valores con nombre (`variable.x`, `query.y`), cada uno con su sitio fijo.
#[derive(Default)]
pub struct Names {
    places: HashMap<String, usize>,
}

impl Names {
    pub fn place(&mut self, name: &str) -> usize {
        let name = name.replace("query.", "q.").replace("variable.", "v.").replace("temp.", "t.").to_ascii_lowercase();
        let next = self.places.len();
        *self.places.entry(name).or_insert(next)
    }
    pub fn len(&self) -> usize {
        self.places.len()
    }
    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
    }
}

/// Lo que valen los nombres ahora.
#[derive(Clone, Default)]
pub struct Values(pub Vec<Option<f32>>);

impl Values {
    pub fn set(&mut self, place: usize, value: f32) {
        if place >= self.0.len() {
            self.0.resize(place + 1, None);
        }
        self.0[place] = Some(value);
    }
    pub fn get(&self, place: usize) -> Option<f32> {
        self.0.get(place).copied().flatten()
    }
}

/// Una fórmula, o una lista de asignaciones.
#[derive(Clone, Debug)]
pub struct Script(Vec<(Option<usize>, Node)>);

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
    names: &'a mut Names,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }
    fn eat(&mut self, what: &str) -> bool {
        self.skip();
        let ok = self.text[self.at..].starts_with(what.as_bytes());
        if ok {
            self.at += what.len();
        }
        ok
    }
    fn need(&mut self, what: &str) -> Result<(), String> {
        if self.eat(what) { Ok(()) } else { Err(format!("se esperaba «{what}» en {} de «{}»", self.at, String::from_utf8_lossy(self.text))) }
    }

    /// Operadores de menos a más fuerza.
    fn level(&mut self, depth: usize) -> Result<Node, String> {
        const LEVELS: [&[(&str, Op)]; 7] = [
            &[("??", Op::Else)],
            &[("||", Op::Or)],
            &[("&&", Op::And)],
            &[("==", Op::Equal), ("!=", Op::Differ)],
            &[("<=", Op::LessEq), (">=", Op::MoreEq), ("<", Op::Less), (">", Op::More)],
            &[("+", Op::Add), ("-", Op::Sub)],
            &[("*", Op::Mul), ("/", Op::Div)],
        ];
        let Some(ops) = LEVELS.get(depth) else { return self.one() };
        let mut left = self.level(depth + 1)?;
        'more: loop {
            for (sign, op) in *ops {
                if self.eat(sign) {
                    left = Node::Two(*op, Box::new(left), Box::new(self.level(depth + 1)?));
                    continue 'more;
                }
            }
            return Ok(left);
        }
    }

    fn whole(&mut self) -> Result<Node, String> {
        let test = self.level(0)?;
        // «??» empieza igual que «?», pero ya se ha leído arriba.
        if !self.eat("?") {
            return Ok(test);
        }
        let yes = self.whole()?;
        let no = if self.eat(":") { self.whole()? } else { Node::Number(0.0) };
        Ok(Node::Pick(Box::new(test), Box::new(yes), Box::new(no)))
    }

    fn one(&mut self) -> Result<Node, String> {
        if self.eat("!") {
            return Ok(Node::Not(Box::new(self.one()?)));
        }
        if self.eat("-") {
            return Ok(Node::Minus(Box::new(self.one()?)));
        }
        if self.eat("(") {
            let inside = self.whole()?;
            self.need(")")?;
            return Ok(inside);
        }
        self.skip();
        let from = self.at;
        while self.text.get(self.at).is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_')) {
            self.at += 1;
        }
        let word = std::str::from_utf8(&self.text[from..self.at]).unwrap_or_default();
        if word.is_empty() {
            return Err(format!("falta un valor en {from} de «{}»", String::from_utf8_lossy(self.text)));
        }
        if word.as_bytes()[0].is_ascii_digit() || word.starts_with('.') {
            return word.trim_end_matches('f').parse().map(Node::Number).map_err(|_| format!("número raro: {word}"));
        }
        let lower = word.to_ascii_lowercase();
        if let Some(name) = lower.strip_prefix("math.") {
            if name == "pi" {
                return Ok(Node::Number(std::f32::consts::PI));
            }
            let f = match name {
                "sin" => Function::Sin,
                "cos" => Function::Cos,
                "abs" => Function::Abs,
                "min" => Function::Min,
                "max" => Function::Max,
                "clamp" => Function::Clamp,
                "mod" => Function::Mod,
                "floor" => Function::Floor,
                "ceil" => Function::Ceil,
                "sqrt" => Function::Sqrt,
                "pow" => Function::Pow,
                "exp" => Function::Exp,
                "lerp" => Function::Lerp,
                "atan2" => Function::Atan2,
                "sign" => Function::Sign,
                "hermite_blend" => Function::Hermite,
                _ => return Err(format!("función desconocida: {word}")),
            };
            self.need("(")?;
            let mut all = vec![self.whole()?];
            while self.eat(",") {
                all.push(self.whole()?);
            }
            self.need(")")?;
            return Ok(Node::Call(f, all));
        }
        // Las consultas con argumento fijo se guardan con él: `q.camera_rotation(0)`.
        let mut name = lower;
        if self.eat("(") {
            let from = self.at;
            while self.text.get(self.at).is_some_and(|c| *c != b')') {
                self.at += 1;
            }
            name += &format!("({})", String::from_utf8_lossy(&self.text[from..self.at]).replace(' ', ""));
            self.need(")")?;
        }
        Ok(Node::Name(self.names.place(&name)))
    }
}

impl Script {
    pub fn new(text: &str, names: &mut Names) -> Result<Script, String> {
        let mut out = Vec::new();
        for line in text.split(';').map(str::trim).filter(|l| !l.is_empty()) {
            // Una asignación: nombre = fórmula (sin confundirla con ==).
            let equal = line.find('=').filter(|i| !line[i + 1..].starts_with('=') && !line[..*i].ends_with(['!', '<', '>', '=']) && !line[..*i].contains(['(', '?']));
            let (place, body) = match equal {
                Some(i) => (Some(names.place(line[..i].trim())), &line[i + 1..]),
                None => (None, line),
            };
            let mut r = Reader { text: body.as_bytes(), at: 0, names };
            let node = r.whole()?;
            r.skip();
            if r.at < body.len() {
                return Err(format!("sobra «{}»", &body[r.at..]));
            }
            out.push((place, node));
        }
        Ok(Script(out))
    }

    /// Ejecuta las asignaciones y devuelve el último valor.
    pub fn run(&self, values: &mut Values) -> f32 {
        let mut last = 0.0;
        for (place, node) in &self.0 {
            last = node.value(values).unwrap_or(0.0);
            if let Some(place) = place {
                values.set(*place, last);
            }
        }
        last
    }

    pub fn value(&self, values: &Values) -> f32 {
        self.0.last().and_then(|(_, n)| n.value(values)).unwrap_or(0.0)
    }
}

impl Node {
    fn value(&self, v: &Values) -> Option<f32> {
        let get = |n: &Node| n.value(v).unwrap_or(0.0);
        Some(match self {
            Node::Number(n) => *n,
            Node::Name(place) => return v.get(*place),
            Node::Not(a) => f32::from(get(a) == 0.0),
            Node::Minus(a) => -get(a),
            Node::Pick(test, yes, no) => return if get(test) != 0.0 { yes.value(v) } else { no.value(v) },
            Node::Two(Op::Else, a, b) => a.value(v).unwrap_or_else(|| get(b)),
            Node::Two(op, a, b) => {
                let a = get(a);
                // Lo de la derecha de && y || puede no hacer falta.
                match op {
                    Op::And => return Some(f32::from(a != 0.0 && get(b) != 0.0)),
                    Op::Or => return Some(f32::from(a != 0.0 || get(b) != 0.0)),
                    _ => {}
                }
                let b = get(b);
                match op {
                    Op::Add => a + b,
                    Op::Sub => a - b,
                    Op::Mul => a * b,
                    Op::Div => if b == 0.0 { 0.0 } else { a / b },
                    Op::Less => f32::from(a < b),
                    Op::More => f32::from(a > b),
                    Op::LessEq => f32::from(a <= b),
                    Op::MoreEq => f32::from(a >= b),
                    Op::Equal => f32::from(a == b),
                    Op::Differ => f32::from(a != b),
                    Op::And | Op::Or | Op::Else => 0.0,
                }
            }
            Node::Call(f, all) => {
                let arg = |i: usize| all.get(i).map_or(0.0, &get);
                let (a, b, c) = (arg(0), arg(1), arg(2));
                match f {
                    Function::Sin => a.to_radians().sin(),
                    Function::Cos => a.to_radians().cos(),
                    Function::Abs => a.abs(),
                    Function::Min => a.min(b),
                    Function::Max => a.max(b),
                    Function::Clamp => a.max(b).min(c),
                    Function::Mod => if b == 0.0 { 0.0 } else { a % b },
                    Function::Floor => a.floor(),
                    Function::Ceil => a.ceil(),
                    Function::Sqrt => a.max(0.0).sqrt(),
                    Function::Pow => a.powf(b),
                    Function::Exp => a.exp(),
                    Function::Lerp => a + (b - a) * c,
                    Function::Atan2 => a.atan2(b).to_degrees(),
                    Function::Sign => if a < 0.0 { -1.0 } else { 1.0 },
                    Function::Hermite => a * a * (3.0 - 2.0 * a),
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> f32 {
        let mut n = Names::default();
        let s = Script::new(text, &mut n).unwrap();
        let mut v = Values::default();
        v.set(n.place("query.life_time"), 2.0);
        s.run(&mut v)
    }

    #[test]
    fn it_counts_like_the_game() {
        assert_eq!(of("1 + 2 * 3"), 7.0);
        assert_eq!(of("-(4 - 1) * 2"), -6.0);
        assert_eq!(of("math.clamp(query.life_time * 10, 0, 15)"), 15.0);
        assert!((of("math.sin(query.life_time * 45)") - 1.0).abs() < 1e-6);
        assert_eq!(of("q.life_time > 1 ? 5 : 9"), 5.0);
        assert_eq!(of("(variable.nada ?? 0.25) * 4"), 1.0);
        assert_eq!(of("!q.life_time || q.life_time >= 2 && 1"), 1.0);
        assert_eq!(of("variable.a = 3; variable.b = variable.a == 3 ? variable.a * 2 : 0; variable.b + 1"), 7.0);
        assert_eq!(of("math.mod(7, 4) + 10 / 0"), 3.0);
    }

    #[test]
    fn it_complains_about_mistakes() {
        let mut n = Names::default();
        for bad in ["1 +", "math.nada(1)", "(1", "1 2", "a = "] {
            assert!(Script::new(bad, &mut n).is_err(), "{bad}");
        }
    }
}
