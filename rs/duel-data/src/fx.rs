//! `fx.json` and `cines.json`: effects and cinematic timelines as data (docs/style/FX_JSON.md). The types only (serde, unknown fields
//! denied); `duel_look::fxjson` compiles them (expressions, names) and plays them.
use serde::Deserialize;
use std::collections::BTreeMap;

/// A number, or an expression over the effect's variables (`"0.9*k"`, `"size*cos(i*1.0471976)"`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Ex {
    N(f32),
    S(String),
}

/// `fx.json`: the shared curves (piecewise linear `[t, value]` keys) and the named effects.
#[derive(Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct FxFile {
    #[serde(default)]
    pub curves: BTreeMap<String, Vec<[f32; 2]>>,
    pub fx: BTreeMap<String, FxDef>,
}

/// One effect: `let` (name, expression) pairs evaluated in order each frame, then the layers drawn in order.
#[derive(Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct FxDef {
    #[serde(default, rename = "let")]
    pub lets: Vec<(String, Ex)>,
    pub layers: Vec<Layer>,
}

/// One primitive (`p`: ring disc shard star line wall) with its parameters. Which fields a primitive reads: FX_JSON.md. A field a
/// primitive does not read is an error at load.
#[derive(Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub p: String,
    /// Skip the layer (this iteration) when it evaluates to 0.
    pub when: Option<Ex>,
    /// Repeat counts `[n]` or `[n, m]`: the variables `i` (0..n) and `j` (0..m).
    pub rep: Option<Vec<u32>>,
    /// Per-iteration lets (after `i`, `j` are set, before `when`).
    #[serde(default, rename = "let")]
    pub lets: Vec<(String, Ex)>,
    pub at: Option<Vec<Ex>>,
    pub a: Option<Vec<Ex>>,
    pub b: Option<Vec<Ex>>,
    pub dir: Option<Vec<Ex>>,
    pub d: Option<Vec<Ex>>,
    pub rgb: Option<Vec<Ex>>,
    pub r: Option<Ex>,
    pub r0: Option<Ex>,
    pub r1: Option<Ex>,
    pub w: Option<Ex>,
    pub w0: Option<Ex>,
    pub w1: Option<Ex>,
    pub len: Option<Ex>,
    /// `flake`: its face's normal, its glow.
    pub nrm: Option<Vec<Ex>>,
    pub glow: Option<Ex>,
    pub h: Option<Ex>,
    pub bow: Option<Ex>,
    pub rot: Option<Ex>,
    pub wob: Option<Ex>,
    pub seed: Option<Ex>,
    pub pal: Option<Ex>,
    pub k: Option<Ex>,
    pub push: Option<Ex>,
    pub a0: Option<Ex>,
    pub a1: Option<Ex>,
    /// ring: segments; star: points; wall: segments (circle 12, arc 6); wall: scallops.
    pub n: Option<u32>,
    pub scal: Option<u32>,
    /// line: "add" | "alpha" | "toon". wall: "circle" | "arc".
    pub mode: Option<String>,
    pub shape: Option<String>,
}

/// `cines.json`: the cinematics by name (the sim's DEFCINE symbol, lower case, `ru-hakka-cine`).
pub type CineFile = BTreeMap<String, CineDef>;

#[derive(Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct CineDef {
    /// `:len` and `:hold`: documented here, checked against the sim's table by a test.
    pub len: i64,
    pub hold: i64,
    #[serde(default, rename = "let")]
    pub lets: Vec<(String, Ex)>,
    pub events: Vec<Event>,
}

/// A frame (a step-mode form at that cinematic frame) or a range `[from, to)` (a draw-mode form while it holds, `u` 0..1 across it).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(untagged)]
pub enum Frames {
    At(i64),
    Range([i64; 2]),
}

impl Default for Frames {
    fn default() -> Self {
        Frames::At(0)
    }
}

/// One timeline event: `do` names the operation, `v` its numeric arguments in the operation's order (FX_JSON.md).
#[derive(Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub f: Frames,
    #[serde(rename = "do")]
    pub op: String,
    /// Run only while this evaluates to non-zero (`"portrait"`, `"1-portrait"`).
    pub when: Option<Ex>,
    /// The actor: `a` (the cinematic's actor, default) or `v` (the other).
    pub who: Option<String>,
    pub v: Option<Vec<Ex>>,
    /// clip: a clip name, `$stance` (his kit's stance). sfx: a bank key. impact: a kind. fx: an effect name.
    pub name: Option<String>,
    /// swap: the form shown from this frame (either or both).
    pub weapon: Option<String>,
    pub body: Option<String>,
    pub cap: Option<Cap>,
}

/// A caption (`canvas::Bcap`'s fields).
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Cap {
    pub kanji: String,
    pub kanji2: Option<String>,
    pub reading: Option<String>,
    pub sub: Option<String>,
    pub mark: Option<String>,
    #[serde(default)]
    pub side: i32,
    #[serde(default)]
    pub ink: bool,
    #[serde(default)]
    pub hanko: bool,
}
