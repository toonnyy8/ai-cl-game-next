//! port: duel/lisp/hisagi-stills.lisp — Hisagi's debug stills and probes, the sim half: HISAGI-ART-DEBUG (83901 the look consing lines,
//! 83902 the tip check's scene, 83903 / 83904 the 餘電 scene), HISAGI-STRIP (the clip strips 83910-83964, 83500-83549, 83560-83589) and
//! HS-STRIP-POSE, HISAGI-LOOK-DEBUG (the Shikai's model sheet 83980-83985) and HISAGI-BANKAI-LOOK (the Bankai's, 83986-83994). The
//! cinematics' stills (83965-83978, 83995-83998: HISAGI-CINE-DEBUG) are cine_stills.rs's. What the commands pose and draw (the probes'
//! HS-POSE / HISAGI-DRAW calls, the still cinematics' cards and shots) is duel-look's (draw/hisagi/probe.rs, cine/hisagi_stills.rs).
//! The tables are tuning.json's (`*hs-strips*` …), read when a command runs (debug only).
use super::debug::awaken_now;
use super::state::{hs, Sickle};
use crate::cine::{abort_cine, start_cine, CineName};
use crate::components::{Character, Contact, Form, Phase, State};
use crate::cpu::Search;
use crate::debug::{brain_off, ensure_battle, force_form, full_gauges, place};
use crate::ecs::Entity;
use crate::look::LookEvent;
use crate::state::Match;
use duel_data::tuning::Value;
use duel_data::Data;

/// The strip tables (`*hs-strip-tab*`'s values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    /// `*hs-strips*` (83910+k, the Shikai).
    #[default]
    S,
    /// `*hs-bk-strips*` (83500+k).
    Bk,
    /// `*hs-r2-strips*` (83560+k, the core ranged mode).
    R2,
    /// `*hs-kb-strips*` (83580+k, the core bind).
    Kb,
}

impl Tab {
    fn key(self) -> &'static str {
        match self {
            Tab::S => "*HS-STRIPS*",
            Tab::Bk => "*HS-BK-STRIPS*",
            Tab::R2 => "*HS-R2-STRIPS*",
            Tab::Kb => "*HS-KB-STRIPS*",
        }
    }
}

/// hisagi-stills.lisp's defvars: `*hs-strip-tab*`, `*hs-strip-k*`, `*hs-strip-fv*` (frame, view), `*hs-look-k*`, `*hs-bk-look-k*`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stills {
    pub tab: Tab,
    pub k: usize,
    pub fv: [usize; 2],
    pub look_k: usize,
    pub bk_look_k: usize,
}

/// A strip slot: (clip move dist [sickle [form]]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub clip: &'static str,
    pub mv: Option<&'static str>,
    pub dist: f32,
    pub sickle: Option<&'static str>,
    pub form: Option<&'static str>,
}

/// The rows of table TAB.
fn rows(d: &'static Data, tab: Tab) -> &'static [Value] {
    d.tuning.get(tab.key()).and_then(|v| v.as_array()).unwrap_or_else(|| panic!("tuning: {}", tab.key()))
}

/// The slot S's selection names (`(nth *hs-strip-k* *hs-strip-tab*)`).
pub fn slot(d: &'static Data, s: &Stills) -> Slot {
    let r = rows(d, s.tab)[s.k].as_array().expect("a strip row");
    let name = |i: usize| r.get(i).and_then(|v| v.as_str());
    Slot { clip: name(0).expect("a clip"), mv: name(1), dist: r[2].as_f64().expect("a distance") as f32, sickle: name(3), form: name(4) }
}

/// CL ROUND of N / D (D > 0): to the nearest integer, a tie to the even one.
fn round_ratio(n: i64, d: i64) -> i64 {
    let (q, r) = (n.div_euclid(d), n.rem_euclid(d));
    if 2 * r > d || (2 * r == d && q % 2 != 0) { q + 1 } else { q }
}

/// port: HS-STRIP-FRAMES — a clip's eight strip frames: a strike's 0, S/3, 2S/3, S-2, S, S+A, mid-recovery, end; else eight even steps
/// (a loop's over 7/8 of it).
pub fn strip_frames(c: &duel_data::clips::Clip) -> [i64; 8] {
    let end = crate::cl::round_f32(60.0 * c.dur);
    match (c.marks.get("s"), c.marks.get("a")) {
        (Some(&s), Some(&a)) => {
            let (s, a) = (crate::cl::round_f32(60.0 * s), crate::cl::round_f32(60.0 * a));
            [0, round_ratio(s, 3), round_ratio(2 * s, 3), 0.max(s - 2), s, a, a + round_ratio(end - a, 2), end]
        }
        // (round (* k (* 7/8 end)) 7) = (round (* k end) 8)
        _ => std::array::from_fn(|k| if c.looping { round_ratio(k as i64 * end, 8) } else { round_ratio(k as i64 * end, 7) }),
    }
}

/// The commands of hisagi-stills.lisp this module runs (narrower than HISAGI-DEBUG's 83000-83999: they win).
pub fn claims(c: i64) -> bool {
    matches!(c, 83901..=83904 | 83910..=83964 | 83500..=83549 | 83560..=83589 | 83980..=83994)
}

/// The command C (`claims`).
pub fn stills_debug(m: &mut Match, s: &mut Search, c: i64) {
    match c {
        83902 => tip_check(m, s),
        83903 | 83904 => zan_scene(m, s, c),
        83901..=83904 => look_cons_check(m),
        83980..=83985 => look_scene(m, s, (c - 83980) as usize),
        83986..=83994 => bankai_look(m, s, c - 83986),
        _ => strip(m, s, c),
    }
}

/// The battle the art commands set: P1 Hisagi, P2 an idle Kenpachi (ENSURE-BATTLE, P2's brain off).
fn battle(m: &mut Match, s: &mut Search) {
    ensure_battle(m, s, Character::Hisagi, Character::Kenpachi, false);
    let p2 = m.p2;
    brain_off(m, p2, true);
}

/// port: HISAGI-LOOK-CONS-CHECK, HISAGI-LOOK-CONS-2A, HISAGI-LOOK-CONS-4A (83901): their HS-POSE / HISAGI-DRAW calls on P1 (the look
/// half: `LookEvent::KitProbe`), the writes that stay (`kin` NIL, the charge 0), and the five `duel hisagi look consing` lines. The
/// bytes are the port's: its calls allocate nothing, so every count is 0 (as debug 2704's line; the frozen image's are 0 too).
fn look_cons_check(m: &mut Match) {
    let p1 = m.p1;
    m.look(LookEvent::KitProbe { who: Character::Hisagi, code: 83901 });
    // ponytail: the look half reads the live HSS as the command leaves it, so a `kin` T / a charge before the command reads NIL / 0
    // there (the Lisp's measuring calls saw them until its kn / S1 rows); only probe-hs sends 83901, on the title (an Ichigo P1:
    // nothing drawn)
    if m.ents.alive(p1) {
        // (the restore's `(hss-kin st) nil`; the S1 charge row's `(hss-charge st) 0 (hss-kstr st) nil`, never restored)
        let st = hs(m, p1);
        (st.kin, st.charge, st.kstr) = (false, 0, false);
    }
    for l in CONS_LINES {
        m.log.push(l.to_string()); // log-msg
    }
}

/// 83901's lines, every count the port's 0 bytes.
const CONS_LINES: [&str; 5] = [
    "duel hisagi look consing kin (10 calls, B): burst 0, glints 0, Bankai glints 0",
    "duel hisagi look consing 2b (10 calls, B): KAGIYOSE 0, KAGIYOSE-GIRI 0, its cut 0, JUJI 0, MATOI's wrap 0, SHIME 0, TSURI 0, SAN 0, \
     the 絞 stance 0",
    "duel hisagi look consing (10 calls, B): stance 0, out 0, NAGI 0, NOKO 0, A1's wheel 0, TSUI 0, sky 0, J3K 0, windmill 0, J1 grip 0, \
     J3 0, KARI-OTOSHI 0, S1's charge x1.4: windmill 0, NAGI 0, TSUI 0; SHIBARI 0, KUBIKAKE 0, Bankai 0, bind 0; the Bankai's clips: J3 0, \
     SOKUDA 0, KUBIKAKE 0, SAHARAI 0, SP1 0, SP2 0, KOSA 0, SAHARAI's recovery 0; the route links (A2): HOSOKU 0, its bundle 0, spread K2 0, \
     K3 0, SOKUDA's L 0, SOKUSEN 0, SOKUBEN 0, SOKUTEI 0; the bind's MAKIGIRI 0, SHIBORI 0, SP1 0, KOSHU 0, KOJO's heave 0, its reap 0, \
     KAIBAKU's haul 0, its throw-off 0, stance 0, UNWIND 0; the core (§26): NA1 0, the bind's stance 0, the lightning's 0; 刈 (§27.5): \
     stance 0, TAN-GARI 0, REN-GARI 0, SEN-GARI 0, KO-GARI 0, KARI-AGE 0, CHIKUDEN 0, HODEN 0, ZANDEN 0, its fade 0; 縛雷 (§27.6): \
     CHIKUDEN's front 0, HODEN's charge 0, NS3a's wrap 0; TSUMUJI (§27.10): its flight 0, the spin and cuts 0, the return 0",
    "duel hisagi look consing 2a (10 calls, B): 聚 stance 0, UCHI 0, gathered SA 0, OGI 0, ISSEI 0, RANSA 0 / 0 / 0, TATAKI 0, AS2a 0, \
     JIBASHIRI 0, MAKI 0, KAKE 0, J3 0, J4 0, gathered J2 0, gathered J3 0",
    "duel hisagi look consing 4a (10 calls, B): J2's windup 0, its X 0, J3's slither 0, its rear 0, J4's whirl 0, its fling 0, \
     J5's twist 0, its bore 0",
];

/// port: HISAGI-TIP-CHECK (83902), the sim half: P1 Hisagi awakened 3 m from an idle Kenpachi; the measurement (each move's hit
/// frames posed and drawn, the `duel hisagi tip` lines) is the look half's (`LookEvent::KitProbe`, between HS-AWAKEN-NOW!'s TO-IDLE
/// and the restore's); every sim write it makes is undone but the restore's: the charge 0, the form :bankai (a raw SETF), unbound, no
/// contact, TO-IDLE.
fn tip_check(m: &mut Match, s: &mut Search) {
    battle(m, s);
    place(m, 3.0);
    let p1 = m.p1;
    super::hooks::reset(m, p1);
    awaken_now(m, p1);
    m.look(LookEvent::KitProbe { who: Character::Hisagi, code: 83902 });
    let st = hs(m, p1);
    (st.charge, st.kstr, st.bound) = (0, false, false);
    let f = m.fighter.get_mut(p1).expect("P1");
    (f.form, f.contact) = (Form::Bankai, None);
    crate::fighter::to_idle(m, p1, 0.0);
}

/// port: HISAGI-ZAN-SCENE (83903 / 83904): P1 Hisagi in his Shikai 2.5 m from an idle Kenpachi, 餘電 on him at `*hs-zan-frames*` /
/// 50 frames.
fn zan_scene(m: &mut Match, s: &mut Search, c: i64) {
    abort_cine(m);
    battle(m, s);
    let p1 = m.p1;
    hs(m, p1).bound = false;
    force_form(m, p1, Form::Base);
    super::hooks::reset(m, p1);
    place(m, 2.5);
    let p2 = m.p2;
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
    hs(m, p1).zan = if c == 83903 { m.knobs.hs_zan_frames } else { 50 };
}

/// port: HISAGI-STRIP — 83910+k / 83500+k / 83560+k / 83580+k pick strip slot k of `*hs-strips*` / `*hs-bk-strips*` / `*hs-r2-strips*` /
/// `*hs-kb-strips*`; 83940 + 3 i + v shows its frame i from view v (0 his right side, 1 the front, 33 deg to his left: HS-STRIP-CINE,
/// held; 2 the match camera, the sim frozen); 83964 lets go.
fn strip(m: &mut Match, s: &mut Search, c: i64) {
    let d = m.data;
    let pick = |m: &mut Match, tab: Tab, k: i64| {
        let n = rows(d, tab).len() as i64;
        (m.hs_stills.tab, m.hs_stills.k) = (tab, k.min(n - 1) as usize);
    };
    match c {
        83560..=83579 => pick(m, Tab::R2, c - 83560),
        83580..=83589 => pick(m, Tab::Kb, c - 83580),
        83500..=83549 => pick(m, Tab::Bk, c - 83500), // ((< c 83600): only this range reaches it)
        83910..=83939 => pick(m, Tab::S, c - 83910), // ((< c 83940))
        83964 => {
            abort_cine(m);
            m.cine_hold = false;
            m.time.hitstop = 0;
        }
        _ => {
            let (i, v) = ((c - 83940) / 3, (c - 83940) % 3);
            m.hs_stills.fv = [i.min(7) as usize, v as usize];
            abort_cine(m);
            m.cine_hold = false;
            battle(m, s);
            let (p1, p2) = (m.p1, m.p2);
            hs(m, p1).bound = false;
            force_form(m, p1, Form::Base);
            let sl = slot(d, &m.hs_stills);
            place(m, sl.dist);
            full_gauges(m, p1, None);
            full_gauges(m, p2, None);
            if let Some(form) = sl.form {
                super::hooks::reset(m, p1);
                awaken_now(m, p1);
                if form == "bind" {
                    super::bankai::bind_start(m, p1);
                }
                if form == "bind" || form == "unwind" {
                    crate::gauges::set_form(m, p1, Form::BankaiBind);
                }
            }
            if v < 2 {
                m.cine_hold = true;
                start_cine(m, CineName::Hisagi(super::cine::HsCine::StripStill), p1, p2, None);
            } else {
                strip_pose(m, p1, p2);
                m.time.hitstop(100000.0);
            }
        }
    }
}

/// port: HS-STRIP-POSE — A in the strip slot's move at its frame (the sim state the draw hook reads: the sickle in hand, out 4 m ahead,
/// hooked in V, or SHIBARI's contact), the weapon (the sealed sword for the intro's first 70 frames), the clip there (no blend).
pub fn strip_pose(m: &mut Match, a: Entity, v: Entity) {
    let sl = slot(m.data, &m.hs_stills);
    let c = m.data.clips.get(sl.clip).unwrap_or_else(|| panic!("no clip {}", sl.clip));
    let fr = strip_frames(c)[m.hs_stills.fv[0]];
    hs(m, a).state = Sickle::In;
    let id = sl.mv.map(|n| crate::fighter::id_of(m, crate::kit::find_move(m.data, n).unwrap_or_else(|| panic!("no move {n}"))));
    let f = m.fighter.get_mut(a).expect("A");
    f.contact = None;
    if let Some(id) = id {
        (f.state, f.mv, f.phase, f.sf) = (State::Move, Some(id), Some(Phase::Main), fr);
    }
    match sl.sickle {
        Some("out") => {
            let (p, yaw) = (crate::fighter::pos_of(m, a), crate::fighter::yaw_of(m, a));
            let (x, z) = super::chain::anchor_point(&m.knobs, p[0], p[2], yaw, 4.0);
            super::chain::set_anchor(m, a, x, z);
            hs(m, a).state = Sickle::Out;
        }
        Some("hooked") => {
            let q = crate::fighter::pos_of(m, v);
            super::chain::set_anchor(m, a, q[0], q[2]);
            hs(m, a).state = Sickle::Out;
        }
        Some("wrapped") => m.fighter.get_mut(a).unwrap().contact = Some(Contact::Hit),
        _ => {}
    }
    let weapon = if sl.clip == "hs-s-intro" && fr < 70 { "hs-sealed" } else { "kazeshini" };
    m.look(LookEvent::Weapon { e: a, weapon }); // look: (setf (model-weapon (model a)) …)
    crate::fighter::play_clip_with(m, a, sl.clip, 0.0, 1.0, fr as f32 / 60.0, true); // look: play-clip :blend 0, anim-blend 0
}

/// port: HISAGI-LOOK-SCENE (83980+k): P1 Hisagi 8 m from an idle Kenpachi, the model sheet's shot K (HS-LOOK-CINE, played).
fn look_scene(m: &mut Match, s: &mut Search, k: usize) {
    let n = m.data.tuning.get("*HS-LOOK-SHOTS*").and_then(|v| v.as_array()).map_or(1, |r| r.len());
    m.cine_hold = false;
    m.hs_stills.look_k = k.min(n - 1);
    ensure_battle(m, s, Character::Hisagi, Character::Kenpachi, false);
    place(m, 8.0);
    start_cine(m, CineName::Hisagi(super::cine::HsCine::LookStill), m.p1, m.p2, None);
}

/// port: HISAGI-BANKAI-LOOK (83986+k): P1 Hisagi awakened, P2's CPU off; k 0-5 the Bankai sheet's shot k 8 m from Kenpachi
/// (HS-BK-LOOK-CINE), 6 / 7 the ranged mode 2 / 6 m from him in the match, 8 a bind 2 m from him.
fn bankai_look(m: &mut Match, s: &mut Search, k: i64) {
    m.cine_hold = false;
    abort_cine(m);
    battle(m, s);
    place(m, match k {
        6 | 8 => 2.0,
        7 => 6.0,
        _ => 8.0,
    });
    let (p1, p2) = (m.p1, m.p2);
    super::hooks::reset(m, p1);
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
    awaken_now(m, p1);
    if k < 6 {
        m.hs_stills.bk_look_k = k as usize;
        start_cine(m, CineName::Hisagi(super::cine::HsCine::BkLookStill), p1, p2, None);
    } else if k == 8 {
        super::bankai::bind_start(m, p1);
        crate::gauges::set_form(m, p1, Form::BankaiBind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_ratio_is_cl_round() {
        // (round 5 2) 2, (round 7 2) 4, (round -5 2) -2, (round 10 3) 3, (round 11 3) 4
        assert_eq!([round_ratio(5, 2), round_ratio(7, 2), round_ratio(-5, 2), round_ratio(10, 3), round_ratio(11, 3)], [2, 4, -2, 3, 4]);
    }
}
