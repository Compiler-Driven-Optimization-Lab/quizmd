//! Formula questions: the expression language of `Formula:` lines, its
//! evaluation, and the generated solutions New Quizzes grades against.

use std::collections::BTreeMap;

use crate::gofmt::{fixed, parse_float};

/// A formula question's answer specification.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FormulaAnswer {
    pub expr: String,
    pub vars: Vec<Var>,
    /// How many solutions to generate.
    pub count: usize,
    pub margin: String,
    /// absolute or percent; empty for exact answers.
    pub margin_type: String,
    pub scientific: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Var {
    pub name: String,
    pub min: f64,
    pub max: f64,
    /// Decimal places.
    pub precision: usize,
}

/// A parsed formula.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Ident(String),
    Unary(u8, Box<Expr>),
    Binary(u8, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

fn constant(name: &str) -> Option<f64> {
    match name {
        "pi" => Some(std::f64::consts::PI),
        "e" => Some(std::f64::consts::E),
        _ => None,
    }
}

const FUNCTIONS: &[&str] =
    &["sqrt", "abs", "ln", "log", "exp", "sin", "cos", "tan", "asin", "acos", "atan", "floor", "ceil", "round", "min", "max", "pow"];

fn call(name: &str, a: &[f64]) -> Result<f64, String> {
    let one = |f: fn(f64) -> f64| if a.len() == 1 { Ok(f(a[0])) } else { Err("takes one argument".to_string()) };
    // Go's slices.Min and Max: NaN if any argument is.
    let fold = |pick: fn(f64, f64) -> bool| {
        if a.is_empty() {
            return Err("takes at least one argument".to_string());
        }
        if a.iter().any(|x| x.is_nan()) {
            return Ok(f64::NAN);
        }
        Ok(a.iter().copied().fold(a[0], |m, x| if pick(x, m) { x } else { m }))
    };
    match name {
        "sqrt" => one(f64::sqrt),
        "abs" => one(f64::abs),
        "ln" => one(f64::ln),
        "log" => one(f64::log10),
        "exp" => one(f64::exp),
        "sin" => one(f64::sin),
        "cos" => one(f64::cos),
        "tan" => one(f64::tan),
        "asin" => one(f64::asin),
        "acos" => one(f64::acos),
        "atan" => one(f64::atan),
        "floor" => one(f64::floor),
        "ceil" => one(f64::ceil),
        "round" => one(f64::round),
        "min" => fold(|x, m| x < m),
        "max" => fold(|x, m| x > m),
        "pow" => {
            if a.len() != 2 {
                return Err("pow takes two arguments".into());
            }
            Ok(a[0].powf(a[1]))
        }
        _ => Err("unknown function".into()),
    }
}

impl Expr {
    /// Evaluates the formula with the variables' values in `env`.
    pub fn eval(&self, env: &BTreeMap<String, f64>) -> Result<f64, String> {
        match self {
            Expr::Num(n) => Ok(*n),
            Expr::Ident(v) => env.get(v).copied().or_else(|| constant(v)).ok_or_else(|| format!("unknown variable {v}")),
            Expr::Unary(op, x) => {
                let x = x.eval(env)?;
                Ok(if *op == b'-' { -x } else { x })
            }
            Expr::Binary(op, l, r) => {
                let (l, r) = (l.eval(env)?, r.eval(env)?);
                Ok(match op {
                    b'+' => l + r,
                    b'-' => l - r,
                    b'*' => l * r,
                    b'/' => l / r,
                    _ => l.powf(r),
                })
            }
            Expr::Call(name, args) => {
                let vals = args.iter().map(|a| a.eval(env)).collect::<Result<Vec<_>, _>>()?;
                call(name, &vals).map_err(|e| format!("{name}: {e}"))
            }
        }
    }

    fn walk(&self, f: &mut dyn FnMut(&str)) {
        match self {
            Expr::Num(_) => {}
            Expr::Ident(v) => {
                if constant(v).is_none() {
                    f(v)
                }
            }
            Expr::Unary(_, x) => x.walk(f),
            Expr::Binary(_, l, r) => {
                l.walk(f);
                r.walk(f);
            }
            Expr::Call(_, args) => args.iter().for_each(|a| a.walk(f)),
        }
    }

    /// The variables the formula uses, in order of first use.
    pub fn vars(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        self.walk(&mut |n| {
            if !out.iter().any(|o| o == n) {
                out.push(n.to_string());
            }
        });
        out
    }
}

/// Parses a formula by recursive descent:
///
/// ```text
/// sum     = product { ("+" | "-") product }
/// product = sign { ("*" | "/") sign }
/// sign    = ("+" | "-") sign | power
/// power   = primary [ "^" sign ]
/// primary = number | name [ "(" sum { "," sum } ")" ] | "(" sum ")"
/// ```
pub fn parse_expr(s: &str) -> Result<Expr, String> {
    let mut p = ExprParser { src: s.as_bytes(), pos: 0, tok: String::new() };
    p.next();
    let e = p.sum()?;
    if !p.tok.is_empty() {
        return Err(format!("unexpected {:?}", p.tok));
    }
    Ok(e)
}

struct ExprParser<'a> {
    src: &'a [u8],
    pos: usize,
    tok: String,
}

// The reference reads formulas a byte at a time, each as a Latin-1 rune.
fn is_digit(b: u8) -> bool {
    b.is_ascii_digit()
}

fn is_letter(b: u8) -> bool {
    (b as char).is_alphabetic()
}

impl ExprParser<'_> {
    fn at(&self, f: impl Fn(u8) -> bool) -> bool {
        self.pos < self.src.len() && f(self.src[self.pos])
    }

    fn next(&mut self) {
        while self.at(|b| b == b' ') {
            self.pos += 1;
        }
        if self.pos >= self.src.len() {
            self.tok.clear();
            return;
        }
        let start = self.pos;
        let c = self.src[self.pos];
        if is_digit(c) || c == b'.' {
            while self.at(|b| is_digit(b) || b == b'.') {
                self.pos += 1;
            }
            if self.at(|b| b == b'e' || b == b'E') {
                self.pos += 1;
                if self.at(|b| b == b'+' || b == b'-') {
                    self.pos += 1;
                }
                while self.at(is_digit) {
                    self.pos += 1;
                }
            }
        } else if is_letter(c) || c == b'_' {
            while self.at(|b| is_letter(b) || is_digit(b) || b == b'_') {
                self.pos += 1;
            }
        } else {
            self.pos += 1;
        }
        self.tok = String::from_utf8_lossy(&self.src[start..self.pos]).into_owned();
    }

    fn sum(&mut self) -> Result<Expr, String> {
        let mut l = self.product()?;
        while self.tok == "+" || self.tok == "-" {
            let op = self.tok.as_bytes()[0];
            self.next();
            l = Expr::Binary(op, Box::new(l), Box::new(self.product()?));
        }
        Ok(l)
    }

    fn product(&mut self) -> Result<Expr, String> {
        let mut l = self.sign()?;
        while self.tok == "*" || self.tok == "/" {
            let op = self.tok.as_bytes()[0];
            self.next();
            l = Expr::Binary(op, Box::new(l), Box::new(self.sign()?));
        }
        Ok(l)
    }

    fn sign(&mut self) -> Result<Expr, String> {
        if self.tok == "-" || self.tok == "+" {
            let op = self.tok.as_bytes()[0];
            self.next();
            return Ok(Expr::Unary(op, Box::new(self.sign()?)));
        }
        self.power()
    }

    fn power(&mut self) -> Result<Expr, String> {
        let base = self.primary()?;
        if self.tok != "^" {
            return Ok(base);
        }
        self.next();
        Ok(Expr::Binary(b'^', Box::new(base), Box::new(self.sign()?)))
    }

    fn primary(&mut self) -> Result<Expr, String> {
        let tok = self.tok.clone();
        let Some(&first) = tok.as_bytes().first() else {
            return Err("unexpected end of formula".into());
        };
        if tok == "(" {
            self.next();
            let e = self.sum()?;
            if self.tok != ")" {
                return Err("missing )".into());
            }
            self.next();
            return Ok(e);
        }
        if is_digit(first) || first == b'.' {
            let v = parse_float(&tok).ok_or_else(|| format!("bad number {tok:?}"))?;
            self.next();
            return Ok(Expr::Num(v));
        }
        if tok.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') {
            self.next();
            if self.tok != "(" {
                return Ok(Expr::Ident(tok));
            }
            if !FUNCTIONS.contains(&tok.as_str()) {
                return Err(format!("unknown function {tok}"));
            }
            self.next();
            let mut args = Vec::new();
            loop {
                args.push(self.sum()?);
                if self.tok == ")" {
                    self.next();
                    return Ok(Expr::Call(tok, args));
                }
                if self.tok != "," {
                    return Err(format!("expected , or ) after an argument to {tok}"));
                }
                self.next();
            }
        }
        Err(format!("unexpected {tok:?}"))
    }
}

/// 10 to the power `exp`, as Go's `math.Pow(10, exp)` computes it.
fn pow10(exp: i32) -> f64 {
    let p = 10f64.powi(exp.abs());
    if exp < 0 {
        1.0 / p
    } else {
        p
    }
}

/// Writes a generated answer as New Quizzes does: with scientific
/// notation, `9.41*10^0`; otherwise a decimal.
pub fn format_solution(v: f64, scientific: bool) -> String {
    if !scientific {
        let s = fixed(v, 4);
        return s.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if v == 0.0 {
        return "0.00*10^0".into();
    }
    let mut exp = v.abs().log10().floor() as i32;
    let mut mant = v / pow10(exp);
    if mant.abs() >= 9.995 {
        mant /= 10.0;
        exp += 1;
    }
    format!("{mant:.2}*10^{exp}")
}

/// A parsed formula in a form exporters can translate. `op` is `num`
/// (`num`), `var` (`name`, a variable), `const` (`name`, pi or e), `neg`,
/// one of `+ - * / ^` (two `args`), or a function name (`args`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Node {
    pub op: String,
    pub num: f64,
    pub name: String,
    pub args: Vec<Node>,
}

/// Parses a formula question's formula. Names in `vars` are variables even
/// where they shadow a constant.
pub fn parse_formula(s: &str, vars: &[String]) -> Result<Node, String> {
    Ok(tree(&parse_expr(s)?, vars))
}

fn tree(e: &Expr, vars: &[String]) -> Node {
    match e {
        Expr::Num(n) => Node { op: "num".into(), num: *n, ..Default::default() },
        Expr::Ident(name) => {
            let op = if constant(name).is_some() && !vars.contains(name) { "const" } else { "var" };
            Node { op: op.into(), name: name.clone(), ..Default::default() }
        }
        Expr::Unary(op, x) => {
            if *op == b'-' {
                Node { op: "neg".into(), args: vec![tree(x, vars)], ..Default::default() }
            } else {
                tree(x, vars)
            }
        }
        Expr::Binary(op, l, r) => Node { op: (*op as char).to_string(), args: vec![tree(l, vars), tree(r, vars)], ..Default::default() },
        Expr::Call(name, args) => Node { op: name.clone(), args: args.iter().map(|a| tree(a, vars)).collect(), ..Default::default() },
    }
}

/// Go's `math/rand/v2` PCG generator, which seeds the generated solutions.
pub(crate) struct Pcg {
    hi: u64,
    lo: u64,
}

impl Pcg {
    pub fn new(seed1: u64, seed2: u64) -> Self {
        Pcg { hi: seed1, lo: seed2 }
    }

    pub fn next_u64(&mut self) -> u64 {
        const MUL: u128 = (2549297995355413924u128 << 64) | 4865540595714422341u128;
        const INC: u128 = (6364136223846793005u128 << 64) | 1442695040888963407u128;
        let state = (((self.hi as u128) << 64) | self.lo as u128).wrapping_mul(MUL).wrapping_add(INC);
        self.hi = (state >> 64) as u64;
        self.lo = state as u64;
        // DXSM "double xorshift multiply".
        let mut hi = self.hi;
        hi ^= hi >> 32;
        hi = hi.wrapping_mul(0xda942042e4dd58b5);
        hi ^= hi >> 48;
        hi.wrapping_mul(self.lo | 1)
    }

    /// A number in [0, 1), as `rand.Float64`.
    pub fn float64(&mut self) -> f64 {
        ((self.next_u64() << 11) >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluation() {
        for (src, want) in [
            ("1 + 2 * 3", 7.0),
            ("-2 ^ 2", -4.0),
            ("2 ^ 3 ^ 2", 512.0),
            ("sqrt(16) + abs(-1)", 5.0),
            ("max(1, 4, 2) / 2", 2.0),
            ("pi", std::f64::consts::PI),
            ("(1 + 2) * (3 - 1)", 6.0),
            ("log(1000) + ln(e)", 4.0),
            ("1e3 / 4", 250.0),
            ("pow(2, 10) - 2 * 2.5", 1019.0),
        ] {
            let got = parse_expr(src).and_then(|e| e.eval(&BTreeMap::new())).unwrap_or_else(|e| panic!("{src}: {e}"));
            assert!((got - want).abs() < 1e-9, "{src} = {got}, want {want}");
        }
        for bad in ["1 +", "foo(1)", "(1", "1 2"] {
            assert!(parse_expr(bad).is_err(), "parse_expr({bad:?}) succeeded");
        }
        assert_eq!(format_solution(9.4123, true), "9.41*10^0");
        assert_eq!(format_solution(12.06, true), "1.21*10^1");
        assert_eq!(format_solution(2.5, false), "2.5");
        assert_eq!(format_solution(3.0, false), "3");
    }

    #[test]
    fn pcg_matches_go() {
        // rand.New(rand.NewPCG(1, 2)): Uint64, Uint64, Float64.
        let mut r = Pcg::new(1, 2);
        assert_eq!(r.next_u64(), 14192431797130687760);
        assert_eq!(r.next_u64(), 11371241257079532652);
        assert_eq!(r.float64(), 0.5085473976760264);
    }
}
