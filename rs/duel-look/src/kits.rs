//! The look registry (M4a-R4; BEVY_PORT §4): the one place a kit's look symbol (a defkit's `:hooks` look keys, its meter's `:label`,
//! its `:aura` function, its cinematics) is bound to a function, and the kits' look knobs and per-side state. The generic look modules
//! (draw/fighter.rs, hud/webhud.rs, canvas.rs, fx/feedback.rs, cine/mod.rs) call a kit only through `LookHooks` and
//! `cine_at` / `cine_during`; adding a kit's looks is its module and its rows here (tests/kits.rs holds the generic modules to that).
//!
//! port: duel/lisp/kit.lisp KIT-HOOK for the look keys. The symbols resolve once, at load (`LookTable::new`), per (character, form)
//! as the sim's `KitTable`: a symbol of `LOOKS` fills its field; any other symbol fails the load.
use crate::draw::fighter::{AuraWorld, Knobs, Sides};
use crate::draw::{barro, hisagi, ichigo, ken, rukia, yama};
use crate::fx::Ctx;
use crate::mesh::Ids;
use crate::rig::{Mat4, NJ};
use crate::scene::{Model, Scene};
use duel_data::{Data, Kit, Move};
use duel_sim::cine::CineName;
use duel_sim::components::{Character, Fighter, Form, KitId};
use duel_sim::ecs::Entity;
use duel_sim::state::Match;

// ---------------------------------------------------------------- the hook points' signatures (the arguments each site passes)

/// The screen shake a draw hook may add to: (`*cam-shake*`, `*shake-mult*`).
pub type Shake<'a> = (&'a mut [f32; 8], f32);
/// What a `:draw` hook reads and writes besides the frame: E's posed model (mutable: TSUMUJI drops the blade's trail before
/// DRAW-FIGHTER pushes it), the opponent's joints as they stand (`(model-joints (model o))`: P2's are last frame's while P1 is drawn),
/// the kits' state and knobs, the mesh ids and `*toon-body*`'s feet lane (a hook's DRAW-WEAPON).
pub struct DrawIn<'a, 'd> {
    pub md: &'a mut Model<'d>,
    pub ojm: Option<&'a [Mat4; NJ]>,
    pub ks: &'a mut KitState<'d>,
    pub kn: &'a Knobs<'d>,
    pub ids: &'a Ids,
    pub toon_y: f32,
    /// `*cine-time-scale*` (a cinematic's slow motion: YAMA-LEAN-DRAW's velocity seconds).
    pub cine_ts: f32,
    /// `*aura-off*` (a cinematic's actor drawn without his aura).
    pub aura_off: Option<Entity>,
    /// `*grade-cut*`: the composite's one-frame screen split (天地灰尽's).
    pub grade_cut: &'a mut [f32; 5],
    /// The window's size (WINDOW-WIDTH / -HEIGHT: WORLD-TO-SCREEN's).
    pub win: [u32; 2],
}
/// `:draw` (draw.lisp DRAW-FIGHTER, after the body): (e rdt), with the frame's context, the sides and `DrawIn`.
/// `:gush` (PAINT FLAKES, after the body is drawn): the blades gushing paint flakes this frame (a charge), or None; its body then sheds
/// none (the user, 2026-12-21, Ichigo's Getsuga charge).
pub type GushFn = fn(&Match, Entity, &Model, &KitState, &Knobs, &Data) -> Option<crate::draw::flakes::Gush>;
pub type DrawFn = fn(&mut Ctx, Shake, &Match, Entity, &Sides, &mut DrawIn, &Data, f32);
/// `:pose` (DRAW-FIGHTER, right after the FK): (e m), the sides (the drawn places), the FK origin `*pose-at*` (x y z yaw), the fx clock
/// and the frame's seconds.
pub type PoseFn = fn(&Match, Entity, &Sides, &mut Model, &mut KitState, &Knobs, [f32; 4], f32, f32);
/// `:hit-fx` (FEEDBACK-SYSTEM's :hit, after the spark): the event's (att def x y z hitstop counter-p dmg kind).
pub type HitFxFn = fn(&mut Scene, &Match, Entity, Entity, f32, f32, f32, i64, bool, i64, &str);
/// `:armored-fx` (FEEDBACK-SYSTEM's :armored, in the spark's place): (def x y z).
pub type ArmoredFxFn = fn(&mut Scene, &Match, Entity, f32, f32, f32);
/// `:planted` (draw.lisp PLANTED-AT): (e f mv) -> (ahead right) or none; the kits' knobs (its table).
pub type PlantedFn = fn(&Match, &KitKnobs, Entity, &Fighter, Option<&Move>) -> Option<(f32, f32)>;
/// `:victim-look` (draw.lisp VICTIM-LOOK, the opponent's kit): (att e) -> a tint and a flash, each or none; the kits' state and knobs.
pub type VictimLookFn = fn(&Match, &KitState, &KitKnobs, Entity, Entity) -> (Option<[f32; 3]>, Option<f32>);
/// `victim-draw` (the opponent's kit, after the body is drawn): (att e samples joints) what the attacker left on him (PAINT FLAKES on).
pub type VictimDrawFn = fn(&mut Ctx, &Match, Entity, Entity, &[Vec<[f32; 9]>], &[crate::rig::Mat4; crate::rig::NJ]);
/// `:body-alpha` (DRAW-FIGHTER's body): (e) -> the body's alpha.
pub type BodyAlphaFn = fn(&Match, Entity) -> f32;
/// `:charge` (DRAW-FIGHTER, a non-stance hold): (e rdt), in place of the fire charge.
pub type ChargeFn = fn(&mut Ctx, &Match, Entity, f32);
/// `:deck` (onehand.lisp HUD-STICK, P1's form): (e cx cy d), into the UI rects.
pub type DeckFn = fn(&mut Vec<f32>, &Match, Entity, f32, f32, f32);
/// `:hud-tag` (webhud.lisp WEBHUD-TAG): (e) -> the plate's status tag.
pub type HudTagFn = fn(&Match, Entity) -> &'static str;
/// The meter's `:label` (WEBHUD-TAG): (g kit) -> the tag; every label reads the kit at most.
pub type MeterLabelFn = fn(&Kit) -> &str;
/// A hazard's `:look` function (hazards.lisp HAZARD-DRAW's funcall): (hazard rdt), with the frame's context, the posed-body access, the
/// match and the drawn place of a fighter; Some: a look path not ported.
pub type HzLookFn = fn(&mut Ctx, &mut crate::fx::hazard::HzBodies, &Match, &duel_sim::components::Hazard, &dyn Fn(Entity) -> [f32; 3], f32);
/// A kit's `:aura` function (vfx.lisp VFX-AURA's funcall): (x y z h dt k), K the presence before VFX-AURA's cap.
pub type AuraFn = fn(&mut Ctx, &mut AuraWorld, f32, f32, f32, f32, f32, f32);

/// A look symbol's function, by its hook point.
#[derive(Clone, Copy)]
pub enum Look {
    Draw(DrawFn),
    Pose(PoseFn),
    HitFx(HitFxFn),
    ArmoredFx(ArmoredFxFn),
    Planted(PlantedFn),
    VictimLook(VictimLookFn),
    VictimDraw(VictimDrawFn),
    BodyAlpha(BodyAlphaFn),
    Charge(ChargeFn),
    Deck(DeckFn),
    HudTag(HudTagFn),
    MeterLabel(MeterLabelFn),
    Aura(AuraFn),
    HzLook(HzLookFn),
    Gush(GushFn),
}

/// The data's look symbols and their functions (the registry). A kit's rows sit together; a new kit adds its rows.
pub static LOOKS: &[(&str, Look)] = &[
    // Kenpachi (ken-look.lisp, ken.lisp, ken-meter.lisp)
    ("KEN-DRAW", Look::Draw(ken_draw)),
    ("KEN-BK-HIT-FX", Look::HitFx(ken::bk_hit_fx)),
    ("KEN-HUD-LABEL", Look::MeterLabel(ken::hud_label)),
    ("KEN-CHIGIRI-LOOK", Look::HzLook(ken::hz_chigiri)),
    ("KEN-TATEGOTO-LOOK", Look::HzLook(ken::hz_tategoto)),
    ("KEN-TATEGOTO-WAVE", Look::HzLook(ken::hz_tategoto_wave)),
    // Ichigo (ichigo-look.lisp, ichigo.lisp)
    ("ICHIGO-DRAW", Look::Draw(ichigo_draw)),
    ("ICHIGO-CLOAK-POSE", Look::Pose(ichigo_pose)),
    ("ICHIGO-GUSH", Look::Gush(ichigo::getsuga_gush)),
    ("ICHIGO-HUD-TAG", Look::HudTag(ichigo::hud_tag)),
    ("ICHIGO-HUD-LABEL", Look::MeterLabel(ichigo::hud_label)),
    ("ICHIGO-DECK", Look::Deck(ichigo::deck)),
    ("ICHIGO-AURA-BASE", Look::Aura(ichigo_aura_base)),
    ("ICHIGO-AURA-KESSA", Look::Aura(ichigo_aura_kessa)),
    ("ICHIGO-GETSUGA-LOOK", Look::HzLook(ichigo::hz_getsuga)),
    ("ICHIGO-JUJI-LOOK", Look::HzLook(ichigo::hz_juji)),
    ("ICHIGO-FORM-LOOK", Look::HzLook(ichigo::hz_form)),
    ("ICHIGO-KX-LOOK", Look::HzLook(ichigo::hz_kx)),
    ("ICHIGO-BURST-LOOK", Look::HzLook(ichigo::hz_burst)),
    ("ICHIGO-ZANZO-LOOK", Look::HzLook(ichigo::hz_zanzo)),
    ("ICHIGO-RENZAN-LOOK", Look::HzLook(ichigo::hz_renzan)),
    ("ICHIGO-CLONE-LOOK", Look::HzLook(ichigo::hz_clone)),
    ("ICHIGO-ECHO-LOOK", Look::HzLook(ichigo::hz_echo)),
    ("ICHIGO-FLARE-LOOK", Look::HzLook(ichigo::hz_flare)),
    // Hisagi (hisagi-draw.lisp)
    ("HISAGI-DRAW", Look::Draw(hisagi::hisagi_draw)),
    ("HS-POSE", Look::Pose(hs_pose)),
    ("HS-TIP-FX", Look::HitFx(hisagi::hs_tip_fx)),
    // Hisagi's HUD bits (hisagi-draw.lisp; his draw and pose: draw/hisagi/)
    ("HS-HUD-TAG", Look::HudTag(crate::hud::hisagi::hud_tag)),
    ("HS-BK-HUD-TAG", Look::HudTag(crate::hud::hisagi::bk_hud_tag)),
    ("HS-HUD-LABEL", Look::MeterLabel(crate::hud::hisagi::hud_label)),
    ("HS-DECK", Look::Deck(crate::hud::hisagi::deck)),
    // Yamamoto (yama-art.lisp, yama-look.lisp)
    ("YAMA-DRAW", Look::Draw(yama::yama_draw)),
    ("YAMA-POSE", Look::Pose(yama_pose)),
    ("YAMA-GUSH", Look::Gush(yama::fire_trail)),
    ("YAMA-PLANTED", Look::Planted(yama_planted)),
    ("YAMA-ARMORED-FX", Look::ArmoredFx(yama::yama_armored_fx)),
    ("YAMA-VICTIM-LOOK", Look::VictimLook(yama_victim_look)),
    ("YAMA-SPIRAL-LOOK", Look::HzLook(yama::hz_spiral)),
    ("YAMA-LANCE-LOOK", Look::HzLook(yama::hz_lance)),
    ("YAMA-COLUMN-LOOK", Look::HzLook(yama::hz_column)),
    ("YAMA-TORNADO-LOOK", Look::HzLook(yama::hz_tornado)),
    ("YAMA-RING-LOOK", Look::HzLook(yama::hz_ring)),
    ("YAMA-DOME-LOOK", Look::HzLook(yama::hz_dome)),
    ("YAMA-ENNETSU-LOOK", Look::HzLook(yama::hz_ennetsu)),
    ("YAMA-HANDS-LOOK", Look::HzLook(yama::hz_hands)),
    ("YAMA-SWARM-LOOK", Look::HzLook(yama::hz_swarm)),
    ("YAMA-TOWER-LOOK", Look::HzLook(yama::hz_tower)),
    ("YAMA-TOPPLE-LOOK", Look::HzLook(yama::hz_topple)),
    ("YAMA-SHATTER-LOOK", Look::HzLook(yama::hz_shatter)),
    ("YAMA-AS3B-LOOK", Look::HzLook(yama::hz_as3b)),
    ("YAMA-PILE-LOOK", Look::HzLook(yama::hz_pile)),
    ("YAMA-NADE-LOOK", Look::HzLook(yama::hz_nade)),
    // Yamamoto's HUD bits (yama.lisp)
    ("YAMA-HUD-LABEL", Look::MeterLabel(crate::hud::yama::hud_label)),
    ("YAMA-BK-TAG", Look::HudTag(crate::hud::yama::bk_tag)),
    // Rukia (DUEL_RUKIA_CORE batch 2: Shikai hazard looks; RU-DRAW: Sode no Shirayuki's ribbon, DEVLOG §909)
    ("RU-DRAW", Look::Draw(ru_draw)),
    ("RU-RIME", Look::VictimDraw(rukia::rime)),
    ("RU-FROST-TAG", Look::HudTag(crate::hud::rukia::frost_tag)),
    ("RU-HUD-LABEL", Look::MeterLabel(crate::hud::rukia::hud_label)),
    ("RU-BYAKURAI-LOOK", Look::HzLook(rukia::hz_byakurai)),
    ("RU-SOKATSUI-LOOK", Look::HzLook(rukia::hz_sokatsui)),
    ("RU-RIKUJO-LOOK", Look::HzLook(rukia::hz_rikujo)),
    ("RU-TSUKISHIRO-LOOK", Look::HzLook(rukia::hz_tsukishiro)),
    ("RU-PILLAR-LOOK", Look::HzLook(rukia::hz_pillar)),
    ("RU-HAKUREN-LOOK", Look::HzLook(rukia::hz_hakuren)),
    // Lille (DUEL_LILLE_CORE §12: Diagramm's shots)
    ("BR-DRAW", Look::Draw(br_draw)),
    ("BR-KICK-POSE", Look::Pose(br_pose)),
    ("BR-HUD-TAG", Look::HudTag(crate::hud::barro::hud_tag)),
    ("BR-CHARGE", Look::Charge(|_, _, _, _| {})), // (the snipe's charge needs his joints: BR-DRAW draws it)
];

/// A look symbol's function.
pub fn look(sym: &str) -> Option<Look> {
    LOOKS.iter().find(|(s, _)| *s == sym).map(|&(_, l)| l)
}

/// A hazard's `:look` function by its symbol (the data's case, compared without allocating).
pub fn hz_look(sym: &str) -> Option<HzLookFn> {
    LOOKS.iter().find_map(|&(s, l)| match l {
        Look::HzLook(f) if s.eq_ignore_ascii_case(sym) => Some(f),
        _ => None,
    })
}

// ---------------------------------------------------------------- one kit's table

/// A look hook point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Draw,
    Pose,
    HitFx,
    ArmoredFx,
    Planted,
    VictimLook,
    VictimDraw,
    BodyAlpha,
    Charge,
    Deck,
    HudTag,
    MeterLabel,
    Gush,
}

/// The `:hooks` keys that are looks (the sim never calls them).
const HOOK_KEYS: [(&str, Key); 12] = [
    ("draw", Key::Draw),
    ("pose", Key::Pose),
    ("hit-fx", Key::HitFx),
    ("armored-fx", Key::ArmoredFx),
    ("planted", Key::Planted),
    ("victim-look", Key::VictimLook),
    ("victim-draw", Key::VictimDraw),
    ("body-alpha", Key::BodyAlpha),
    ("charge", Key::Charge),
    ("deck", Key::Deck),
    ("hud-tag", Key::HudTag),
    ("gush", Key::Gush),
];

/// One kit's look hooks. `None` is the generic rule (KIT-HOOK's NIL).
#[derive(Clone, Copy, Default)]
pub struct LookHooks {
    pub draw: Option<DrawFn>,
    pub pose: Option<PoseFn>,
    pub hit_fx: Option<HitFxFn>,
    pub armored_fx: Option<ArmoredFxFn>,
    pub planted: Option<PlantedFn>,
    pub victim_look: Option<VictimLookFn>,
    pub victim_draw: Option<VictimDrawFn>,
    pub body_alpha: Option<BodyAlphaFn>,
    pub charge: Option<ChargeFn>,
    pub deck: Option<DeckFn>,
    pub hud_tag: Option<HudTagFn>,
    /// The label of the kit's meter as WEBHUD-TAG reads it: its own, else its base form's.
    pub meter_label: Option<MeterLabelFn>,
    /// The kit's `:aura` function (a keyword kind, `oni` / `reiatsu` ..., is VFX-AURA's own: None).
    pub aura: Option<AuraFn>,
    pub gush: Option<GushFn>,
}

impl LookHooks {
    /// port: KIT-HOOK over KIT's look keys and its meter's :label (METER, the one WEBHUD-TAG reads).
    fn of(kit: &Kit, meter: Option<&duel_data::kits::Meter>) -> LookHooks {
        let mut h = LookHooks::default();
        let syms = kit.hooks.iter().filter_map(|(k, s)| HOOK_KEYS.iter().find(|(n, _)| n == k).map(|&(_, key)| (key, s.as_str())));
        let label = meter.and_then(|x| x.label.as_deref()).map(|s| (Key::MeterLabel, s));
        for (key, sym) in syms.chain(label) {
            let l = look(sym).unwrap_or_else(|| panic!("kit {} {}: look {key:?} names {sym}, not in kits::LOOKS", kit.character, kit.form));
            let ok = match (key, l) {
                (Key::Draw, Look::Draw(f)) => h.draw.replace(f).is_none(),
                (Key::Pose, Look::Pose(f)) => h.pose.replace(f).is_none(),
                (Key::HitFx, Look::HitFx(f)) => h.hit_fx.replace(f).is_none(),
                (Key::ArmoredFx, Look::ArmoredFx(f)) => h.armored_fx.replace(f).is_none(),
                (Key::Planted, Look::Planted(f)) => h.planted.replace(f).is_none(),
                (Key::VictimLook, Look::VictimLook(f)) => h.victim_look.replace(f).is_none(),
                (Key::VictimDraw, Look::VictimDraw(f)) => h.victim_draw.replace(f).is_none(),
                (Key::BodyAlpha, Look::BodyAlpha(f)) => h.body_alpha.replace(f).is_none(),
                (Key::Charge, Look::Charge(f)) => h.charge.replace(f).is_none(),
                (Key::Deck, Look::Deck(f)) => h.deck.replace(f).is_none(),
                (Key::HudTag, Look::HudTag(f)) => h.hud_tag.replace(f).is_none(),
                (Key::MeterLabel, Look::MeterLabel(f)) => h.meter_label.replace(f).is_none(),
                (Key::Gush, Look::Gush(f)) => h.gush.replace(f).is_none(),
                _ => false,
            };
            assert!(ok, "kit {} {}: look {key:?} names {sym}, a look of another hook point", kit.character, kit.form);
        }
        // the :aura: a keyword kind is lower case; an upper-case one names a kit function
        if let Some(sym) = kit.aura.as_deref().filter(|s| s.bytes().any(|b| b.is_ascii_uppercase())) {
            match look(sym) {
                Some(Look::Aura(f)) => h.aura = Some(f),
                Some(_) => panic!("kit {} {}: :aura names {sym}, a look of another hook point", kit.character, kit.form),
                None => panic!("kit {} {}: :aura names {sym}, not in kits::LOOKS", kit.character, kit.form),
            }
        }
        h
    }
}

/// An empty `Meter` is the Lisp's NIL (the form has none).
pub(crate) fn meter_nil(x: &duel_data::kits::Meter) -> bool {
    x.name.is_none() && x.label.is_none() && x.max.is_none() && x.start.is_none() && x.lv.is_none()
}

/// KIT-HUD's meter as WEBHUD-TAG reads it: the kit's own, else its character's base form's (NIL: None).
pub(crate) fn kit_meter<'k>(d: &'k Data, kit: &'k Kit) -> Option<&'k duel_data::kits::Meter> {
    let base = d.kits.kits.get(&kit.character).and_then(|f| f.get("base"));
    Some(&kit.meter).filter(|x| !meter_nil(x)).or(base.map(|b| &b.meter).filter(|x| !meter_nil(x)))
}

const NC: usize = Character::ALL.len();
const NF: usize = Form::ALL.len();

/// Every kit's `LookHooks` by (character, form), resolved once from the data (the sim's `KitTable`'s twin: no map lookup per frame).
#[derive(Clone, Copy)]
pub struct LookTable([[LookHooks; NF]; NC]);

impl LookTable {
    /// Every kit's look hooks (`LookHooks::of` panics on a symbol `LOOKS` lacks), and every move's upper-case `:look` (a wave's hazard
    /// look: ICHIGO-GETSUGA-LOOK, YAMA-SPIRAL-LOOK …) a hazard look `hz_look` binds (HAZARD-DRAW's FUNCALL never meets an undefined
    /// function; the sim's own hazard looks are tests/kits.rs `every_hazard_look_resolves`).
    pub fn new(d: &Data) -> LookTable {
        for mv in &d.moves {
            if let Some(l) = mv.params.look.as_deref().filter(|l| l.bytes().any(|b| b.is_ascii_uppercase())) {
                assert!(hz_look(l).is_some(), "{}: :look {l} is no hazard look in kits::LOOKS", mv.id);
            }
        }
        let mut t = [[LookHooks::default(); NF]; NC];
        for (ci, &c) in Character::ALL.iter().enumerate() {
            for (fi, &f) in Form::ALL.iter().enumerate() {
                if let Some(kit) = d.kits.kits.get(&c.name().to_lowercase()).and_then(|fs| fs.get(&f.name().to_lowercase())) {
                    t[ci][fi] = LookHooks::of(kit, kit_meter(d, kit));
                }
            }
        }
        LookTable(t)
    }
    pub fn get(&self, k: KitId) -> &LookHooks {
        &self.0[k.character as usize][k.form as usize]
    }
    /// The look hooks of fighter E's kit (KIT-OF's).
    pub fn of(&self, m: &Match, e: Entity) -> &LookHooks {
        self.get(m.fighter.get(e).and_then(|f| f.kit).expect("a fighter has a kit"))
    }
}

// ---------------------------------------------------------------- the kits' look knobs and per-side state

/// The kits' look knobs (tuning.json; part of the draw's `Knobs`).
pub struct KitKnobs<'d> {
    pub ken: ken::Knobs,
    pub ic: ichigo::Knobs<'d>,
    pub hs: hisagi::Knobs<'d>,
    pub ya: yama::Knobs<'d>,
    /// His cinematics' joints (cine/yama.rs).
    pub ya_cine: crate::cine::yama::Knobs,
}

impl<'d> KitKnobs<'d> {
    pub fn new(d: &'d Data) -> KitKnobs<'d> {
        KitKnobs { ken: ken::Knobs::new(d), ic: ichigo::Knobs::new(d), hs: hisagi::Knobs::new(d), ya: yama::Knobs::new(d), ya_cine: crate::cine::yama::Knobs::new(d) }
    }
}

/// The kits' draw state the Lisp keeps outside MODEL (per side, never reset at a spawn).
pub struct KitState<'d> {
    /// ken-look.lisp `*ke-look*`.
    pub ke_look: [f32; 32],
    /// ichigo-look.lisp's per-side state.
    pub ic: ichigo::IcState<'d>,
    /// hisagi-draw.lisp's look globals.
    pub hs: hisagi::HsLook,
    /// His cinematic's actor's place and facing (x y z yaw) after the last step's look forms: a START-GHOST the Lisp makes before
    /// HS-ROUND moves him reads it (cine/hisagi.rs).
    pub hs_cine: [f32; 4],
    /// yama-look.lisp's / yama-art.lisp's look globals.
    pub ya: yama::YaLook,
    /// yama-cine.lisp's look globals and his place after the last step's look forms (cine/yama.rs).
    pub ya_cine: crate::cine::yama::YaCineLook,
    /// Rukia's ribbon per side (draw/rukia.rs).
    pub ru: rukia::RuLook,
    /// Rukia's Bankai cloth per side (draw/rukia.rs, DUEL_RUKIA_CORE §18.8).
    pub ru_cloth: [rukia::BkCloth; 2],
    /// Lille's last shot per side (draw/barro.rs).
    pub br: [barro::BrLook; 2],
    pub br_wings: [crate::draw::barro_wings::Wings; 2],
}

impl KitState<'_> {
    pub fn new(kn: &KitKnobs) -> Self {
        KitState { ke_look: [0.0; 32], ic: ichigo::IcState::new(), hs: hisagi::HsLook::new(&kn.hs), hs_cine: [0.0; 4], ya: yama::YaLook::default(), ya_cine: Default::default(), ru: Default::default(), ru_cloth: Default::default(), br: Default::default(), br_wings: Default::default() }
    }
}

// ---------------------------------------------------------------- the adapters (a kit function's own arguments from the hook point's)

#[allow(clippy::too_many_arguments)]
fn ken_draw(c: &mut Ctx, shake: Shake, m: &Match, e: Entity, sides: &Sides, di: &mut DrawIn, d: &Data, _rdt: f32) {
    ken::ken_draw(c, shake, m, e, sides, di.md, &mut di.ks.ke_look, &di.kn.kits.ken, d)
}

#[allow(clippy::too_many_arguments)]
fn ichigo_draw(c: &mut Ctx, shake: Shake, m: &Match, e: Entity, sides: &Sides, di: &mut DrawIn, d: &Data, rdt: f32) {
    ichigo::ichigo_draw(c, shake, m, e, sides, di.md, &mut di.ks.ic, di.kn, d, rdt)
}

#[allow(clippy::too_many_arguments)]
fn ru_draw(c: &mut Ctx, _shake: Shake, m: &Match, e: Entity, sides: &Sides, di: &mut DrawIn, _d: &Data, rdt: f32) {
    let Some(f) = m.fighter.get(e) else { return };
    if di.md.alpha > 0.5 && matches!(di.md.weapon, "sode-no-shirayuki" | "ru-ice") {
        rukia::ru_draw(c, &mut di.ks.ru[f.side as usize], &di.md.joints, sides.at(m, e).1, rdt)
    }
    if di.md.alpha > 0.5 && di.md.body == "rukia-bankai" {
        rukia::bk_cloth(c, &mut di.ks.ru_cloth[f.side as usize], &mut di.md.joints, &di.kn.kits.ic.hem, c.clock, rdt)
    }
}

#[allow(clippy::too_many_arguments)]
fn br_draw(c: &mut Ctx, _shake: Shake, m: &Match, e: Entity, sides: &Sides, di: &mut DrawIn, _d: &Data, rdt: f32) {
    let Some(f) = m.fighter.get(e) else { return };
    if di.md.alpha > 0.5 && matches!(di.md.body, "lille-jilliel" | "lille-jilliel-kin" | "lille-shin") {
        return br_awake(c, m, e, f, sides, di, rdt);
    }
    if di.md.alpha > 0.5 && di.md.weapon == "diagramm" {
        let ((p, yaw), side) = (sides.at(m, e), f.side as usize);
        let mz = crate::rig::body_weapon_point(&di.md.joints, barro::MUZZLE);
        let at = barro::At { p, yaw, dist: f.dist, jm: &di.md.joints, side, mz, pal: crate::fx::shapes::PAL_JADE };
        barro::br_draw(c, &mut di.ks.br[side], f, f.mv.map(|id| duel_sim::fighter::mv(m, id)), &at);
        // the left eye open (R4): its mesh over the shut lid, and the mark flaring as it opens
        let wake = waking(m, e).map(|cf| (cf - 10.0) / 60.0).filter(|t| *t >= 0.0); // (in the awakening it opens at f10, whatever its count)
        if duel_sim::barro::hooks::eye_open(m, e) || wake.is_some() {
            if let Some(w) = di.ids.weapons.get("lb-eye-open") {
                crate::draw::fighter::draw_weapon(c.out, w, &di.md.joints[barro::HEAD], di.md.alpha, 0.0, 0.0, None, None, di.toon_y);
            }
            let left = duel_sim::barro::state::br_ref(m, e).map_or(0, |b| b.eye_left);
            if let Some(t) = wake {
                barro::eye_flare(c, barro::left_eye(&di.md.joints), t);
            } else if left > 0 {
                barro::eye_flare(c, barro::left_eye(&di.md.joints), (duel_sim::barro::state::EYE_INVULN - left) as f32 / 60.0);
            }
        }
    }
}

/// E's awakening cinematic's frame (LB-JILLIEL-CINE), None out of it.
fn waking(m: &Match, e: Entity) -> Option<f32> {
    m.cine.as_ref().filter(|c| c.name == CineName::Barro(duel_sim::barro::cine::LbCine::Jilliel) && c.a == e).map(|c| c.cf as f32)
}

/// Jilliel and the owl: the wings, the halo, and the lines from a wing's tip.
#[allow(clippy::too_many_arguments)]
fn br_awake(c: &mut Ctx, m: &Match, e: Entity, f: &Fighter, sides: &Sides, di: &mut DrawIn, rdt: f32) {
    use crate::draw::barro_wings as bw;
    let ((p, yaw), side, owl) = (sides.at(m, e), f.side as usize, di.md.body == "lille-shin");
    // the awakening's cinematic: the wings pour out, a pair at a time (his own body's part of it is the base look's: the left eye opens)
    let cf = waking(m, e);
    let grow = cf.map_or([1.0; 4], |cf| [0.0, 1.0, 2.0, 3.0].map(|i| ((cf - 98.0 - 10.0 * i) / 16.0).clamp(0.0, 1.0)));
    let ring = cf.map_or(1.0, |cf| ((cf - 136.0) / 10.0).clamp(0.0, 1.0));
    let mv = f.mv.map(|id| duel_sim::fighter::mv(m, id));
    let (strike, mut spread, shot) = barro::wing_beat(f, mv);
    let mut loaded = m.gauges.get(e).map_or(0, |g| g.meter as i64);
    if let Some(cf) = cf {
        loaded = 8; // (the whole fan bright; one slow beat of it at f150)
        spread = (std::f32::consts::PI * ((cf - 146.0) / 26.0).clamp(0.0, 1.0)).sin();
    }
    let wp = bw::WingPose { owl, loaded, strike, spread, shot, alpha: di.md.alpha, grow };
    bw::wings(c, &mut di.ks.br_wings[side], &di.md.joints, yaw, &wp, rdt);
    bw::halo(c, &di.md.joints, yaw, owl, false, di.md.alpha * ring);
    let mz = bw::line_from(&di.md.joints, yaw);
    let pal = if owl { crate::fx::shapes::PAL_GOLD } else { crate::fx::shapes::PAL_JADE };
    barro::br_draw(c, &mut di.ks.br[side], f, mv, &barro::At { p, yaw, dist: f.dist, jm: &di.md.joints, side, mz, pal });
}

#[allow(clippy::too_many_arguments)]
fn br_pose(m: &Match, e: Entity, sides: &Sides, md: &mut Model, _ks: &mut KitState, _kn: &Knobs, _at: [f32; 4], _clock: f32, _rdt: f32) {
    if let Some(f) = m.fighter.get(e) {
        barro::kick_pose(f, f.mv.map(|id| duel_sim::fighter::mv(m, id)), &mut md.joints, sides.at(m, e).1)
    }
}

#[allow(clippy::too_many_arguments)]
fn ichigo_pose(m: &Match, e: Entity, _sides: &Sides, md: &mut Model, ks: &mut KitState, _kn: &Knobs, _at: [f32; 4], clock: f32, _rdt: f32) {
    let side = m.fighter.get(e).map_or(0, |f| f.side as usize);
    ichigo::cloak_pose(&mut md.joints, &mut ks.ic, side, clock)
}

#[allow(clippy::too_many_arguments)]
fn hs_pose(m: &Match, e: Entity, sides: &Sides, md: &mut Model, ks: &mut KitState, kn: &Knobs, at: [f32; 4], _clock: f32, _rdt: f32) {
    hisagi::hs_pose(m, e, sides, md, &mut ks.hs, &kn.kits.hs, at)
}

#[allow(clippy::too_many_arguments)]
fn yama_pose(m: &Match, e: Entity, _sides: &Sides, md: &mut Model, ks: &mut KitState, _kn: &Knobs, _at: [f32; 4], clock: f32, _rdt: f32) {
    yama::yama_pose(m, e, md, &mut ks.ya, clock)
}

fn yama_planted(_m: &Match, kn: &KitKnobs, _e: Entity, f: &Fighter, mv: Option<&Move>) -> Option<(f32, f32)> {
    yama::yama_planted(&kn.ya, f, mv)
}

fn yama_victim_look(m: &Match, ks: &KitState, kn: &KitKnobs, att: Entity, _v: Entity) -> (Option<[f32; 3]>, Option<f32>) {
    yama::yama_victim_look(m, &ks.ya, &kn.ya, att)
}

#[allow(clippy::too_many_arguments)]
fn ichigo_aura_base(_c: &mut Ctx, w: &mut AuraWorld, x: f32, _y: f32, z: f32, _h: f32, _dt: f32, _k: f32) {
    ichigo::aura_base(w, x, z)
}

#[allow(clippy::too_many_arguments)]
fn ichigo_aura_kessa(c: &mut Ctx, w: &mut AuraWorld, x: f32, y: f32, z: f32, h: f32, dt: f32, k: f32) {
    let ka = crate::fx::vfx::aura_ka(c, x, y, z, h, k);
    ichigo::aura_kessa(c, w, x, z, ka, dt)
}

// ---------------------------------------------------------------- the kits' cinematics' looks

/// A kit cinematic's step-mode look forms at frame CF (cine/mod.rs `cine_at` for a kit's script).
pub(crate) fn cine_at(sc: &mut Scene, m: &Match, name: CineName, cf: i64, a: Entity, v: Entity) {
    match name {
        CineName::Ken(k) => sc.ken_at(m, k, cf, a, v),
        CineName::Ichigo(k) => sc.ichigo_at(m, k, cf, a, v),
        CineName::Hisagi(k) => sc.hisagi_at(m, k, cf, a, v),
        CineName::Yama(k) => sc.yama_at(m, k, cf, a, v),
        CineName::Rukia(k) => sc.rukia_at(m, k, cf, a, v),
        CineName::Barro(_) => sc.json_cine_at(m, "lb-jilliel-cine", cf, a, v),
        CineName::SoulBreak | CineName::Intro | CineName::Ko | CineName::Time => unreachable!("a generic cinematic: cine/mod.rs"),
    }
}

/// A kit cinematic's draw-mode look forms at frame CF (cine/mod.rs `cine_during` for a kit's script).
#[allow(clippy::too_many_arguments)]
pub(crate) fn cine_during(sc: &mut Scene, m: &Match, name: CineName, cf: i64, a: Entity, v: Entity, out: &mut crate::draw::FrameOut, dt: f32) {
    match name {
        CineName::Ken(k) => sc.ken_during(m, k, cf, a, v, out, dt),
        CineName::Ichigo(k) => sc.ichigo_during(m, k, cf, a, v, out, dt),
        CineName::Hisagi(k) => sc.hisagi_during(m, k, cf, a, v, out),
        CineName::Yama(k) => sc.yama_during(m, k, cf, a, v, out, dt),
        CineName::Rukia(k) => sc.rukia_during(m, k, cf, a, v, out),
        CineName::Barro(_) => sc.json_cine_during(m, "lb-jilliel-cine", cf, a, v, out),
        CineName::SoulBreak | CineName::Intro | CineName::Ko | CineName::Time => unreachable!("a generic cinematic: cine/mod.rs"),
    }
}

// ---------------------------------------------------------------- the kits' debug probes

/// The look half of kit WHO's debug command CODE (`LookEvent::KitProbe`).
pub(crate) fn probe(sc: &mut Scene, m: &Match, who: Character, code: i64) {
    match who {
        Character::Hisagi => hisagi::probe::probe(sc, m, code),
        Character::Yamamoto => yama::probe::probe(sc, m, code),
        Character::Kenpachi => crate::draw::debug::ken_probe(sc, code),
        Character::Ichigo => crate::draw::debug::ichigo_probe(sc, m, code),
        _ => unreachable!("no kit probe of {who:?}"),
    }
}

/// A debug command's replay of a kit cinematic's looks into the frame (`LookEvent::CineConsing`; hisagi-stills.lisp's 83995 / 83996).
#[allow(clippy::too_many_arguments)]
pub(crate) fn cine_cons(sc: &mut Scene, m: &Match, name: CineName, a: Entity, v: Entity, frames: &[i64; 6], out: &mut crate::draw::FrameOut) {
    if let CineName::Hisagi(k) = name {
        sc.hisagi_cons(m, k, a, v, frames, out);
    }
}
