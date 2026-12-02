//! port: duel/lisp/control.lisp — its pure helpers (the PRACTICE dummy's rules included: DUMMY-GUARD-LEFT, DUMMY-COUNTER-NOW-P,
//! DUMMY-CANCEL-PRESS, WAVE-ARRIVAL, PRACTICE-REISHI), CONTROLS' live bindings (`Bindings`: REBIND, RESET-BINDINGS, BIND-CODE) and
//! ONE-HAND-ON-P. Not here: the bindings' load from and save to the page (settings.rs).
use crate::cl::max_f32;
use crate::components::{Cls, State};
use crate::knobs::Knobs;
use crate::math::{f_abs, f_sqrt, fwd_x, fwd_z};

// ---------------------------------------------------------------- the PRACTICE dummy (practice.rs `step`)

/// The DUMMY option (`*dummies*`' keys, in the data's order: `dummy_label` reads its labels by this index).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dummy {
    Stand,
    GuardAll,
    GuardHit,
    Cpu,
}

impl Dummy {
    pub const ALL: [Dummy; 4] = [Dummy::Stand, Dummy::GuardAll, Dummy::GuardHit, Dummy::Cpu];
    /// `*dummies*`' key (the data's spelling).
    pub fn key(self) -> &'static str {
        ["stand", "guard-all", "guard-hit", "cpu"][self as usize]
    }
}

// port: control.lisp DUMMY-GUARD-LEFT
pub fn dummy_guard_left(k: &Knobs, dummy: Dummy, state: State, left: i64) -> i64 {
    match dummy {
        Dummy::GuardAll => 999,
        Dummy::GuardHit if matches!(state, State::Stun | State::Air | State::Down | State::Wakeup | State::GuardHit) => k.dummy_guard_hold,
        Dummy::GuardHit => 0.max(left - 1),
        _ => 0,
    }
}

// port: control.lisp DUMMY-COUNTER-NOW-P
pub fn dummy_counter_now_p(k: &Knobs, state: State, sf: i64, stun: i64, glock: bool) -> bool {
    match state {
        State::Stun | State::GuardHit => 1 + sf >= stun && !(state == State::GuardHit && glock),
        State::Wakeup => 1 + sf >= k.reaction_frames.get("wakeup", 0), // ((getf … :wakeup): the data has it)
        _ => false,
    }
}

/// A press DUMMY-CANCEL-PRESS answers with (:J / :SP).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    J,
    Sp,
}

/// One of DUMMY-STARTS' entries: (PRESS CLASS D-MIN D-MAX LEN HF).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start {
    pub press: Press,
    pub cls: Option<Cls>,
    pub dmin: i64,
    pub dmax: i64,
    pub len: i64,
    pub hf: i64,
}

/// DUMMY-CANCEL-PRESS's CANCELS-P: does a move of class C cancel his of class P-CLS (the dummy's move starts later: :att-t 0 :def-t 1)?
pub fn dummy_cancels_p(p_cls: Option<Cls>, c: Option<Cls>) -> bool {
    p_cls.is_some()
        && c.is_some()
        && crate::core::core_verdict(p_cls.map(Into::into), c.map(Into::into), false, Some(0), Some(1)) == crate::core::Verdict::Cancel
}

/// DUMMY-CANCEL-PRESS's first test: the dummy's own window (OWN-CLS, OWN-LEFT frames) already covers his hit HIT-IN frames away.
pub fn dummy_covered_p(hit_in: i64, p_cls: Option<Cls>, own_cls: Option<Cls>, own_left: i64) -> bool {
    dummy_cancels_p(p_cls, own_cls) && hit_in < own_left
}

// port: control.lisp DUMMY-CANCEL-PRESS (HIT-IN NIL = None; STARTS in DUMMY-STARTS' order)
#[allow(clippy::too_many_arguments)]
pub fn dummy_cancel_press(k: &Knobs, hit_in: Option<i64>, gap: i64, p_cls: Option<Cls>, own_cls: Option<Cls>, own_left: i64, starts: &[Start]) -> Option<Press> {
    let cancels_p = |c: Option<Cls>| dummy_cancels_p(p_cls, c);
    let hit_in = hit_in?;
    if dummy_covered_p(hit_in, p_cls, own_cls, own_left) {
        return None;
    }
    let (mut best, mut best_turn) = (None, true);
    for o in starts {
        let r = hit_in - o.dmin; // its frame (from its start) at his hit, pressed now
        let dbl = o.hf - gap + 1; // the least R whose own hit lands inside his window
        let turn = matches!(o.cls, Some(Cls::As | Cls::Sa));
        if cancels_p(o.cls)
            && 0 <= r
            && r < o.len
            && (r <= k.dummy_cancel_lead || r == dbl || o.dmin >= o.dmax)
            && (best.is_none() || (best_turn && !turn))
        {
            (best, best_turn) = (Some(o.press), turn);
        }
    }
    best
}

// port: control.lisp UP-FLICK-HOHO-P
pub fn up_flick_hoho_p(state: State, step_branch: bool, perfect: bool) -> bool {
    (state == State::Move && !step_branch) || perfect
}

// port: control.lisp RV-BUTTONS → (hold, tap)
pub fn rv_buttons(down: bool, hold: bool, tap: bool) -> (bool, bool) {
    (down && hold, down || tap)
}

// port: control.lisp WAVE-ARRIVAL (LEFT default most-positive-fixnum: i64::MAX) — (ceiling single single): an f32 divide
#[allow(clippy::too_many_arguments)]
pub fn wave_arrival(dx: f32, dz: f32, yaw: f32, step: f32, hw: f32, hl: f32, tr: f32, left: i64) -> Option<i64> {
    let (fx, fz) = (fwd_x(yaw), fwd_z(yaw));
    let lx = f_abs(dx * -fz + dz * fx);
    let lz = dx * fx + dz * fz;
    let ex = max_f32(0.0, lx - hw);
    if !(ex <= tr && step > 0.0) {
        return None;
    }
    let k = ((lz - hl - f_sqrt(tr * tr - ex * ex)) / step).ceil() as i64;
    (k >= 1 && k <= left).then_some(k)
}

// port: control.lisp PRACTICE-REISHI — both fixnums (*practice-hp* holds integers), so an integer CEILING
pub fn practice_reishi(reishi_max: i64, pct: i64) -> i64 {
    1.max(-crate::cl::floor_div(-(reishi_max * pct), 100))
}

// port: control.lisp KONPAKU-STEP
pub fn konpaku_step(k: i64, dir: i64, kmax: i64) -> i64 {
    1 + crate::cl::modulo(k - 1 + dir, kmax)
}

// port: control.lisp KONPAKU-AT-STAKE
pub fn konpaku_at_stake(kn: &Knobs, konpaku: i64, count: i64) -> i64 {
    crate::rules::kikon_result(kn, konpaku, count, false).1
}

/// port: control.lisp ONE-HAND-ON-P — is a VS CPU / PRACTICE match one-handed, for ONE-HAND MODE option CHOICE (0 AUTO, 1 ON, 2 OFF), a
/// touch-first device (COARSE) and a PORTRAIT window?
pub fn one_hand_on_p(choice: u8, coarse: bool, portrait: bool) -> bool {
    (coarse || portrait) && match choice {
        0 => coarse && portrait,
        1 => true,
        _ => false,
    }
}

/// `*bind-actions*`' count: the CONTROLS rows (up down left right quick step mod awaken).
pub const BIND_N: usize = 8;

/// A device of a binding (REBIND's DEVICE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dev {
    Key,
    Pad,
}

/// port: control.lisp `*bind-pair*` — both players' live CONTROLS bindings: per side and `*bind-actions*` row, the place of its key in
/// `*bind-keys*` and of its pad button in `*bind-pads*` (each action's first one-name input of that device; the other inputs of the
/// default plists, Player 1's second awaken button and the touch inputs, are not CONTROLS' and stay as they are). `sc` is each key's
/// SDL scancode (`*scancodes*`) and `pb` each pad button's platform.c index (PAD-BUTTON), what the vpad reads; `extra` the row's other
/// one-name pad input of the default plists, which CONTROLS never touches (both players' awaken `(:pad :back)`; 255: none). Plain
/// data: the page saves it as BIND-CODEs (settings.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bindings {
    pub key: [[u8; BIND_N]; 2],
    pub pad: [[u8; BIND_N]; 2],
    pub sc: [[u16; BIND_N]; 2],
    pub pb: [[u8; BIND_N]; 2],
    pub extra: [[u8; BIND_N]; 2],
}

fn names<'a>(d: &'a duel_data::Data, k: &str) -> Vec<&'a str> {
    d.tuning[k].as_array().unwrap_or_else(|| panic!("tuning {k}")).iter().map(|v| v.as_str().expect("a name")).collect()
}

/// port: platform.lisp `*scancodes*` — the SDL scancode of key NAME.
pub fn scancode(d: &duel_data::Data, name: &str) -> u16 {
    d.tuning["*SCANCODES*"][name].as_u64().unwrap_or_else(|| panic!("*scancodes*: no {name}")) as u16
}

impl Bindings {
    /// port: control.lisp `*p1-default-bindings*` / `*p2-default-bindings*`' CONTROLS inputs (each row's first :key / :pad name).
    pub fn defaults(d: &duel_data::Data) -> Bindings {
        let (keys, pads, acts) = (names(d, "*BIND-KEYS*"), names(d, "*BIND-PADS*"), names(d, "*BIND-ACTIONS*"));
        assert_eq!(acts.len(), BIND_N, "*bind-actions*");
        let mut b = Bindings { key: [[0; BIND_N]; 2], pad: [[0; BIND_N]; 2], sc: [[0; BIND_N]; 2], pb: [[0; BIND_N]; 2], extra: [[255; BIND_N]; 2] };
        for side in 0..2 {
            let pl = d.tuning[if side == 0 { "*P1-DEFAULT-BINDINGS*" } else { "*P2-DEFAULT-BINDINGS*" }].as_array().expect("bindings");
            for (i, a) in acts.iter().enumerate() {
                let ins = pl.chunks(2).find(|kv| kv[0].as_str() == Some(a)).and_then(|kv| kv[1].as_array()).expect("a bound action");
                let first = |dev: &str| {
                    ins.iter().filter_map(|x| x.as_array()).find(|x| x.len() == 2 && x[0].as_str() == Some(dev)).and_then(|x| x[1].as_str())
                };
                let (k, p) = (first("key").expect("a key"), first("pad").expect("a pad button"));
                b.key[side][i] = keys.iter().position(|x| *x == k).expect("a CONTROLS key") as u8;
                b.pad[side][i] = pads.iter().position(|x| *x == p).expect("a CONTROLS pad button") as u8;
                b.sc[side][i] = scancode(d, k);
                b.pb[side][i] = crate::pads::button(p);
                // (VPAD-READ!'s INPUTS-DOWN-P: every input ORed; a chord would need all its names, and the defaults have none)
                let pads: Vec<&str> = ins.iter().filter_map(|x| x.as_array()).filter(|x| x[0].as_str() == Some("pad")).map(|x| {
                    assert_eq!(x.len(), 2, "a pad chord in the default bindings");
                    x[1].as_str().expect("a pad button")
                }).collect();
                assert!(pads.len() <= 2, "more than one extra pad input");
                if let Some(e) = pads.get(1) {
                    b.extra[side][i] = crate::pads::button(e);
                }
            }
        }
        b
    }

    /// port: control.lisp REBIND — SIDE's row I on DEV becomes the name at place N (of `*bind-keys*` / `*bind-pads*`). A row already
    /// on it takes row I's old one (a swap): on the keyboard over both players' rows, on a pad over this player's. True when it changed.
    pub fn rebind(&mut self, d: &duel_data::Data, side: usize, i: usize, dev: Dev, n: u8) -> bool {
        let tab = |b: &mut Bindings| if dev == Dev::Key { b.key } else { b.pad };
        let old = tab(self)[side][i];
        if old == n {
            return false;
        }
        let sides: &[usize] = if dev == Dev::Key { &[0, 1] } else { std::slice::from_ref(&side) };
        for &s in sides {
            for a in 0..BIND_N {
                if tab(self)[s][a] == n && !(s == side && a == i) {
                    self.set(d, s, a, dev, old);
                }
            }
        }
        self.set(d, side, i, dev, n);
        true
    }

    fn set(&mut self, d: &duel_data::Data, side: usize, i: usize, dev: Dev, n: u8) {
        match dev {
            Dev::Key => {
                self.key[side][i] = n;
                self.sc[side][i] = scancode(d, d.tuning["*BIND-KEYS*"][n as usize].as_str().expect("a key"));
            }
            Dev::Pad => {
                self.pad[side][i] = n;
                self.pb[side][i] = crate::pads::button(d.tuning["*BIND-PADS*"][n as usize].as_str().expect("a pad button"));
            }
        }
    }

    /// port: control.lisp BIND-CODE — what the page saves for SIDE's row I on DEV: 0 = the default, else 1 + the name's place.
    pub fn code(&self, dflt: &Bindings, side: usize, i: usize, dev: Dev) -> i64 {
        let (n, d0) = match dev {
            Dev::Key => (self.key[side][i], dflt.key[side][i]),
            Dev::Pad => (self.pad[side][i], dflt.pad[side][i]),
        };
        if n == d0 { 0 } else { 1 + n as i64 }
    }
}
