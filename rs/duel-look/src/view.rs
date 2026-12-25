//! The art viewer's look half (M6 Task 5, ruling M6-R10): port of tests/duel-view.lisp, the frozen `dist/duelview` the motion-style
//! skill reviews clips with, as data and a draw over `FrameOut` (no Bevy; `duel-app`'s `?view` drives it).
//!
//! Ported commands (VIEW-DEBUG's, each range bounded: the Lisp's COND order let a dropped branch's codes fall into the next):
//! - `1000000+1000*i+k` the strip of clip i (`clip_index`'s order): k 0 four frames, k 1 eight, k 2 the eight from 33 degrees off the
//!   front (`strip_frames`);
//! - `900000+i` clip i looping live on the actors that own it;
//! - `3000+d` (d < 1000) the turntable at d degrees; `4000` the stage off / on;
//! - `6000+i` / `6100+i` the camera on actor i: full body / head and chest;
//! - `2000+k` scenes 0 (base forms), 1 (awakened), 3 (mirror match), 4 (on the stage);
//! - `8000+k` (the Rust viewer's own, DUEL_HITFEEL §7): the damage poses on Ichigo frozen on SH-FLINCH's first key, k 0-2 one
//!   height's three strengths (high, mid, low; light, heavy, big) on a hit on his right, k 3 a heavy high hit on his left, none, on his
//!   right (`dmg_sheet`).
//!
//! Left on the branch `lisp-archive` (a log line says so): the sounds (5000+i), the faces (6200+ / 6210+ / 6300+), the grip strips
//! (7000+k), the weapons alone (4100+), the cracks (4002 / 4003), actors off (4004), the proportions log (4005), the spin (4001),
//! scenes 5 / 6 / 7 / 9, and the keyboard.
use crate::anim::{Anim, POSE_N};
use crate::draw::camera::Camera;
use crate::draw::fighter::{draw_body, BodyArgs, BodyCtx, FighterLooks, Hide};
use crate::draw::frame;
use crate::draw::stage::{stage_draw, StageMeshes, StageState};
use crate::fx::{self, Ctx, FxState};
use crate::rig::{pose_fk, Mat4, NJ, WEAPON_R};
use crate::scene::SceneInputs;
use crate::{CosRng, FrameOut};
use duel_data::{Clip, Data};
use duel_sim::cl::round_f32;
use duel_sim::math::deg;
use std::f64::consts::PI;

/// The clips of the frozen viewer's image: body.lisp's shared `sh-`, ken-art.lisp's `ke-`, ichigo-art.lisp's `ic-` (its build list,
/// tests/duel-view.lisp's header). The data's other clips (Hisagi's `hs-`, Yamamoto's `ya-` and his skeletons' `sk-`) were never in
/// it; `hs-` sorts before `ic-`, so taking them would renumber every strip the scripts name.
const PREFIXES: [&str; 3] = ["ic-", "ke-", "sh-"];

/// port: engine/lisp/anim.lisp LIST-CLIPS over the viewer's image — its clip names sorted by STRING< on the symbol names (upper
/// case; the data's names are lower case, so the comparison upcases each byte).
pub fn clip_index(data: &Data) -> Vec<&str> {
    let mut v: Vec<&str> = data.clips.keys().map(String::as_str).filter(|n| PREFIXES.iter().any(|p| n.starts_with(p))).collect();
    v.sort_by(|a, b| a.bytes().map(|c| c.to_ascii_uppercase()).cmp(b.bytes().map(|c| c.to_ascii_uppercase())));
    v
}

/// CL `(round a b)` of two non-negative integers: half to even.
fn round_div(a: u32, b: u32) -> u32 {
    let (q, r) = (a / b, a % b);
    if 2 * r > b || (2 * r == b && q % 2 == 1) { q + 1 } else { q }
}

/// port: duel-view.lisp STRIKE-SAR — a DEFSTRIKE clip's (S A R) frames from its :s / :a marks (`(round (* 60 x))`, half to even),
/// None for other clips.
pub fn strike_sar(clip: &Clip) -> Option<[u32; 3]> {
    let s = *clip.marks.get("s")?;
    let a = clip.marks["a"];
    let fr = |x: f32| round_f32(60.0 * x);
    Some([fr(s), fr(a) - fr(s), fr(clip.dur) - fr(a)].map(|x| x as u32))
}

/// A strip's frames: 4 or 8, on the stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frames {
    f: [u32; 8],
    n: usize,
}

impl std::ops::Deref for Frames {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        &self.f[..self.n]
    }
}

/// port: duel-view.lisp STRIP's frames — K 0: 0, S, S+A, end for a DEFSTRIKE clip, else 0, 1/3, 2/3, end; K 1 and K 2 (any K > 0):
/// eight, 0, the anticipation at S/3, 2S/3 and S-2, S, S+A, mid-recovery, end for a DEFSTRIKE clip, else the clip in sevenths.
/// (The Lisp's integer ROUNDs, half to even.)
pub fn strip_frames(clip: &Clip, k: u8) -> Frames {
    let end = round_f32(60.0 * clip.dur) as u32;
    let mut f = [0u32; 8];
    let n = match (strike_sar(clip), k > 0) {
        (Some([s, a, r]), true) => {
            f = [0, round_div(s, 3), round_div(2 * s, 3), s.saturating_sub(2), s, s + a, s + a + round_div(r, 2), s + a + r];
            8
        }
        (None, true) => {
            for (j, x) in f.iter_mut().enumerate() {
                *x = round_div(j as u32 * end, 7);
            }
            8
        }
        (Some([s, a, r]), false) => {
            f[..4].copy_from_slice(&[0, s, s + a, s + a + r]);
            4
        }
        (None, false) => {
            f[..4].copy_from_slice(&[0, round_div(end, 3), round_div(2 * end, 3), end]);
            4
        }
    };
    Frames { f, n }
}

/// One body that shows a clip (CLIP-OWNERS' rows): the body, its weapon, its hidden tags.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Owner {
    pub body: &'static str,
    pub weapon: Option<&'static str>,
    pub hide: &'static [&'static str],
}

const CRACKS: [&str; 4] = ["crack-1", "crack-2", "crack-3", "crack-4"];
const IC_SHIKAI: Owner = Owner { body: "ichigo", weapon: Some("zangetsu-long"), hide: &["kessa", "mark"] };
const IC_KESSA: Owner = Owner { body: "ichigo", weapon: Some("tensa"), hide: &["shikai", "mark"] };
const KE_KATANA: Owner = Owner { body: "kenpachi", weapon: Some("ken-katana"), hide: &[] };
const KE_NOZARASHI: Owner = Owner { body: "kenpachi", weapon: Some("nozarashi"), hide: &[] };
const KE_NOMI: Owner = Owner { body: "kenpachi-nomi", weapon: Some("nozarashi"), hide: &[] };
const KE_ONI: Owner = Owner { body: "kenpachi-oni", weapon: Some("ke-broken"), hide: &["haori", "arm-wreck", CRACKS[0], CRACKS[1], CRACKS[2], CRACKS[3]] };
const KE_KATAUDE: Owner = Owner { body: "kenpachi-oni", weapon: None, hide: &["haori", CRACKS[0], CRACKS[1], CRACKS[2], CRACKS[3]] };

/// port: duel-view.lisp CLIP-OWNERS — the bodies that show clip NAME (the Yamamoto rows are the K2 build's, not in `clip_index`).
pub fn clip_owners(name: &str) -> &'static [Owner] {
    let p = |s: &str| name.starts_with(s);
    if p("ke-x-") {
        &[KE_NOMI]
    } else if name == "ke-nome" || name == "ke-n-stance" || p("ke-k-") || p("ke-s-") {
        &[KE_NOZARASHI]
    } else if p("ke-b-") || p("ke-kr-") || p("ke-zh-") {
        &[KE_ONI]
    } else if p("ke-a-") {
        &[KE_KATAUDE]
    } else if p("ke-") {
        &[KE_KATANA]
    } else if p("ic-k-") || name == "ic-c-light" || name == "ic-c-heavy" {
        &[IC_KESSA]
    } else if p("ic-") {
        &[IC_SHIKAI]
    } else {
        &[IC_SHIKAI, KE_KATANA]
    }
}

/// A camera pose: eye xyz, target xyz (`*v-cam*`).
pub type CamPose = [f32; 6];
/// SCENE's default camera.
const CAM_SCENE: CamPose = [0.0, 1.25, 5.6, 0.0, 1.0, 0.0];

/// port: duel-view.lisp STRIP's camera — both owners' rows / an 8-frame strip / a 4-frame one.
pub fn strip_cam(rows: usize, k: u8) -> CamPose {
    if rows > 1 {
        [0.0, 3.4, 6.8, 0.0, 0.7, -1.7]
    } else if k > 0 {
        [0.0, 1.2, 6.6, 0.0, 1.0, 0.0]
    } else {
        [0.0, 1.3, 5.0, 0.0, 1.0, 0.0]
    }
}

/// port: duel-view.lisp CLOSE-UP — the camera on an actor at (X Z) of body scale SCALE: full body, or HEAD and chest.
pub fn close_up_cam(x: f32, z: f32, scale: f32, head: bool) -> CamPose {
    let h = 1.8 * scale;
    if head { [x, 0.88 * h, z + 1.6, x, 0.82 * h, z] } else { [x, 0.6 * h, z + 1.9 * h, x, 0.5 * h, z] }
}

/// A posed body (DEFSTRUCT ACTOR).
struct Actor<'d> {
    owner: Owner,
    tint: bool,
    x: f32,
    z: f32,
    yaw: f32,
    anim: Anim<'d>,
    joints: [Mat4; NJ],
    /// >= 0: frozen at this frame.
    frame: i32,
    /// The left fist held on the handle (GRIP-LEFT!: a `*grip-clips*` clip's strip).
    grip: bool,
    /// A damage pose at its extreme (`dmg_sheet`).
    dmg: Option<crate::draw::hurt::Dmg>,
}

/// The most actors a command poses: a shared clip's 8-frame strip, two rows.
const ACTORS_MAX: usize = 16;

/// The viewer: the actors, the turntable, the stage switch, the label, the camera, and the draw state it borrows from the game's
/// look side (the meshes, the stage, the effects).
pub struct View<'d> {
    pub data: &'d Data,
    pub inputs: SceneInputs,
    /// `clip_index`, made once.
    pub names: Vec<&'d str>,
    actors: Vec<Actor<'d>>,
    /// `*v-yaw*` (radians, 0 = facing the camera), `*v-stage*`, `*v-label*`, `*v-cam*`, `*v-clip*`.
    yaw: f32,
    stage: bool,
    pub label: String,
    pub cam: CamPose,
    pub clip: usize,
    camera: Camera,
    env: frame::Env,
    post: frame::Post,
    stage_meshes: StageMeshes,
    stage_st: StageState,
    fl: FighterLooks<'d>,
    fx: FxState<'d>,
    cos: CosRng,
    mirror_rim: [f32; 3],
}

impl<'d> View<'d> {
    /// port: VIEW-START — STAGE-ENV, then scene 0 (`clip_lines` is its clip log).
    pub fn new(data: &'d Data, inputs: SceneInputs) -> View<'d> {
        let ids = crate::mesh::Meshes::build(data).ids;
        Self::new_with_ids(data, inputs, ids)
    }
    pub fn new_with_ids(data: &'d Data, inputs: SceneInputs, ids: crate::mesh::Ids) -> View<'d> {
        let mut env = frame::Env::default();
        env.stage_env();
        let rim = data.tables.get("mirror_rim").and_then(|v| v.as_array()).expect("tables.json mirror_rim");
        let stage_meshes = StageMeshes::from_ids(&ids.stage);
        let mut v = View {
            data,
            inputs,
            names: clip_index(data),
            actors: Vec::with_capacity(ACTORS_MAX),
            yaw: 0.0,
            stage: true,
            label: String::new(),
            cam: CAM_SCENE,
            clip: 0,
            camera: Camera::default(),
            env,
            post: frame::Post::new(data),
            stage_meshes,
            stage_st: StageState::default(),
            fl: FighterLooks::new_with_ids(data, ids),
            fx: FxState::new(data),
            cos: CosRng::default(),
            mirror_rim: [0, 1, 2].map(|i| rim[i].as_f64().expect("a float") as f32),
        };
        v.fx.paint_mesh = v.fl.ids.flake; // (PAINT FLAMES in the viewer too)
        v.scene(0);
        v
    }

    /// VIEW-START's log: `clip I NAME DUR[ S/A/R s/a/r]` per clip, the index the strip commands take.
    pub fn clip_lines(&self) -> impl Iterator<Item = String> + '_ {
        self.names.iter().enumerate().map(|(i, n)| {
            let c = &self.data.clips[*n];
            let sar = strike_sar(c).map_or(String::new(), |[s, a, r]| format!(" S/A/R {s}/{a}/{r}"));
            format!("clip {i} {} {:.3}{sar}", n.to_ascii_uppercase(), c.dur)
        })
    }

    /// MAKE-ACTOR: OWNER posed in CLIP (snapped: blend 0) at (x z yaw), at FRAME (-1 live); TINT: the mirror's P2.
    fn push(&mut self, owner: Owner, clip: &'d Clip, [x, z, yaw]: [f32; 3], frame: i32, tint: bool) {
        let mut anim = Anim::default();
        anim.play(clip, 0.0, 1.0, 0.0, true);
        // (STRIP sets the grip for a `*grip-clips*` clip, a two-handed clip as the match draws it; a scene's actors never have it)
        let grip = frame >= 0 && self.fl.kn.grip_clips.iter().any(|g| std::ptr::eq(*g, clip));
        self.actors.push(Actor { owner, tint, x, z, yaw, anim, joints: [[0.0; 16]; NJ], frame, grip, dmg: None });
    }

    /// port: duel-view.lisp SCENE — K 0, 1, 3 or 4; false for the scenes left on lisp-archive (nothing changes).
    pub fn scene(&mut self, k: i64) -> bool {
        if ![0, 1, 3, 4].contains(&k) {
            return false;
        }
        let d = self.data;
        let clip = |n: &str| &d.clips[n];
        let pi = PI as f32;
        (self.yaw, self.stage, self.cam) = (0.0, true, CAM_SCENE);
        self.actors.clear();
        match k {
            0 => {
                self.label = "BASE FORMS: ICHIGO SHIKAI / KATANA".into();
                self.push(IC_SHIKAI, clip("ic-stance"), [-1.1, 0.0, pi], -1, false);
                self.push(KE_KATANA, clip("ke-stance"), [1.1, 0.0, pi], -1, false);
            }
            1 => {
                self.label = "AWAKENED: ICHIGO KESSA / NOZARASHI".into();
                self.push(IC_KESSA, clip("ic-k-stance"), [-1.1, 0.0, pi], -1, false);
                let ke = d.clips.get("ke-n-stance").unwrap_or_else(|| clip("ke-stance"));
                self.push(KE_NOZARASHI, ke, [1.1, 0.0, pi], -1, false);
            }
            3 => {
                self.label = "MIRROR MATCH: P2 TINT + RIM".into();
                self.cam = [0.0, 1.4, 7.5, 0.0, 1.0, 0.0];
                self.push(IC_SHIKAI, clip("ic-stance"), [-2.7, 0.0, pi], -1, false);
                self.push(IC_SHIKAI, clip("ic-stance"), [-1.0, 0.0, pi], -1, true);
                self.push(KE_KATANA, clip("ke-stance"), [0.9, 0.0, pi], -1, false);
                self.push(KE_KATANA, clip("ke-stance"), [2.8, 0.0, pi], -1, true);
            }
            _ => {
                self.label = "SEIREITEI RUINS AT NIGHT".into();
                self.cam = [7.5, 2.6, 7.0, 0.0, 1.1, -0.5];
                self.push(IC_SHIKAI, clip("ic-stance"), [-2.5, 0.0, (PI / -2.0) as f32], -1, false);
                self.push(KE_KATANA, clip("ke-stance"), [2.5, 0.0, (PI / 2.0) as f32], -1, false);
            }
        }
        true
    }

    /// port: duel-view.lisp STRIP — clip I (mod the index) posed at its frames side by side (a shared clip: an Ichigo row and a
    /// Kenpachi row), seen from the side, K 2 from 33 degrees off the front. Its log line.
    pub fn strip(&mut self, i: i64, k: u8) -> String {
        let d = self.data;
        let i = i.rem_euclid(self.names.len() as i64) as usize;
        let name = self.names[i];
        let clip = &d.clips[name];
        let fr = strip_frames(clip, k);
        let sar = strike_sar(clip);
        let n = fr.len() as f32;
        let dx = if k > 0 { 1.25f32 } else { 1.7 };
        // (- (/ pi -2) 1.0 / 0.45): a double, then (f32 yaw)
        let yaw = (PI / -2.0 - if k == 2 { 1.0f32 } else { 0.45 } as f64) as f32;
        let owners = clip_owners(name);
        (self.clip, self.yaw) = (i, 0.0);
        self.actors.clear();
        for (row, o) in owners.iter().enumerate() {
            for (col, f) in fr.iter().enumerate() {
                self.push(*o, clip, [dx * (col as f32 - (n - 1.0) / 2.0), -3.4 * row as f32, yaw], *f as i32, false);
            }
        }
        use std::fmt::Write;
        self.label.clear();
        let _ = write!(self.label, "{i} {}  {:.2} S  FRAMES", name.to_ascii_uppercase(), clip.dur);
        for f in fr.iter() {
            let _ = write!(self.label, " {f}");
        }
        if let Some([s, a, r]) = sar {
            let _ = write!(self.label, "  S/A/R {s}/{a}/{r}");
        }
        self.cam = strip_cam(owners.len(), k);
        format!("view: strip {}", self.label)
    }

    /// port: duel-view.lisp PLAY-LIVE — clip I (mod the index) looping on the actors whose body owns it (blend 4).
    pub fn play_live(&mut self, i: i64) {
        let name = self.names[i.rem_euclid(self.names.len() as i64) as usize];
        let clip = &self.data.clips[name];
        let owners = clip_owners(name);
        for a in self.actors.iter_mut().filter(|a| owners.iter().any(|o| o.body == a.owner.body)) {
            a.frame = -1;
            a.anim.play(clip, 4.0, 1.0, 0.0, true);
        }
        self.label = format!("LIVE {}", name.to_ascii_uppercase());
    }

    /// DUEL_HITFEEL §7: the damage poses' sheet K (the module header), at weight 1, seen from the front (his right on the left).
    pub fn dmg_sheet(&mut self, k: i64) {
        use crate::draw::hurt::{Dmg, Height, Side, Tier};
        let pi = PI as f32;
        let flinch = &self.data.clips["sh-flinch"];
        let row = |height, side, tier| Some(Dmg { height, side, tier, hold: 1.0, t: 1.0, out: 1.0 });
        let h = [Height::High, Height::Mid, Height::Low][k.clamp(0, 2) as usize];
        let rows = if k == 3 {
            [row(Height::High, Side::Left, Tier::Heavy), None, row(Height::High, Side::Right, Tier::Heavy)]
        } else {
            [Tier::Light, Tier::Heavy, Tier::Big].map(|t| row(h, Side::Right, t))
        };
        (self.yaw, self.cam) = (0.0, [0.0, 1.2, 6.0, 0.0, 1.0, 0.0]);
        self.actors.clear();
        for (i, d) in rows.into_iter().enumerate() {
            self.push(IC_SHIKAI, flinch, [1.5 * (i as f32 - 1.0), 0.0, pi], 0, false);
            self.actors[i].dmg = d;
        }
        self.label = if k == 3 { "DAMAGE POSE: HIGH HEAVY  LEFT / NONE / RIGHT".into() } else { format!("DAMAGE POSE: {h:?} RIGHT  LIGHT / HEAVY / BIG").to_uppercase() };
    }

    /// port: duel-view.lisp CLOSE-UP on actor I (mod the actors; none: nothing).
    pub fn close_up(&mut self, i: i64, head: bool) {
        if self.actors.is_empty() {
            return;
        }
        let a = &self.actors[i.rem_euclid(self.actors.len() as i64) as usize];
        self.cam = close_up_cam(a.x, a.z, self.data.bodies[a.owner.body].scale, head);
    }

    /// Kit form I (kits.json's order) alone in its stance, dressed as the match dresses it: every fighter's model, for the model work
    /// (DEVLOG §964). The line to log: its name.
    fn form(&mut self, i: i64) -> Option<String> {
        let d = self.data;
        let forms: Vec<_> = d.kits.kits.iter().flat_map(|(c, f)| f.iter().map(move |(n, k)| (c, n, k))).filter(|(_, _, k)| d.clips.get(&k.stance).is_some()).collect();
        let (c, n, k) = forms[i.rem_euclid(forms.len() as i64) as usize];
        // (leaked: an art tool's command, a few bytes a call)
        let s = |x: &String| -> &'static str { Box::leak(x.clone().into_boxed_str()) };
        let owner = Owner { body: s(&k.body), weapon: Some(s(&k.weapon)), hide: Box::leak(k.hide.iter().map(s).collect::<Vec<_>>().into_boxed_slice()) };
        (self.yaw, self.cam) = (0.0, CAM_SCENE);
        self.actors.clear();
        self.push(owner, &d.clips[k.stance.as_str()], [0.0, 0.0, PI as f32], -1, false);
        Some(format!("form {i}: {c} {n} (body {}, weapon {}, hide {:?})", k.body, k.weapon, k.hide))
    }

    /// port: duel-view.lisp VIEW-DEBUG's ported commands (the module header). The line to log, if any: a strip's, or that the
    /// command stays on lisp-archive.
    pub fn cmd(&mut self, c: i64) -> Option<String> {
        match c {
            1_000_000.. => {
                let (i, k) = ((c - 1_000_000) / 1000, (c - 1_000_000) % 1000);
                return Some(self.strip(i, if k == 0 { 0 } else if k == 2 { 2 } else { 1 }));
            }
            900_000.. => self.play_live(c - 900_000),
            6000..=6099 => self.close_up(c - 6000, false),
            6100..=6199 => self.close_up(c - 6100, true),
            4000 => self.stage = !self.stage,
            5000..=5999 => return self.form(c - 5000),
            3000..=3999 => self.yaw = deg((c - 3000) as f32),
            2000..=2999 if self.scene(c - 2000) => {}
            8000..=8003 => self.dmg_sheet(c - 8000),
            _ => return Some(format!("view: command {c} is not in the Rust viewer (the frozen one on the branch lisp-archive has it)")),
        }
        None
    }

    /// port: duel-view.lisp VIEW-FRAME and the engine's frame around it (BEGIN-FRAME, END-FRAME) — the camera, every actor posed
    /// (a frozen frame or the clip advanced by RDT, a one-shot restarting 0.6 s after its end), the stage, the effects, the label.
    /// The viewer's fx clock never moves (FX-CLOCK-ADVANCE is the game's, not the engine's). No allocation.
    pub fn frame(&mut self, out: &mut FrameOut, rdt: f32) {
        out.begin();
        let aspect = self.inputs.width as f32 / self.inputs.height.max(1) as f32;
        let c = &self.cam;
        (self.camera.pos, self.camera.target) = ([c[0], c[1], c[2]], [c[3], c[4], c[5]]);
        self.camera.update(aspect);
        let (d, fl) = (self.data, &mut self.fl);
        let key_ease = fl.kn.key_ease;
        for a in self.actors.iter_mut() {
            if a.frame >= 0 {
                a.anim.time = a.frame as f32 / 60.0;
            } else {
                a.anim.advance(rdt);
                let cl = a.anim.clip.expect("a clip");
                if !cl.looping && a.anim.time > 0.6 + cl.dur {
                    a.anim.time = 0.0;
                }
            }
            let b = &d.bodies[a.owner.body];
            let props = fl.props.iter().find(|p| p.0 == a.owner.body).map(|p| &p.1).expect("a body's proportions");
            let pose: &[f32; POSE_N] = a.anim.eval(key_ease);
            pose_fk(pose, props, a.x, 0.0, a.z, a.yaw + self.yaw, b.scale, b.hunch, &mut a.joints);
            if let Some(dd) = a.dmg {
                let foot = crate::draw::hurt::low_foot(&a.joints);
                let p = crate::draw::hurt::dmg_pose(pose, &dd, 1.0, &fl.kn.dmg);
                pose_fk(&p, props, a.x, 0.0, a.z, a.yaw + self.yaw, b.scale, b.hunch, &mut a.joints);
                crate::draw::hurt::plant(&mut a.joints, foot);
            }
            if a.grip {
                crate::draw::fighter::grip_left(&mut a.joints, 1.0, &fl.kn.ji);
            }
            let args = BodyArgs {
                body: b,
                ids: &fl.ids.bodies[a.owner.body],
                weapon: a.owner.weapon.and_then(|w| fl.ids.weapons.get(w)).map(Vec::as_slice),
                hide: Hide { tags: &[], extra: a.owner.hide, face: fl.kn.face_hides[0] },
                tint: a.tint.then_some(fl.kn.mirror_tint),
                rim: a.tint.then_some(self.mirror_rim),
                flash: 0.0,
                alpha: 1.0,
                shadow: true,
            };
            let mut bc = BodyCtx { ids: &fl.ids, weapon_m: &fl.kn.weapon_m, weapon_r: WEAPON_R, toon_y: &mut fl.toon_y };
            draw_body(out, &mut bc, &a.joints, a.x, 0.0, a.z, &args);
        }
        let mut cx = Ctx { out: &mut *out, cam: &self.camera, cos: &mut self.cos, fx: &mut self.fx, clock: self.post.fx_clock };
        if self.stage {
            stage_draw(&mut cx, &self.stage_meshes, &mut self.stage_st, rdt);
        }
        cx.fx.update(rdt);
        fx::draw_particles(&mut cx);
        fx::rings_update(&mut cx, rdt);
        let i = self.inputs;
        let s = crate::canvas::ui_scale(i.width, i.height, i.density) as u32;
        crate::canvas::ui_text(&mut out.ui, &self.label, (10 * s) as f32, (10 * s) as f32, s, [1.0; 4], true);
        // END-FRAME: UPDATE-CAMERA, `*rp*`, SELECT-LIGHTS, FILL-FRAME-UNIFORMS
        self.camera.update(aspect);
        frame::fill_post(out, &self.env, &mut self.post, i.width, i.height, i.render_scale, i.scene_scale_cap);
        let nl = frame::select_lights(out, &self.camera);
        frame::fill_frame_uniforms(out, &self.env, &self.post, &self.camera, nl, i.pixel_lights, i.msaa);
    }
}

