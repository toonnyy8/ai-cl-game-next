//! The data-driven effects and cinematics player (docs/style/FX_JSON.md). `fx.json` / `cines.json` (duel-data `fx`) are compiled once
//! into a `Table`: every expression a flat tape of ops, every name an index. Playing evaluates the tapes on a fixed-size stack and
//! calls the existing `fx/shapes.rs` primitives: nothing is allocated per frame. Presentation only: the sim never reads it.
use crate::fx::shapes::*;
use crate::fx::{Ctx, Mode};
use duel_data::fx::{Ex, Frames, Layer};
use duel_data::Data;
use duel_sim::math::{f_cos, f_floor, f_sin, f_sqrt, hypot};

// ---------------------------------------------------------------- variables

/// The builtin variable slots (an expression's names; lets take the slots after them).
pub const VARS: [&str; 29] = [
    "t", "age", "life", "delay", "size", "x", "z", "yaw", "fx", "fz", "frost", "i", "j", "cf", "fr", "px", "pz", "qx", "qz", "portrait",
    "mox", "moy", "moz", "gux", "guy", "guz", "tpx", "tpy", "tpz",
];
pub const NB: usize = VARS.len();
const NV: usize = 48;
const STACK: usize = 16;
pub const T: usize = 0;
pub const FROST: usize = 10;

/// The values an expression reads: the builtin slots, then the lets'.
#[derive(Clone, Copy)]
pub struct Env(pub [f32; NV]);

impl Default for Env {
    fn default() -> Self {
        Env([0.0; NV])
    }
}

/// Palette and constant names (folded to numbers at compile time).
const CONSTS: [(&str, f32); 20] = [
    ("tau", std::f32::consts::TAU),
    ("pi", std::f32::consts::PI),
    ("fire", PAL_FIRE),
    ("ember", PAL_EMBER),
    ("reiatsu", PAL_REIATSU),
    ("ink", PAL_INK),
    ("steel", PAL_STEEL),
    ("hit", PAL_HIT),
    ("smoke", PAL_SMOKE),
    ("dust", PAL_DUST),
    ("ash", PAL_ASH),
    ("soul", PAL_SOUL),
    ("blood", PAL_BLOOD),
    ("black_smoke", PAL_BLACK_SMOKE),
    ("blue", PAL_BLUE),
    ("jade", PAL_JADE),
    ("gold", PAL_GOLD),
    ("flame", PAL_FLAME),
    ("ink_core", INK_CORE),
    ("ink_wash", INK_WASH),
];

// ---------------------------------------------------------------- expressions

#[derive(Clone, Copy, Debug)]
enum Op {
    C(f32),
    V(u8),
    Neg,
    Bin(fn(f32, f32) -> f32),
    F1(fn(f32) -> f32),
    F3(fn(f32, f32, f32) -> f32),
    Curve(u16),
}
type Tape = Box<[Op]>;
type Curve = Box<[[f32; 2]]>;

fn bf(x: bool) -> f32 {
    x as i32 as f32
}
fn ease(u: f32) -> f32 {
    1.0 - (1.0 - u.clamp(0.0, 1.0)).powi(2)
}
fn clamp3(x: f32, lo: f32, hi: f32) -> f32 {
    f_clamp(x, lo, hi)
}
fn select(c: f32, a: f32, b: f32) -> f32 {
    if c != 0.0 { a } else { b }
}
fn lerp(a: f32, b: f32, u: f32) -> f32 {
    a + (b - a) * u
}

/// Piecewise linear, flat outside the keys.
fn curve_at(c: &[[f32; 2]], x: f32) -> f32 {
    let (first, last) = (c[0], c[c.len() - 1]);
    if x <= first[0] {
        return first[1];
    }
    for w in c.windows(2) {
        if x <= w[1][0] {
            let span = (w[1][0] - w[0][0]).max(1e-9);
            return w[0][1] + (w[1][1] - w[0][1]) * ((x - w[0][0]) / span);
        }
    }
    last[1]
}

fn eval(tape: &[Op], env: &Env, curves: &[Curve]) -> f32 {
    let mut st = [0.0f32; STACK];
    let mut sp = 0;
    for op in tape {
        match *op {
            Op::C(x) => {
                st[sp] = x;
                sp += 1;
            }
            Op::V(i) => {
                st[sp] = env.0[i as usize];
                sp += 1;
            }
            Op::Neg => st[sp - 1] = -st[sp - 1],
            Op::Bin(f) => {
                sp -= 1;
                st[sp - 1] = f(st[sp - 1], st[sp]);
            }
            Op::F1(f) => st[sp - 1] = f(st[sp - 1]),
            Op::F3(f) => {
                sp -= 2;
                st[sp - 1] = f(st[sp - 1], st[sp], st[sp + 1]);
            }
            Op::Curve(c) => st[sp - 1] = curve_at(&curves[c as usize], st[sp - 1]),
        }
    }
    st[0]
}

/// The compile scope: the let names so far (their slots NB..), and the curves' names.
struct Scope<'a> {
    lets: Vec<String>,
    curve_names: &'a [String],
}

impl Scope<'_> {
    fn declare(&mut self, name: &str) -> Result<u8, String> {
        if NB + self.lets.len() >= NV {
            return Err(format!("too many lets (max {})", NV - NB));
        }
        self.lets.push(name.to_owned());
        Ok((NB + self.lets.len() - 1) as u8)
    }
    fn var(&self, n: &str) -> Option<u8> {
        self.lets.iter().rposition(|l| l == n).map(|i| (NB + i) as u8).or_else(|| VARS.iter().position(|v| *v == n).map(|i| i as u8))
    }
}

struct Parser<'s, 'a> {
    s: &'s [u8],
    p: usize,
    sc: &'s Scope<'a>,
    out: Vec<Op>,
    depth: usize,
    max: usize,
}

impl Parser<'_, '_> {
    fn ws(&mut self) {
        while self.p < self.s.len() && self.s[self.p] == b' ' {
            self.p += 1;
        }
    }
    fn eat(&mut self, c: &str) -> bool {
        self.ws();
        let c = c.as_bytes();
        if self.s[self.p..].starts_with(c) {
            self.p += c.len();
            true
        } else {
            false
        }
    }
    fn push(&mut self, op: Op) {
        match op {
            Op::C(_) | Op::V(_) => self.depth += 1,
            Op::Bin(_) => self.depth -= 1,
            Op::F3(_) => self.depth -= 2,
            _ => {}
        }
        self.max = self.max.max(self.depth);
        self.out.push(op);
    }
    fn cmp(&mut self) -> Result<(), String> {
        self.add()?;
        loop {
            let f: fn(f32, f32) -> f32 = if self.eat("<=") {
                |a, c| bf(a <= c)
            } else if self.eat(">=") {
                |a, c| bf(a >= c)
            } else if self.eat("==") {
                |a, c| bf(a == c)
            } else if self.eat("<") {
                |a, c| bf(a < c)
            } else if self.eat(">") {
                |a, c| bf(a > c)
            } else {
                return Ok(());
            };
            self.add()?;
            self.push(Op::Bin(f));
        }
    }
    fn add(&mut self) -> Result<(), String> {
        self.mul()?;
        loop {
            let f: fn(f32, f32) -> f32 = if self.eat("+") {
                |a, c| a + c
            } else if self.eat("-") {
                |a, c| a - c
            } else {
                return Ok(());
            };
            self.mul()?;
            self.push(Op::Bin(f));
        }
    }
    fn mul(&mut self) -> Result<(), String> {
        self.unary()?;
        loop {
            let f: fn(f32, f32) -> f32 = if self.eat("*") {
                |a, c| a * c
            } else if self.eat("/") {
                |a, c| a / c
            } else if self.eat("%") {
                |a, c| a % c
            } else {
                return Ok(());
            };
            self.unary()?;
            self.push(Op::Bin(f));
        }
    }
    fn unary(&mut self) -> Result<(), String> {
        if self.eat("-") {
            self.unary()?;
            self.push(Op::Neg);
            return Ok(());
        }
        self.primary()
    }
    fn args(&mut self, n: usize) -> Result<(), String> {
        for k in 0..n {
            if k > 0 && !self.eat(",") {
                return Err("expected ','".into());
            }
            self.cmp()?;
        }
        if self.eat(")") { Ok(()) } else { Err("expected ')'".into()) }
    }
    fn primary(&mut self) -> Result<(), String> {
        self.ws();
        if self.eat("(") {
            self.cmp()?;
            return if self.eat(")") { Ok(()) } else { Err("expected ')'".into()) };
        }
        let start = self.p;
        let c = *self.s.get(self.p).ok_or("unexpected end")?;
        if c.is_ascii_digit() || c == b'.' {
            while self.p < self.s.len() && (self.s[self.p].is_ascii_digit() || self.s[self.p] == b'.') {
                self.p += 1;
            }
            let x = std::str::from_utf8(&self.s[start..self.p]).unwrap().parse::<f32>().map_err(|e| e.to_string())?;
            self.push(Op::C(x));
            return Ok(());
        }
        if !(c.is_ascii_alphabetic() || c == b'_') {
            return Err(format!("unexpected '{}'", c as char));
        }
        while self.p < self.s.len() && (self.s[self.p].is_ascii_alphanumeric() || self.s[self.p] == b'_') {
            self.p += 1;
        }
        let id = std::str::from_utf8(&self.s[start..self.p]).unwrap().to_owned();
        if self.eat("(") {
            return self.call(&id);
        }
        if let Some(v) = self.sc.var(&id) {
            self.push(Op::V(v));
        } else if let Some(c) = CONSTS.iter().find(|c| c.0 == id) {
            self.push(Op::C(c.1));
        } else {
            return Err(format!("unknown name '{id}'"));
        }
        Ok(())
    }
    fn call(&mut self, id: &str) -> Result<(), String> {
        let f1: Option<fn(f32) -> f32> = match id {
            "sin" => Some(f_sin),
            "cos" => Some(f_cos),
            "floor" => Some(f_floor),
            "abs" => Some(f32::abs),
            "sqrt" => Some(f_sqrt),
            "ease" => Some(ease),
            _ => None,
        };
        if let Some(f) = f1 {
            self.args(1)?;
            self.out.push(Op::F1(f));
            return Ok(());
        }
        let f2: Option<fn(f32, f32) -> f32> = match id {
            "min" => Some(f32::min),
            "max" => Some(f32::max),
            "hypot" => Some(hypot),
            "atan2" => Some(f32::atan2),
            "pow" => Some(f32::powf),
            _ => None,
        };
        if let Some(f) = f2 {
            self.args(2)?;
            self.push(Op::Bin(f));
            return Ok(());
        }
        let f3: Option<fn(f32, f32, f32) -> f32> = match id {
            "clamp" => Some(clamp3),
            "select" => Some(select),
            "lerp" => Some(lerp),
            _ => None,
        };
        if let Some(f) = f3 {
            self.args(3)?;
            self.push(Op::F3(f));
            return Ok(());
        }
        if id == "curve" {
            self.ws();
            let s = self.p;
            while self.p < self.s.len() && (self.s[self.p].is_ascii_alphanumeric() || matches!(self.s[self.p], b'_' | b'-')) {
                self.p += 1;
            }
            let name = std::str::from_utf8(&self.s[s..self.p]).unwrap();
            let ci = self.sc.curve_names.iter().position(|n| n == name).ok_or_else(|| format!("unknown curve '{name}'"))?;
            if !self.eat(",") {
                return Err("curve(name, x)".into());
            }
            self.cmp()?;
            if !self.eat(")") {
                return Err("expected ')'".into());
            }
            self.out.push(Op::Curve(ci as u16));
            return Ok(());
        }
        Err(format!("unknown function '{id}'"))
    }
}

fn compile_ex(e: &Ex, sc: &Scope) -> Result<Tape, String> {
    match e {
        Ex::N(x) => Ok(Box::new([Op::C(*x)])),
        Ex::S(s) => {
            let mut p = Parser { s: s.as_bytes(), p: 0, sc, out: Vec::new(), depth: 0, max: 0 };
            p.cmp().map_err(|m| format!("expression \"{s}\": {m}"))?;
            p.ws();
            if p.p != s.len() || p.depth != 1 {
                return Err(format!("expression \"{s}\": trailing text at {}", p.p));
            }
            if p.max > STACK {
                return Err(format!("expression \"{s}\": too deep"));
            }
            Ok(p.out.into_boxed_slice())
        }
    }
}

// ---------------------------------------------------------------- effects

struct Lets(Vec<(u8, Tape)>);

fn compile_lets(src: &[(String, Ex)], sc: &mut Scope) -> Result<Lets, String> {
    let mut v = Vec::new();
    for (name, e) in src {
        let t = compile_ex(e, sc)?; // (compiled before the name exists: a let reads the earlier ones)
        v.push((sc.declare(name)?, t));
    }
    Ok(Lets(v))
}

fn run_lets(l: &Lets, env: &mut Env, cv: &[Curve]) {
    for (slot, t) in &l.0 {
        env.0[*slot as usize] = eval(t, env, cv);
    }
}

enum Prim {
    Ring { at: [Tape; 3], r: Tape, w: Tape, pal: Tape, k: Tape, seed: Tape, segs: usize },
    Disc { at: [Tape; 3], r: Tape, wob: Tape, seed: Tape, pal: Tape, k: Tape, push: Tape },
    Shard { at: [Tape; 3], dir: [Tape; 3], len: Tape, w: Tape, wob: Tape, seed: Tape, pal: Tape, k: Tape, push: Tape },
    Star { at: [Tape; 3], r0: Tape, r1: Tape, n: usize, rot: Tape, d: [Tape; 2], wob: Tape, seed: Tape, pal: Tape, k: Tape, push: Tape },
    Flake { at: [Tape; 3], dir: [Tape; 3], nrm: [Tape; 3], len: Tape, w: Tape, rgb: [Tape; 3], glow: Tape },
    Line { a: [Tape; 3], b: [Tape; 3], w0: Tape, rgb: [Tape; 3], a0: Tape, mode: Mode, w1: Tape, a1: Tape },
    Wall { arc: bool, at: [Tape; 2], n: usize, r: Tape, bow: Tape, h: Tape, scal: usize, wob: Tape, seed: Tape, pal: Tape, k: Tape },
}

struct CLayer {
    when: Option<Tape>,
    rep: (u32, u32),
    lets: Lets,
    prim: Prim,
}

pub struct Fx {
    lets: Lets,
    layers: Vec<CLayer>,
}

/// A name of the art pack's kit (Lille's `lb-*` / `br-*` and his rifle) while the pack is not loaded: checked by a test instead
/// (`embedded_data_compiles` loads it).
fn later(d: &Data, name: &str) -> bool {
    !d.art_loaded() && (name.starts_with("lb-") || name.starts_with("br-") || name == "diagramm")
}

fn compile_layer(l: &Layer, sc: &mut Scope) -> Result<CLayer, String> {
    let rep = match l.rep.as_deref() {
        None => (1, 1),
        Some([n]) => (*n, 1),
        Some([n, m]) => (*n, *m),
        _ => return Err("rep: [n] or [n, m]".into()),
    };
    let lets = compile_lets(&l.lets, sc)?;
    let when = l.when.as_ref().map(|e| compile_ex(e, sc)).transpose()?;
    let one = |f: &Option<Ex>, name: &str, def: Option<f32>| -> Result<Tape, String> {
        match (f, def) {
            (Some(e), _) => compile_ex(e, sc),
            (None, Some(d)) => Ok(Box::new([Op::C(d)])),
            (None, None) => Err(format!("{} needs {name}", l.p)),
        }
    };
    let many = |f: &Option<Vec<Ex>>, name: &str, n: usize| -> Result<Vec<Tape>, String> {
        let v = f.as_ref().ok_or_else(|| format!("{} needs {name}", l.p))?;
        if v.len() != n {
            return Err(format!("{}: {name} takes {n} values", l.p));
        }
        v.iter().map(|e| compile_ex(e, sc)).collect()
    };
    fn arr<const N: usize>(v: Vec<Tape>) -> [Tape; N] {
        v.try_into().ok().unwrap()
    }
    let pal = || one(&l.pal, "pal", None);
    let k = || one(&l.k, "k", Some(1.0));
    let seed = || one(&l.seed, "seed", Some(0.0));
    let prim = match l.p.as_str() {
        "ring" => Prim::Ring {
            at: arr(many(&l.at, "at", 3)?),
            r: one(&l.r, "r", None)?,
            w: one(&l.w, "w", None)?,
            pal: pal()?,
            k: k()?,
            seed: seed()?,
            segs: l.n.unwrap_or(16) as usize,
        },
        "disc" => Prim::Disc {
            at: arr(many(&l.at, "at", 3)?),
            r: one(&l.r, "r", None)?,
            wob: one(&l.wob, "wob", Some(0.0))?,
            seed: seed()?,
            pal: pal()?,
            k: k()?,
            push: one(&l.push, "push", Some(0.0))?,
        },
        "flake" => Prim::Flake {
            at: arr(many(&l.at, "at", 3)?),
            dir: arr(many(&l.dir, "dir", 3)?),
            nrm: arr(many(&l.nrm, "nrm", 3)?),
            len: one(&l.len, "len", None)?,
            w: one(&l.w, "w", None)?,
            rgb: arr(many(&l.rgb, "rgb", 3)?),
            glow: one(&l.glow, "glow", Some(0.0))?,
        },
        "shard" => Prim::Shard {
            at: arr(many(&l.at, "at", 3)?),
            dir: arr(many(&l.dir, "dir", 3)?),
            len: one(&l.len, "len", None)?,
            w: one(&l.w, "w", None)?,
            wob: one(&l.wob, "wob", Some(0.0))?,
            seed: seed()?,
            pal: pal()?,
            k: k()?,
            push: one(&l.push, "push", Some(0.0))?,
        },
        "star" => Prim::Star {
            at: arr(many(&l.at, "at", 3)?),
            r0: one(&l.r0, "r0", None)?,
            r1: one(&l.r1, "r1", None)?,
            n: l.n.unwrap_or(4) as usize,
            rot: one(&l.rot, "rot", Some(0.0))?,
            d: if l.d.is_some() { arr(many(&l.d, "d", 2)?) } else { [Box::new([Op::C(0.0)]), Box::new([Op::C(0.0)])] },
            wob: one(&l.wob, "wob", Some(0.0))?,
            seed: seed()?,
            pal: pal()?,
            k: k()?,
            push: one(&l.push, "push", Some(0.0))?,
        },
        "line" => Prim::Line {
            a: arr(many(&l.a, "a", 3)?),
            b: arr(many(&l.b, "b", 3)?),
            w0: one(&l.w0, "w0", None)?,
            rgb: arr(many(&l.rgb, "rgb", 3)?),
            a0: one(&l.a0, "a0", Some(1.0))?,
            mode: match l.mode.as_deref() {
                None | Some("add") => Mode::Add,
                Some("alpha") => Mode::Alpha,
                Some("toon") => Mode::Toon,
                Some(m) => return Err(format!("line: mode {m}")),
            },
            w1: one(&l.w1, "w1", None)?,
            a1: one(&l.a1, "a1", Some(1.0))?,
        },
        "wall" => {
            let arc = match l.shape.as_deref() {
                Some("circle") | None => false,
                Some("arc") => true,
                Some(s) => return Err(format!("wall: shape {s}")),
            };
            let n = l.n.unwrap_or(if arc { 6 } else { 12 }) as usize;
            if n + 1 > 16 {
                return Err("wall: n <= 15".into());
            }
            Prim::Wall {
                arc,
                at: arr(many(&l.at, "at", 2)?),
                n,
                r: one(&l.r, "r", None)?,
                bow: one(&l.bow, "bow", Some(0.0))?,
                h: one(&l.h, "h", None)?,
                scal: l.scal.unwrap_or(6) as usize,
                wob: one(&l.wob, "wob", Some(0.12))?,
                seed: seed()?,
                pal: pal()?,
                k: k()?,
            }
        }
        p => return Err(format!("unknown primitive '{p}'")),
    };
    Ok(CLayer { when, rep, lets, prim })
}

/// Draw effect FX with ENV (its anchor, hazard or cinematic variables filled by the caller).
fn draw_fx(c: &mut Ctx, tab: &Table, fx: &Fx, env: &mut Env) {
    let cv = &tab.curves[..];
    run_lets(&fx.lets, env, cv);
    for l in &fx.layers {
        for i in 0..l.rep.0 {
            for j in 0..l.rep.1 {
                (env.0[11], env.0[12]) = (i as f32, j as f32);
                run_lets(&l.lets, env, cv);
                if l.when.as_ref().is_some_and(|w| eval(w, env, cv) == 0.0) {
                    continue;
                }
                draw_prim(c, &l.prim, env, cv);
            }
        }
    }
}

fn draw_prim(c: &mut Ctx, p: &Prim, env: &Env, cv: &[Curve]) {
    let e = |t: &Tape| eval(t, env, cv);
    let v3 = |a: &[Tape; 3]| [e(&a[0]), e(&a[1]), e(&a[2])];
    match p {
        Prim::Ring { at, r, w, pal, k, seed, segs } => {
            let [x, y, z] = v3(at);
            tring(c, x, y, z, e(r), e(w), e(pal), e(k), e(seed), *segs)
        }
        Prim::Disc { at, r, wob, seed, pal, k, push } => {
            let [x, y, z] = v3(at);
            fx_disc(c, x, y, z, e(r), e(wob), e(seed), e(pal), e(k), e(push))
        }
        Prim::Flake { at, dir, nrm, len, w, rgb, glow } => {
            let unit = |v: [f32; 3]| {
                let l = crate::fx::f_hypot3(v[0], v[1], v[2]).max(1e-5);
                v.map(|x| x / l)
            };
            // (its face turned square to its length, as `lay_flake` wants)
            let (d, n) = (unit(v3(dir)), v3(nrm));
            let dn = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
            let n = unit([0, 1, 2].map(|j| n[j] - dn * d[j]));
            crate::fx::paint::lay_flake(c, v3(at), d, n, [e(len), e(w)], v3(rgb), e(glow))
        }
        Prim::Shard { at, dir, len, w, wob, seed, pal, k, push } => {
            let ([x, y, z], [dx, dy, dz]) = (v3(at), v3(dir));
            fx_shard(c, x, y, z, dx, dy, dz, e(len), e(w), e(wob), e(seed), e(pal), e(k), e(push))
        }
        Prim::Star { at, r0, r1, n, rot, d, wob, seed, pal, k, push } => {
            let [x, y, z] = v3(at);
            fx_star(c, x, y, z, e(r0), e(r1), *n, e(rot), e(&d[0]), e(&d[1]), e(wob), e(seed), e(pal), e(k), e(push))
        }
        Prim::Line { a, b, w0, rgb, a0, mode, w1, a1 } => {
            let [r, g, bl] = v3(rgb);
            fx_line(c, v3(a), v3(b), e(w0), r, g, bl, e(a0), *mode, e(w1), e(a1))
        }
        Prim::Wall { arc, at, n, r, bow, h, scal, wob, seed, pal, k } => {
            let (mut xs, mut zs) = ([0.0f32; 16], [0.0f32; 16]);
            let (x, z, r) = (e(&at[0]), e(&at[1]), e(r));
            if *arc {
                // across the facing's right (-fz, fx), bowed forward by BOW at the middle
                let (fx, fz, bow) = (env.0[8], env.0[9], e(bow));
                for i in 0..=*n {
                    let u = (i as f32 / *n as f32) * 2.0 - 1.0;
                    let bw = (1.0 - u * u) * bow;
                    (xs[i], zs[i]) = (x + r * u * -fz + bw * fx, z + r * u * fx + bw * fz);
                }
            } else {
                for i in 0..=*n {
                    let a = i as f32 * (std::f32::consts::TAU / *n as f32);
                    (xs[i], zs[i]) = (x + r * f_cos(a), z + r * f_sin(a));
                }
            }
            fx_wall(c, &xs, &zs, *n + 1, e(h), *scal, e(wob), e(seed), e(pal), e(k))
        }
    }
}

// ---------------------------------------------------------------- cinematics

enum Act {
    Swap { weapon: Option<&'static str>, body: Option<&'static str> },
    Clip { name: Option<&'static str>, args: [Tape; 3] },
    Lens([Tape; 2]),
    ShotOn([Tape; 6]),
    Cam([Tape; 6]),
    Sfx { key: &'static str, args: [Tape; 2] },
    Flash([Tape; 5]),
    Silence(Tape),
    Impact { kind: &'static str, frames: Tape },
    Shake([Tape; 2]),
    Desat(Tape),
    Silhouette,
    Unsilhouette,
    Caption(&'static duel_data::fx::Cap),
    CaptionExit,
    Fx(usize),
    Face(crate::scene::Face, Tape),
    RibbonLift(Tape),
    AuraOff,
}

struct Ev {
    from: i64,
    /// `Some(to)`: a draw-mode range [from, to); `None`: a step-mode form at FROM.
    to: Option<i64>,
    when: Option<Tape>,
    /// The actor (or, for an fx, the anchor) is the other fighter.
    other: bool,
    act: Act,
}

pub struct Cine {
    pub len: i64,
    pub hold: i64,
    lets: Lets,
    ev: Vec<Ev>,
}

/// Everything compiled: the curves, the effects and the cinematics, by name.
pub struct Table {
    curves: Vec<Curve>,
    fx_names: Vec<String>,
    fx: Vec<Fx>,
    cine_names: Vec<String>,
    cines: Vec<Cine>,
}

fn leak(s: &str) -> &'static str {
    // ponytail: one-time leak at load (a few strings) so the look forms keep their `&'d str` / `&'static str` APIs; reload = new page.
    Box::leak(s.to_owned().into_boxed_str())
}

impl Table {
    /// Compile D's fx.json and cines.json (the first error names the effect / cinematic and the layer / event).
    pub fn compile(d: &Data) -> Result<Table, String> {
        let curve_names: Vec<String> = d.fx.curves.keys().cloned().collect();
        let curves: Vec<Curve> = d
            .fx
            .curves
            .iter()
            .map(|(n, k)| {
                if k.is_empty() || k.windows(2).any(|w| w[1][0] < w[0][0]) {
                    Err(format!("curve {n}: keys [t, value] must be non-empty and ascending in t"))
                } else {
                    Ok(k.clone().into_boxed_slice())
                }
            })
            .collect::<Result<_, _>>()?;
        let mut fx = Vec::new();
        for (name, def) in &d.fx.fx {
            let mut sc = Scope { lets: Vec::new(), curve_names: &curve_names };
            let res = (|| {
                let lets = compile_lets(&def.lets, &mut sc)?;
                let layers = def.layers.iter().enumerate().map(|(i, l)| {
                    let mark = sc.lets.len();
                    let r = compile_layer(l, &mut sc).map_err(|e| format!("layer {i}: {e}"));
                    sc.lets.truncate(mark); // (a layer's lets live in the layer)
                    r
                }).collect::<Result<_, _>>()?;
                Ok::<_, String>(Fx { lets, layers })
            })();
            fx.push(res.map_err(|e| format!("fx.json {name}: {e}"))?);
        }
        let fx_names: Vec<String> = d.fx.fx.keys().cloned().collect();
        let mut cines = Vec::new();
        for (name, def) in &d.cines {
            let mut sc = Scope { lets: Vec::new(), curve_names: &curve_names };
            let res = (|| {
                let lets = compile_lets(&def.lets, &mut sc)?;
                let ev = def.events.iter().enumerate().map(|(i, e)| compile_event(e, &mut sc, d, &fx_names).map_err(|m| format!("event {i} ({}): {m}", e.op))).collect::<Result<_, _>>()?;
                Ok::<_, String>(Cine { len: def.len, hold: def.hold, lets, ev })
            })();
            cines.push(res.map_err(|e| format!("cines.json {name}: {e}"))?);
        }
        Ok(Table { curves, fx_names, fx, cine_names: d.cines.keys().cloned().collect(), cines })
    }

    fn fx_ix(&self, name: &str) -> Option<usize> {
        self.fx_names.iter().position(|n| n == name)
    }
    pub fn cine(&self, name: &str) -> Option<&Cine> {
        self.cine_names.iter().position(|n| n == name).map(|i| &self.cines[i])
    }
}

fn compile_event(e: &duel_data::fx::Event, sc: &mut Scope, d: &Data, fx_names: &[String]) -> Result<Ev, String> {
    let (from, to) = match e.f {
        Frames::At(f) => (f, None),
        Frames::Range([a, z]) => (a, Some(z)),
    };
    let other = match e.who.as_deref() {
        None | Some("a") => false,
        Some("v") => true,
        Some(w) => return Err(format!("who: {w}")),
    };
    let when = e.when.as_ref().map(|w| compile_ex(w, sc)).transpose()?;
    let v = |n: usize| -> Result<Vec<Tape>, String> {
        let a = e.v.as_ref().ok_or_else(|| format!("needs v ({n} values)"))?;
        if a.len() != n {
            return Err(format!("v takes {n} values"));
        }
        a.iter().map(|x| compile_ex(x, sc)).collect()
    };
    fn arr<const N: usize>(v: Vec<Tape>) -> [Tape; N] {
        v.try_into().ok().unwrap()
    }
    let name = || e.name.as_deref().ok_or_else(|| "needs name".to_string());
    let act = match e.op.as_str() {
        "swap" => {
            if let Some(w) = &e.weapon
                && !w.is_empty()
                && !d.weapons.contains_key(w)
                && !later(d, w)
            {
                return Err(format!("no weapon {w}")); // ("": empty hands)
            }
            if let Some(w) = &e.body {
                d.bodies.get(w).ok_or_else(|| format!("no body {w}"))?;
            }
            Act::Swap { weapon: e.weapon.as_deref().map(leak), body: e.body.as_deref().map(leak) }
        }
        "clip" => {
            let n = name()?;
            if n != "$stance" && !d.clips.contains_key(n) && !later(d, n) {
                return Err(format!("no clip {n}"));
            }
            Act::Clip { name: (n != "$stance").then(|| leak(n)), args: arr(v(3)?) }
        }
        "lens" => Act::Lens(arr(v(2)?)),
        "shot_on" => Act::ShotOn(arr(v(6)?)),
        "cam" => Act::Cam(arr(v(6)?)),
        "sfx" => {
            let n = name()?;
            let key = crate::audio::bank::SOUNDS.iter().find(|s| s.0 == n).ok_or_else(|| format!("no sound {n}"))?.0;
            Act::Sfx { key, args: arr(v(2)?) }
        }
        "flash" => Act::Flash(arr(v(5)?)),
        "silence" => Act::Silence(v(1)?.remove(0)),
        "impact" => Act::Impact { kind: leak(name()?), frames: v(1)?.remove(0) },
        "shake" => Act::Shake(arr(v(2)?)),
        "desat" => Act::Desat(v(1)?.remove(0)),
        "silhouette" => Act::Silhouette,
        "unsilhouette" => Act::Unsilhouette,
        "caption" => Act::Caption(Box::leak(Box::new(e.cap.clone().ok_or("needs cap")?))),
        "caption_exit" => Act::CaptionExit,
        "face" => {
            use crate::scene::Face;
            let face = match name()? {
                "neutral" => Face::Neutral,
                "shout" => Face::Shout,
                "hurt" => Face::Hurt,
                "closed" => Face::Closed,
                n => return Err(format!("no face {n}")),
            };
            Act::Face(face, v(1)?.remove(0))
        }
        "ribbon_lift" => Act::RibbonLift(v(1)?.remove(0)),
        "aura_off" => Act::AuraOff,
        "fx" => {
            let n = name()?;
            Act::Fx(fx_names.iter().position(|x| x == n).ok_or_else(|| format!("no fx {n}"))?)
        }
        o => return Err(format!("unknown op '{o}'")),
    };
    Ok(Ev { from, to, when, other, act })
}

// ---------------------------------------------------------------- playing

/// A hazard's variables (the kit adds its own, `FROST`).
pub fn hazard_env(hz: &duel_sim::components::Hazard) -> Env {
    let mut e = Env::default();
    let (fx, fz) = (duel_sim::math::fwd_x(hz.yaw), duel_sim::math::fwd_z(hz.yaw));
    e.0[..11].copy_from_slice(&[hz.age as f32 / hz.life.max(1) as f32, hz.age as f32, hz.life as f32, hz.delay as f32, hz.size, hz.x, hz.z, hz.yaw, fx, fz, 0.0]);
    e
}

/// Draw effect NAME for a hazard (an unknown name draws nothing: `check-data` and the tests catch it).
pub fn play_hz(c: &mut Ctx, name: &str, mut env: Env) {
    let tab = c.fx.json.clone();
    if let Some(i) = tab.fx_ix(name) {
        draw_fx(c, &tab, &tab.fx[i], &mut env);
    }
}

impl<'d> crate::scene::Scene<'d> {
    /// Cinematic NAME's step-mode forms at frame CF.
    pub(crate) fn json_cine_at(&mut self, m: &duel_sim::state::Match, name: &str, cf: i64, a: duel_sim::ecs::Entity, v: duel_sim::ecs::Entity) {
        let tab = self.fx.json.clone();
        let Some(cine) = tab.cine(name) else { return };
        let mut env = self.cine_env(m, cf, a, v);
        run_lets(&cine.lets, &mut env, &tab.curves);
        for ev in cine.ev.iter().filter(|e| e.to.is_none() && e.from == cf) {
            if ev.when.as_ref().is_some_and(|w| eval(w, &env, &tab.curves) == 0.0) {
                continue;
            }
            self.do_act(m, &tab, ev, &env, a, v, None);
        }
    }

    /// Cinematic NAME's draw-mode forms at frame CF.
    pub(crate) fn json_cine_during(&mut self, m: &duel_sim::state::Match, name: &str, cf: i64, a: duel_sim::ecs::Entity, v: duel_sim::ecs::Entity, out: &mut crate::draw::FrameOut) {
        let tab = self.fx.json.clone();
        let Some(cine) = tab.cine(name) else { return };
        let mut env = self.cine_env(m, cf, a, v);
        run_lets(&cine.lets, &mut env, &tab.curves);
        for ev in &cine.ev {
            let Some(to) = ev.to else { continue };
            if cf < ev.from || cf >= to {
                continue;
            }
            env.0[T] = (cf - ev.from) as f32 / (to - ev.from).max(1) as f32;
            env.0[14] = (cf - ev.from) as f32;
            if ev.when.as_ref().is_some_and(|w| eval(w, &env, &tab.curves) == 0.0) {
                continue;
            }
            self.do_act(m, &tab, ev, &env, a, v, Some(out));
        }
    }

    fn cine_env(&self, m: &duel_sim::state::Match, cf: i64, a: duel_sim::ecs::Entity, v: duel_sim::ecs::Entity) -> Env {
        use duel_sim::fighter::{pos_of, yaw_of};
        let (p, q, yaw) = (pos_of(m, a), pos_of(m, v), yaw_of(m, a));
        let mut e = Env::default();
        e.0[5..10].copy_from_slice(&[p[0], p[2], yaw, duel_sim::math::fwd_x(yaw), duel_sim::math::fwd_z(yaw)]);
        e.0[13..20].copy_from_slice(&[cf as f32, 0.0, p[0], p[2], q[0], q[2], bf(self.portrait_p())]);
        // the actor's posed points (last drawn joints): the mouth, the blade's guard and its tip (zeros before it is first drawn)
        if let Some(md) = self.model(a) {
            use crate::rig::{body_weapon_point, joint_index, joint_point};
            let mo = joint_point(&md.joints[joint_index(&self.data.rig, "head")], [0.0, 0.07, 0.07]);
            e.0[20..23].copy_from_slice(&mo);
            if let Some(wd) = self.data.weapons.get(md.weapon) {
                e.0[23..26].copy_from_slice(&body_weapon_point(&md.joints, wd.base));
                e.0[26..29].copy_from_slice(&body_weapon_point(&md.joints, wd.len));
            }
        }
        e
    }

    #[allow(clippy::too_many_arguments)]
    fn do_act(&mut self, m: &duel_sim::state::Match, tab: &Table, ev: &Ev, env: &Env, a: duel_sim::ecs::Entity, v: duel_sim::ecs::Entity, out: Option<&mut crate::draw::FrameOut>) {
        let cv = &tab.curves[..];
        let e = |t: &Tape| eval(t, env, cv);
        let who = if ev.other { v } else { a };
        match &ev.act {
            Act::Swap { weapon, body } => {
                if let Some(w) = weapon {
                    self.set_weapon(who, w);
                }
                if let Some(bd) = body {
                    let data: &'d Data = self.data;
                    let key = data.bodies.get_key_value(*bd).map(|k| k.0.as_str()).unwrap();
                    if let Some(md) = self.model_mut(who) {
                        md.body = key;
                    }
                }
            }
            Act::Clip { name, args } => {
                let data: &'d Data = self.data;
                let n: &'d str = match name {
                    Some(n) => data.clips.get_key_value(*n).map(|k| k.0.as_str()).unwrap(),
                    None => Self::stance(m, who),
                };
                self.clip(m, who, n, e(&args[0]), e(&args[1]), e(&args[2]));
            }
            Act::Lens(x) => self.lens(e(&x[0]), e(&x[1])),
            Act::ShotOn(x) => self.shot_on(m, who, e(&x[0]), e(&x[1]), e(&x[2]), e(&x[3]), e(&x[4]), e(&x[5])),
            Act::Cam(x) => self.cine_cam(e(&x[0]), e(&x[1]), e(&x[2]), e(&x[3]), e(&x[4]), e(&x[5])),
            Act::Sfx { key, args } => self.sfx(key, e(&args[0]), e(&args[1])),
            Act::Flash(x) => self.ui_flash(e(&x[0]), e(&x[1]), e(&x[2]), e(&x[3]), e(&x[4])),
            Act::Silence(f) => self.silence(e(f)),
            Act::Impact { kind, frames } => self.impact(kind, e(frames)),
            Act::Shake(x) => self.shake(e(&x[0]), e(&x[1])),
            Act::Desat(x) => self.draw.post.grade_desat = e(x),
            Act::Silhouette => self.silhouette_black(who),
            Act::Unsilhouette => self.unsilhouette(),
            Act::Caption(c) => {
                let mut bc = self.bcap(&c.kanji);
                (bc.kanji2, bc.reading, bc.sub, bc.mark, bc.side, bc.ink, bc.hanko) =
                    (c.kanji2.as_deref(), c.reading.as_deref(), c.sub.as_deref(), c.mark.as_deref(), c.side, c.ink, c.hanko);
                self.caption(bc);
            }
            Act::CaptionExit => self.caption_exit(),
            Act::Face(face, secs) => {
                let secs = e(secs);
                if let Some(md) = self.model_mut(who) {
                    crate::draw::fighter::face_beat(md, *face, secs, false);
                }
            }
            Act::AuraOff => self.cine.aura_off = Some(who),
            Act::RibbonLift(u) => {
                if let Some(f) = m.fighter.get(who) {
                    self.fl.kits.ru[f.side as usize].lift = e(u);
                }
            }
            Act::Fx(i) => {
                if let Some(out) = out {
                    // the anchor: the actor (or the other) for x z yaw fx fz
                    let mut fe = *env;
                    if ev.other {
                        use duel_sim::fighter::{pos_of, yaw_of};
                        let (q, yaw) = (pos_of(m, v), yaw_of(m, v));
                        fe.0[5..10].copy_from_slice(&[q[0], q[2], yaw, duel_sim::math::fwd_x(yaw), duel_sim::math::fwd_z(yaw)]);
                    }
                    let c = &mut self.ctx(out);
                    draw_fx(c, tab, &tab.fx[*i], &mut fe);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str, set: &[(usize, f32)]) -> f32 {
        let sc = Scope { lets: vec![], curve_names: &["c".to_string()] };
        let t = compile_ex(&Ex::S(src.into()), &sc).unwrap();
        let mut env = Env::default();
        for (i, v) in set {
            env.0[*i] = *v;
        }
        eval(&t, &env, &[vec![[0.0, 0.0], [1.0, 2.0]].into_boxed_slice()])
    }

    #[test]
    fn expressions() {
        assert_eq!(run("1+2*3-4/2", &[]), 5.0);
        assert_eq!(run("-(1-t)*2", &[(T, 0.25)]), -1.5);
        assert_eq!(run("select(t>0.5, 10, 20)+(t<=0.5)", &[(T, 0.25)]), 21.0);
        assert_eq!(run("curve(c, t)", &[(T, 0.25)]), 0.5);
        assert_eq!(run("clamp(7 % 4, 0, 2.5) + floor(1.7) + steel", &[]), 2.5 + 1.0 + PAL_STEEL);
        assert_eq!(run("ease(0.5)", &[]), 0.75);
        for bad in ["1+", "foo", "min(1)", "curve(zz, 1)", "(1", "1 2"] {
            let sc = Scope { lets: vec![], curve_names: &["c".to_string()] };
            assert!(compile_ex(&Ex::S(bad.into()), &sc).is_err(), "{bad}");
        }
    }

    /// The embedded files compile, and every cinematic's `len` / `hold` is the sim's.
    #[test]
    fn embedded_data_compiles() {
        let d = Data::embedded();
        let t = Table::compile(&d).unwrap();
        use duel_sim::rukia::cine::RuCine;
        let lille = duel_sim::barro::cine::LbCine::Jilliel.info();
        for (n, len, hold) in [("ru-hakka-cine", RuCine::Hakka.frames(), RuCine::Hakka.hold_frame()), ("ru-zero-cine", RuCine::Zero.frames(), RuCine::Zero.hold_frame()), ("lb-jilliel-cine", lille.1, lille.2)] {
            let c = t.cine(n).expect(n);
            assert_eq!((c.len, c.hold), (len, hold), "{n}");
        }
        d.ensure_art("barro"); // (the names of the art pack, which a startup compile lets through)
        Table::compile(&d).unwrap();
        for n in ["ru-byakurai", "ru-sokatsui", "ru-rikujo", "ru-tsukishiro", "ru-pillar", "ru-hakuren"] {
            assert!(t.fx_ix(n).is_some(), "{n}");
        }
    }

    /// A typo is an error naming the effect and the layer, not a silent blank.
    #[test]
    fn errors_name_the_place() {
        let mut d = Data::embedded();
        d.fx.fx.get_mut("ru-pillar").unwrap().layers[1].r = Some(Ex::S("size*".into()));
        let e = Table::compile(&d).err().expect("an error");
        assert!(e.contains("ru-pillar") && e.contains("layer 1"), "{e}");
        let mut d = Data::embedded();
        let ev = &mut d.cines.get_mut("ru-hakka-cine").unwrap().events;
        let i = ev.iter().position(|e| e.op == "sfx").expect("a sound event");
        ev[i].name = Some("no-such-sound".into());
        assert!(Table::compile(&d).err().unwrap().contains(&format!("event {i}")));
    }
}
