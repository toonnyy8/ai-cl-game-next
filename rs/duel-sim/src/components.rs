//! port: duel/lisp/components.lisp (+ engine/lisp/ecs.lisp TRANSFORM, duel/lisp/ichigo.lisp ICS): every slot of each
//! DEFCOMPONENT the sim reads, same order, snake case. Fixnums are i64, single-floats f32, T / NIL slots bool, keyword slots
//! enums whose `Display` is the Lisp name (upper case, no colon). `model` / `blade` are looks (M3); `brain` is
//! `Fighter.brain` (cpu::Brain, M2).
use crate::ecs::Entity;
use crate::knobs::Knobs;
use crate::vpad::Vpad;
use std::fmt;

macro_rules! kw_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident = $s:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($v),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),*];
            pub fn name(self) -> &'static str { match self { $($name::$v => $s),* } }
            /// The variant named S (any case, no colon), e.g. a data string "kenpachi" or a trace's ":KENPACHI" minus the colon.
            pub fn from_name(s: &str) -> Option<$name> { Self::ALL.iter().copied().find(|v| v.name().eq_ignore_ascii_case(s)) }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(self.name()) }
        }
    };
}

kw_enum!(State { Idle = "IDLE", Guard = "GUARD", GuardHit = "GUARD-HIT", Step = "STEP", Run = "RUN", Hoho = "HOHO", Move = "MOVE",
    Stun = "STUN", Air = "AIR", Down = "DOWN", Wakeup = "WAKEUP", Cine = "CINE", Intro = "INTRO", Win = "WIN", Lose = "LOSE" });
kw_enum!(
    /// FIGHTER-PHASE: a move's pre-strike phase, the run's, or the stun's reaction kind (also a hitwin's REACT).
    Phase { Hold = "HOLD", Aura = "AURA", Dash = "DASH", Follow = "FOLLOW", Main = "MAIN", Run = "RUN", Brake = "BRAKE", Roll = "ROLL",
    Bind = "BIND", Flinch = "FLINCH", Stagger = "STAGGER", Knockback = "KNOCKBACK", Launch = "LAUNCH", Knockdown = "KNOCKDOWN",
    GuardBreak = "GUARD-BREAK", Crumple = "CRUMPLE", Clash = "CLASH",
    // (a value of BREAKER-NEXT-PHASE / KIKON-RUSH-NEXT-PHASE, never stored)
    Strike = "STRIKE" });
kw_enum!(Cls { Na = "NA", Ns = "NS", As = "AS", Sa = "SA" });

impl From<duel_data::MoveClass> for Cls {
    fn from(c: duel_data::MoveClass) -> Cls {
        use duel_data::MoveClass as M;
        match c {
            M::Na => Cls::Na,
            M::Ns => Cls::Ns,
            M::As => Cls::As,
            M::Sa => Cls::Sa,
        }
    }
}

impl From<Cls> for duel_data::MoveClass {
    fn from(c: Cls) -> duel_data::MoveClass {
        use duel_data::MoveClass as M;
        match c {
            Cls::Na => M::Na,
            Cls::Ns => M::Ns,
            Cls::As => M::As,
            Cls::Sa => M::Sa,
        }
    }
}
kw_enum!(Form { Base = "BASE", Nozarashi = "NOZARASHI", Bankai = "BANKAI", Bankai2 = "BANKAI-2", Kessa = "KESSA",
    BankaiBind = "BANKAI-BIND", Blaze = "BLAZE", Zero = "ZERO", Jilliel = "JILLIEL", Shin = "SHIN" });
kw_enum!(Character { Yamamoto = "YAMAMOTO", Kenpachi = "KENPACHI", Rukia = "RUKIA", Ichigo = "ICHIGO", Senjumaru = "SENJUMARU",
    Lille = "LILLE", Barro = "BARRO", Hisagi = "HISAGI" });
kw_enum!(HazardKind { Fx = "FX", IcHit = "IC-HIT", Line = "LINE", Wave = "WAVE", YaTower = "YA-TOWER", YaCol = "YA-COL", YaRing = "YA-RING",
    YaDome = "YA-DOME", YaFall = "YA-FALL", RuMark = "RU-MARK", RuCircle = "RU-CIRCLE", RuPillar = "RU-PILLAR", RuFan = "RU-FAN" });
kw_enum!(Contact { Hit = "HIT", Block = "BLOCK" });
kw_enum!(
    /// `*difficulty*`, a brain's difficulty (*DIFFICULTIES*).
    Difficulty { Easy = "EASY", Normal = "NORMAL", Hard = "HARD" });
kw_enum!(
    /// FIGHTER-QUEUED: the latch.
    Queued { Q = "Q", F = "F", Ns = "NS", Sa = "SA", Sw = "SW", SwNs = "SW-NS", Sp = "SP", Sig = "SIG" });
kw_enum!(Burst { White = "WHITE", Blue = "BLUE", Orange = "ORANGE" });
kw_enum!(
    /// *VPAD-ACTIONS* in order (the index is the vpad button).
    Button { Mod = "MOD", Quick = "QUICK", Flash = "FLASH", Sig = "SIG", Guard = "GUARD", Breaker = "BREAKER", Kikon = "KIKON",
    Step = "STEP", Awaken = "AWAKEN" });
kw_enum!(Flow { Title = "TITLE", Mode = "MODE", Settings = "SETTINGS", Controls = "CONTROLS", Select = "SELECT", Intro = "INTRO",
    Battle = "BATTLE", Finish = "FINISH", Results = "RESULTS" });

/// A Lisp list of at most N items, held inline (no heap: the 0 B / step rule, M2_NOTES §9): a runtime hit window's volumes and flags,
/// a clone's queues, a clone list. Derefs to its items. `push` / `insert` past N panic, never truncate (a lost item would be a
/// silent divergence); `T::default()` only fills the unused slots.
#[derive(Clone, Copy)]
pub struct Few<T: Copy + Default, const N: usize> {
    a: [T; N],
    n: u8,
}
impl<T: Copy + Default, const N: usize> Few<T, N> {
    pub fn new() -> Self {
        Few { a: [T::default(); N], n: 0 }
    }
    pub fn push(&mut self, x: T) {
        assert!((self.n as usize) < N, "more than {N} items in a fixed list");
        self.a[self.n as usize] = x;
        self.n += 1;
    }
    pub fn insert(&mut self, i: usize, x: T) {
        self.push(x);
        self[i..].rotate_right(1);
    }
    pub fn remove(&mut self, i: usize) -> T {
        let x = self[i];
        self[i..].rotate_left(1);
        self.n -= 1;
        x
    }
    pub fn clear(&mut self) {
        self.n = 0;
    }
    /// Keeps the items F accepts, in order.
    pub fn retain(&mut self, mut f: impl FnMut(&T) -> bool) {
        let mut k = 0;
        for i in 0..self.n as usize {
            if f(&self.a[i]) {
                self.a[k] = self.a[i];
                k += 1;
            }
        }
        self.n = k as u8;
    }
}
impl<T: Copy + Default, const N: usize> Default for Few<T, N> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T: Copy + Default, const N: usize> std::ops::Deref for Few<T, N> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.a[..self.n as usize]
    }
}
impl<T: Copy + Default, const N: usize> std::ops::DerefMut for Few<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.a[..self.n as usize]
    }
}
impl<T: Copy + Default, const N: usize> IntoIterator for Few<T, N> {
    type Item = T;
    type IntoIter = std::iter::Take<std::array::IntoIter<T, N>>;
    fn into_iter(self) -> Self::IntoIter {
        self.a.into_iter().take(self.n as usize)
    }
}
impl<T: Copy + Default, const N: usize> FromIterator<T> for Few<T, N> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let mut f = Self::new();
        it.into_iter().for_each(|x| f.push(x));
        f
    }
}
impl<T: Copy + Default + PartialEq, const N: usize> PartialEq for Few<T, N> {
    fn eq(&self, o: &Self) -> bool {
        **self == **o
    }
}
impl<T: Copy + Default + fmt::Debug, const N: usize> fmt::Debug for Few<T, N> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        (**self).fmt(f)
    }
}

/// An index into `Data.moves` (printed `#m::NAME`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MoveId(pub u16);

/// FIGHTER-KIT: the kit of a character and form (printed `#k::CHARACTER/:FORM`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitId {
    pub character: Character,
    pub form: Form,
}

/// FIGHTER-SP-HELD (CORE-HOLD-STEP): the SP button held since this NS / AS segment started (`Held`, T), let go (`No`, NIL), or, on the
/// phone's thumb pad where the SP is a tap fired on its lift, waiting for a new touch in the SP zone (`Rearm`, :REARM).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpHeld {
    No,
    Rearm,
    Held,
}

/// A symbol slot printed as it is (a hook / look function name `ICHIGO-CLONE-HZ`, or a keyword with its colon `:CRACK`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sym(pub &'static str);

/// A Lisp string slot (FIGHTER-CALLOUT): printed with quotes, spaces as `_`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Str(pub &'static str);

/// A slot that holds either a fixnum or a single-float (a runtime hitwin's GUARD: 22 or 4.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    I(i64),
    F(f32),
}

/// port: engine/lisp/ecs.lisp TRANSFORM.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transform {
    pub pos: [f32; 3],
    pub yaw: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Motion {
    pub vel: [f32; 3],
    pub kb: [f32; 3],
    pub kb_left: i64,
    pub grounded: bool,
}

impl Default for Motion {
    fn default() -> Self {
        Motion {
            vel: [0.0; 3],
            kb: [0.0; 3],
            kb_left: 0,
            grounded: true,
        }
    }
}

/// FIGHTER-KIKON-UNDO (combat.lisp APPLY-HIT): (def react stun sx sz kb wave react stun).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KikonUndo {
    pub def: Entity,
    pub react: Phase,
    pub stun: i64,
    pub sx: f32,
    pub sz: f32,
    pub kb: f32,
    pub wave: bool,
    pub kreact: Option<Phase>,
    pub kstun: i64,
}

#[derive(Debug, PartialEq)]
pub struct Fighter {
    pub side: i64,
    pub opp: Entity,
    pub character: Option<Character>,
    pub form: Form,
    pub kit: Option<KitId>,
    pub state: State,
    pub sf: i64,
    pub phase: Option<Phase>,
    pub mv: Option<MoveId>,
    pub button: Option<Button>,
    pub hold: i64,
    pub follow: bool,
    pub armor_left: i64,
    pub kikon_n: i64,
    pub cd: [i64; 7],
    pub hits: i64,
    pub contact: Option<Contact>,
    pub hz_hit: bool,
    pub queued: Option<Queued>,
    pub chained: bool,
    pub land_sf: i64,
    pub dmg_bonus: i64,
    pub crush: bool,
    pub stun: i64,
    pub glock: bool,
    pub freeze: i64,
    pub lock: i64,
    pub freeze_next: i64,
    pub lock_next: i64,
    pub hoho_lock: i64,
    pub hoho_from: Option<MoveId>,
    pub hoho_cls: Option<Cls>,
    pub hoho_presses: i64,
    pub hoho_mult: f32,
    pub hoho_left: i64,
    pub hoho_hold: bool,
    pub guard_t: i64,
    pub state_t: i64,
    pub ward_until: i64,
    pub stored: i64,
    pub charge: i64,
    pub perfect: bool,
    pub end_chase: bool,
    pub gc_left: i64,
    pub guard_exit: i64,
    pub cls: Option<Cls>,
    pub cls_t: i64,
    pub dead_mv: Option<MoveId>,
    pub dead_t: i64,
    pub pre: i64,
    pub presses: i64,
    pub ptr: i64,
    pub sp_ptr: i64,
    pub tmp: i64,
    pub csa: Option<MoveId>,
    pub sw: i64,
    pub as_done: bool,
    pub sp_held: SpHeld,
    pub bk_out: bool,
    pub charge_mult: f32,
    pub sp_paid: f32,
    pub sp_cost: f32,
    pub sp_back: bool,
    pub sp_gain_t: i64,
    pub xch: i64,
    pub xch_done: bool,
    pub clash_t: i64,
    pub clash_n: i64,
    pub lv_cap: i64,
    pub lv_got: bool,
    pub kikon_lock: i64,
    pub kikon_undo: Option<KikonUndo>,
    pub burst: Option<Burst>,
    pub chain: i64,
    pub invuln: i64,
    pub ox: f32,
    pub oz: f32,
    pub dist: f32,
    pub run_yaw: f32,
    pub combo_hits: i64,
    pub combo_launches: i64,
    pub combo_air: i64,
    pub combo_from: i64,
    pub combo_dmg: i64,
    pub callout: Option<Str>,
    pub callout_t: i64,
    /// Not a slot: the BRAIN component (M2; not in the B line, in A). Boxed: a brain is 6.5 kB and the CPU takes it out of its fighter
    /// for each step (a move of the pointer, not of the brain; made at a fighter's spawn, restored in place by `clone_from`).
    pub brain: Option<Box<crate::cpu::Brain>>,
}

/// `clone_from` (a rollout's restore) reuses the brain's heap (`Brain::clone_from`); every other slot is `Copy` (`..*src` checks it).
impl Clone for Fighter {
    fn clone(&self) -> Fighter {
        Fighter { brain: self.brain.clone(), ..*self }
    }
    fn clone_from(&mut self, src: &Fighter) {
        let mut brain = self.brain.take();
        brain.clone_from(&src.brain);
        *self = Fighter { brain, ..*src };
    }
}

impl Fighter {
    /// The BRAIN component's presence (a CPU seat).
    pub fn has_brain(&self) -> bool {
        self.brain.is_some()
    }
}

impl Default for Fighter {
    fn default() -> Self {
        Fighter {
            side: 0,
            opp: Entity::NIL,
            character: None,
            form: Form::Base,
            kit: None,
            state: State::Idle,
            sf: 0,
            phase: None,
            mv: None,
            button: None,
            hold: 0,
            follow: false,
            armor_left: 0,
            kikon_n: 2,
            cd: [0; 7],
            hits: 0,
            contact: None,
            hz_hit: false,
            queued: None,
            chained: false,
            land_sf: -1,
            dmg_bonus: 0,
            crush: false,
            stun: 0,
            glock: false,
            freeze: 0,
            lock: 0,
            freeze_next: 0,
            lock_next: 0,
            hoho_lock: 0,
            hoho_from: None,
            hoho_cls: None,
            hoho_presses: 0,
            hoho_mult: 1.0,
            hoho_left: 0,
            hoho_hold: false,
            guard_t: 0,
            state_t: -1,
            ward_until: 0,
            stored: 0,
            charge: 0,
            perfect: false,
            end_chase: false,
            gc_left: 0,
            guard_exit: 0,
            cls: None,
            cls_t: 0,
            dead_mv: None,
            dead_t: -1,
            pre: 0,
            presses: 0,
            ptr: 1,
            sp_ptr: 1,
            tmp: 0,
            csa: None,
            sw: 0,
            as_done: false,
            sp_held: SpHeld::No,
            bk_out: false,
            charge_mult: 1.0,
            sp_paid: 0.0,
            sp_cost: 0.0,
            sp_back: false,
            sp_gain_t: -1,
            xch: -1,
            xch_done: false,
            clash_t: -1,
            clash_n: 0,
            lv_cap: 99,
            lv_got: false,
            kikon_lock: 0,
            kikon_undo: None,
            burst: None,
            chain: 0,
            invuln: 0,
            ox: 0.0,
            oz: 0.0,
            dist: 0.0,
            run_yaw: 0.0,
            combo_hits: 0,
            combo_launches: 0,
            combo_air: 0,
            combo_from: 0,
            combo_dmg: 0,
            callout: None,
            callout_t: 0,
            brain: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gauges {
    /// A fixnum slot, but a trial's `E set … GAUGES-REISHI 300.0` stores a single-float in it (B prints its bits, H `r300.0`), and
    /// the arithmetic on it is then CL's generic one: `Num` (cl.rs).
    pub reishi: crate::cl::Num,
    pub reishi_max: i64,
    pub konpaku: i64,
    pub fs: f32,
    pub fs_idle: i64,
    pub burst: Option<Burst>,
    pub burst_t: i64,
    pub burn: f32,
    pub awake_regen: i64,
    pub awake_t: i64,
    pub gg: f32,
    pub gg_idle: i64,
    pub guardless: bool,
    pub awaken: f32,
    pub awakened: bool,
    pub aw_full: bool,
    pub sub: f32,
    pub sub_s: f32,
    pub drive: f32,
    pub evolution: bool,
    pub meter: f32,
    pub meter_idle: i64,
    pub form_left: i64,
    pub burn_step: i64,
    pub taken_melee: i64,
    pub taken_ranged: i64,
    pub stun: f32,
    pub stun_idle: i64,
    pub dealt: i64,
    pub kikons: i64,
    pub perfects: i64,
    pub best_combo: i64,
    pub grey: i64,
    pub evo_t: i64,
}

impl Gauges {
    /// MAKE-GAUGES with its defaults (the maxima are knobs read at construction, as the Lisp's slot initforms).
    pub fn new(k: &Knobs) -> Gauges {
        Gauges {
            reishi: crate::cl::Num::I(k.reishi_max),
            reishi_max: k.reishi_max,
            konpaku: k.konpaku_max,
            fs: k.fs_max,
            fs_idle: 0,
            burst: None,
            burst_t: 0,
            burn: 0.0,
            awake_regen: 0,
            awake_t: 0,
            gg: k.gg_max,
            gg_idle: 0,
            guardless: false,
            awaken: 0.0,
            awakened: false,
            aw_full: false,
            sub: 0.0,
            sub_s: 0.0,
            drive: 0.0,
            evolution: false,
            meter: 0.0,
            meter_idle: 0,
            form_left: 0,
            burn_step: 0,
            taken_melee: 0,
            taken_ranged: 0,
            stun: 0.0,
            stun_idle: 0,
            dealt: 0,
            kikons: 0,
            perfects: 0,
            best_combo: 0,
            grey: 0,
            evo_t: -1,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Pilot {
    pub vpad: Vpad,
    pub cam_relative: bool,
}

/// `clone_from` reuses the vpad's Vecs (`Vpad::clone_from`).
impl Clone for Pilot {
    fn clone(&self) -> Pilot {
        Pilot { vpad: self.vpad.clone(), cam_relative: self.cam_relative }
    }
    fn clone_from(&mut self, src: &Pilot) {
        self.vpad.clone_from(&src.vpad);
        self.cam_relative = src.cam_relative;
    }
}

/// A hazard's runtime HITWIN (kit.lisp, slot order): built by the sim, so GUARD may be a float. Its fixed lists hold 2 volumes and 4
/// flags: the data's 549 moves have windows of at most 1 volume and 2 flags, ECHO-HITWIN (the only data copy) adjoins :BLADE, so <= 3;
/// the waves' windows hold 0 volumes and 1 flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitWin {
    pub from: i64,
    pub to: i64,
    pub dmg: i64,
    pub vols: Few<[f32; 6], 2>,
    pub react: Phase,
    pub kb: f32,
    pub hs: i64,
    pub chip: Option<f32>,
    pub stun: Option<i64>,
    pub guard: Option<Num>,
    pub seg: Option<Sym>,
    pub min: Option<f32>,
    pub steal: Option<i64>,
    pub flags: Few<Sym, 4>,
}

/// HAZARD-DATA. Seen in the gate: NIL, Ichigo's clone `#ICC{…}` (shared by the clone and its strikes: `Match.iccs[index]`), his
/// afterimage's `#ICE{…}`, a strike's keyword (`:ECHO`, `:RENZAN`), a look's integer (KAGE-RENZAN's cut number), DELAY-HIT's list.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum HzData {
    #[default]
    Nil,
    Icc(usize),
    Ice { mv: MoveId, sf: i64, end: i64 },
    Kw(Sym),
    Int(i64),
    /// DELAY-HIT's `(def dmg n react stun sx sz kb mv red)`.
    DelayHit { def: Entity, dmg: i64, n: i64, react: Phase, stun: i64, sx: f32, sz: f32, kb: f32, mv: MoveId, red: bool },
    /// Yamamoto's fire's plist (yama.lisp YAMA-FIRE, YAMA-WAVE-FIRE, YAMA-TOWER-FIRE).
    Ya(YaData),
    /// Rukia's Shikai hazards (DUEL_RUKIA_CORE §11.2 / §11.3): active-hit duration, fan spread, frost flag.
    Ru(RuData),
}

/// Rukia's hazard parameters (hot frames after delay, fan spread / extra length, frost slow flag).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuData {
    pub hot: i64,
    pub spread: f32,
    pub frost: i64,
}

/// port: yama.lisp — his fire's data plist, one shape per spawner, its keys in the Lisp's order (the B line prints them so).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum YaData {
    /// YAMA-FIRE's `(:hot :x :heat :mark :garb . data)`: the topple's DATA `(:level :tower-garb)` in FALL.
    Fire { hot: i64, x: f32, heat: f32, mark: Option<i64>, garb: i64, fall: Option<(i64, i64)> },
    /// YAMA-WAVE-FIRE's `(:hot :x :heat :track :mark)`.
    Wave { hot: i64, x: f32, heat: f32, track: Option<f32>, mark: Option<i64> },
    /// YAMA-TOWER-FIRE's `(:level :garb :h)` (the hitless :ya-tower: no :hot, :x, :heat or :mark).
    Tower { level: i64, garb: i64, h: f32 },
    /// YAMA-SHATTER-FIRE's look `(:level :garb)` (the spent tower's, its heap's size).
    Heap { level: i64, garb: i64 },
}

impl YaData {
    /// `(getf data :hot 0)`.
    pub fn hot(&self) -> i64 {
        match *self {
            YaData::Fire { hot, .. } | YaData::Wave { hot, .. } => hot,
            YaData::Tower { .. } | YaData::Heap { .. } => 0,
        }
    }
    /// `(or (getf data :x) 1.0)`.
    pub fn x(&self) -> f32 {
        match *self {
            YaData::Fire { x, .. } | YaData::Wave { x, .. } => x,
            YaData::Tower { .. } | YaData::Heap { .. } => 1.0,
        }
    }
    /// `(getf data :heat 0f0)`.
    pub fn heat(&self) -> f32 {
        match *self {
            YaData::Fire { heat, .. } | YaData::Wave { heat, .. } => heat,
            YaData::Tower { .. } | YaData::Heap { .. } => 0.0,
        }
    }
    /// `(setf (getf data :heat) v)` where the data has a :heat (the key keeps its place); nothing for a tower or a heap.
    pub fn set_heat(&mut self, v: f32) {
        match self {
            YaData::Fire { heat, .. } | YaData::Wave { heat, .. } => *heat = v,
            YaData::Tower { .. } | YaData::Heap { .. } => {}
        }
    }
    /// `(getf data :mark)`.
    pub fn mark(&self) -> Option<i64> {
        match *self {
            YaData::Fire { mark, .. } | YaData::Wave { mark, .. } => mark,
            YaData::Tower { .. } | YaData::Heap { .. } => None,
        }
    }
    /// `(getf data :track)`.
    pub fn track(&self) -> Option<f32> {
        match *self {
            YaData::Wave { track, .. } => track,
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hazard {
    pub kind: Option<HazardKind>,
    pub owner: Entity,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub px: f32,
    pub pz: f32,
    pub yaw: f32,
    pub speed: f32,
    pub size: f32,
    pub age: i64,
    pub life: i64,
    pub delay: i64,
    pub hits_left: i64,
    pub rehit: i64,
    pub hw: Option<HitWin>,
    pub src: bool,
    pub hook: Option<Sym>,
    /// HOOK's functions, resolved when the hazard spawned (None: no hook; an unknown one panics at the spawn).
    pub hz: Option<crate::kit::HzRef>,
    pub data: HzData,
    pub sp: bool,
    pub sp_mv: Option<MoveId>,
    pub cls: Option<Cls>,
    pub sp_paid: f32,
    pub sp_scale: f32,
    pub sp_src: i64,
    pub look: Option<Sym>,
}

impl Default for Hazard {
    fn default() -> Self {
        Hazard {
            kind: None,
            owner: Entity::NIL,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            px: 0.0,
            pz: 0.0,
            yaw: 0.0,
            speed: 0.0,
            size: 0.0,
            age: 0,
            life: 0,
            delay: 0,
            hits_left: 1,
            rehit: 0,
            hw: None,
            src: false,
            hook: None,
            hz: None,
            data: HzData::Nil,
            sp: false,
            sp_mv: None,
            cls: None,
            sp_paid: 0.0,
            sp_scale: 1.0,
            sp_src: -1,
            look: None,
        }
    }
}

/// port: duel/lisp/ichigo.lisp ICS (Ichigo's state; attached on first use by ICHIGO-TICK: ichigo/hooks.rs `ic`).
#[derive(Clone, Debug, PartialEq)]
pub struct Ics {
    pub dashed: bool,
    pub o_live: bool,
    pub seen: Option<MoveId>,
    pub seen_main: bool,
    pub rseen: i64,
    pub hist: [f32; 48],
    pub hist_i: i64,
    /// model-rim's colour saved by PARRY-WATCH (a look, a RIM-VEC of 3 floats): NIL, or a mirror match P2's `*mirror-rim*`. Kept
    /// after the restore (the Lisp leaves the slot), so B prints it.
    pub rim: Option<[f32; 3]>,
    pub rim_saved: bool,
    pub parry_sf: i64,
    pub bs_key: i64,
    pub bs_at: i64,
    pub o_at: i64,
    pub o_n: i64,
    pub acc_mv: Option<MoveId>,
    pub acc_sf: i64,
    pub acc_hit: Option<Contact>,
    pub acc_kikons: i64,
}

impl Default for Ics {
    fn default() -> Self {
        Ics {
            dashed: false,
            o_live: false,
            seen: None,
            seen_main: false,
            rseen: -1,
            hist: [0.0; 48],
            hist_i: 0,
            rim: None,
            rim_saved: false,
            parry_sf: -1,
            bs_key: -1,
            bs_at: -1,
            o_at: -9999,
            o_n: 0,
            acc_mv: None,
            acc_sf: 0,
            acc_hit: None,
            acc_kikons: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Few;

    /// `Few` as the Lisp list it stands for: PUSH at the front (`insert(0)`), POP (`remove(0)`), REMOVE-IF-NOT (`retain`), order kept;
    /// one item past its capacity panics.
    #[test]
    fn few_list_ops() {
        let mut f: Few<i64, 3> = [1, 2].into_iter().collect();
        f.insert(0, 0);
        assert_eq!(*f, [0, 1, 2]);
        assert_eq!(f.remove(0), 0);
        f.retain(|&x| x != 1);
        assert_eq!((*f).to_vec(), [2]);
        assert_eq!(f.into_iter().collect::<Vec<_>>(), [2]);
        let full = std::panic::catch_unwind(|| {
            let mut g: Few<i64, 1> = Few::new();
            g.push(1);
            g.push(2);
        });
        assert!(full.is_err());
    }
}
