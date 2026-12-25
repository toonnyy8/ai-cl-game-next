//! The look side's state and its per-step sink (docs/bevy/M3A_NOTES.md §4): `Scene` drains `Match.looks` at FEEDBACK-SYSTEM's place
//! (`flow::sim_step`) and keeps what the Lisp keeps in MODEL and the look globals: the model slots and clip player per fighter
//! (engine/lisp/anim.lisp, duel/lisp/fighter.lisp PLAY-CLIP / REFRESH-LOOK), SLOW-SNAPSHOT's places, the cinematic time scale, the
//! cosmetic RNG. It reads the match and never writes it (only the queue it drains).
use crate::anim::Anim;
use crate::fx::vfx::Trail;
use crate::rig::{Mat4, NJ};
use crate::rng::CosRng;
use duel_data::{Clip, Data, Kit};
use duel_sim::cl::{max_f32, min_f32};
use duel_sim::ecs::Entity;
use duel_sim::look::{Event, KitRef, LookEvent, LookSink};
use duel_sim::state::Match;
use duel_sim::time::STEP;

/// The page's fixed inputs (M3A_NOTES §1 "Fixed inputs"): what the draw key recorded, never constants buried in the port.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneInputs {
    /// `pf_width` / `pf_height` (CSS pixels) and `pf_density`.
    pub width: u32,
    pub height: u32,
    pub density: f32,
    /// The MSAA sample count (`r_sample_count`).
    pub msaa: u32,
    /// `*render-scale*`, `*pixel-lights*`.
    pub render_scale: f32,
    pub pixel_lights: u32,
    /// `*coarse*` and `*scene-scale-cap*` (the phone's; a desktop window: NIL, 1.0). `coarse` and `density` are carried but read by
    /// nothing in M3a (the touch deck's, M3b). `*one-hand*` is the sim's: `Match.settings.one_hand` (SET-CAM-BEHIND reads it).
    pub coarse: bool,
    pub scene_scale_cap: f32,
    /// The page's safe-area insets, CSS px (`pf_page_get` +PG-SAFE-TOP+ / -BOTTOM+: 0 on a desktop window and on the recorder):
    /// DECK-UPDATE's `*safe-top*` / `*safe-bot*`, which place the portrait frame (`*band*`).
    pub safe_top: f32,
    pub safe_bottom: f32,
}

/// A sound the looks asked for (feedback.lisp's SFX-AT / SFX-ON / PLAY-SFX, the Breaker hum's START-LOOP / STOP-LOOP, the silence
/// beat's end): collected in `Scene.sounds` for the player (M3b), which reads them after the frame's draw; the next frame's start
/// (`LookSink::frame_begin`) clears them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SoundReq {
    /// A positional sound KEY at P, heard from EAR (SFX-AT's `*camera*` when it was asked for: `audio::play::ear`); JITTER: PLAY-SFX's
    /// pitch jitter (false only for a combo hit's laddered blade sound, DUEL_HITFEEL HF6).
    At { key: &'static str, p: [f32; 3], ear: crate::audio::play::Ear, gain: f32, pitch: f32, jitter: bool },
    /// PLAY-SFX: KEY unplaced.
    Play { key: &'static str, gain: f32, pitch: f32 },
    /// The side's Breaker hum starts (`:breaker-hum`) / stops (0.1 s).
    HumStart { side: usize, gain: f32 },
    HumStop { side: usize },
    /// cinema.lisp SILENCE: the music down to 0.1 of its level, the sfx bus muted (until `SilenceEnd`).
    Silence,
    /// cinema.lisp SILENCE-END: the music and the sfx bus back to their levels.
    SilenceEnd,
    /// flow.lisp PLAY-MUSIC: loop KEY, the music before it faded out over FADE s (nothing if KEY is already the one playing: the player's
    /// `*music*` and MUSIC-PLAYING-P, Task 6).
    Music { key: &'static str, fade: f32 },
    /// MUSIC-STOP over FADE s (`*music*` forgotten).
    MusicStop { fade: f32 },
    /// onehand.lisp APPLY-SETTINGS' SET-MASTER-VOLUME (SET-SETTING runs it on every row: the value is `audio::play::settings_volume`
    /// when the row was set).
    Volume(f32),
    /// HF7: duck the music to GAIN through a one-pole low-pass at LP_HZ (0: no filter) for HOLD s, back over REL s (`audio::duck`).
    Duck { gain: f32, lp_hz: f32, hold: f32, rel: f32 },
}

/// `Scene.sounds`' bound: a frame's requests past it are dropped (a frame makes a few dozen at most).
pub const SOUNDS_MAX: usize = 256;

/// `Scene.msgs`' bound (a frame logs a few lines at most).
pub const MSGS_MAX: usize = 64;

/// Push a sound request, dropped past `SOUNDS_MAX` (0 allocations: the vector is reserved once).
pub fn push_sound(v: &mut Vec<SoundReq>, r: SoundReq) {
    if v.len() < SOUNDS_MAX {
        v.push(r);
    }
}

/// MODEL-RIM's value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rim {
    None,
    /// `*mirror-rim*` (a mirror match's P2).
    Mirror,
    /// ICHIGO PARRY-RIM's level 0-7.
    Parry(u8),
}

/// A fighter's MODEL: its look slots and its clip player.
#[derive(Clone, Debug)]
pub struct Model<'d> {
    pub e: Entity,
    /// MODEL-BODY's name (the kit's :body; a cinematic may set another: Task 8), MODEL-WEAPON, MODEL-HIDE's tags (HIDE-SET of them).
    pub body: &'d str,
    pub weapon: &'d str,
    pub hide: &'d [String],
    /// A cinematic's own hidden tags (ichigo-look.lisp IC-KESSA-CINE's HIDE-SETs that are no kit's list), on top of HIDE.
    pub hide_x: &'static [&'static str],
    pub alpha: f32,
    /// MODEL-TINT: `*mirror-tint*` when set (a mirror match's P2).
    pub tint: bool,
    /// cinema.lisp SILHOUETTE-BLACK: MODEL-TINT set to (0.06 0.06 0.075) until UNSILHOUETTE (`CineLooks.silhouette`).
    pub sil: bool,
    pub rim: Rim,
    /// ICHIGO's ICS-RIM while the parry window's rim is up (ICS-RIM-SAVED).
    pub rim_saved: Option<Rim>,
    pub anim: Anim<'d>,
    /// The draw-time slots (components.lisp DEFCOMPONENT MODEL; DRAW-FIGHTER's, the feedback's looks): the posed joints (POSE-FK!), the
    /// hit flash and the SP super flash (real seconds left), the held pose, the one-drawing smear and its ground direction, the
    /// Hoho afterimage's joints and age (< 0: none), the held face and its seconds, the head-back beat, the move frame the last draw
    /// saw, the face drawn last, LOOKS ([0] the grip's ease, [1] the fx clock when the face changed).
    pub joints: [Mat4; NJ],
    pub flash: f32,
    pub sup: f32,
    pub hold: f32,
    pub smear: f32,
    pub smear_dir: [f32; 2],
    pub ghost: [Mat4; NJ],
    pub ghost_age: f32,
    pub face: Face,
    pub face_t: f32,
    pub beat: f32,
    pub last_sf: i64,
    pub face_was: Face,
    pub looks: [f32; 2],
    /// MAKE-BLADE: the sword trail's samples (BLADE-POINTS) and the comet smear held for the drawing (BLADE-SMEAR).
    pub trail: Trail,
    pub blade_smear: [f32; 12],
    /// STYLE_INKWASH §8: the blade's smear is LIGHT (`fx::vfx::swing_light`), latched at the swing's last trail sample so a
    /// smear drying after its move ended keeps its tier.
    pub swing_light: bool,
    /// HF1's hitstop vibration and HF3's alternating hit flash (real seconds left, the drawings since it started):
    /// docs/duel/DUEL_HITFEEL.md §3, `draw::fighter::{vibrate, hit_flash}`.
    pub vib: crate::draw::fighter::Vib,
    pub hit_flash: f32,
    pub hit_flash_n: u32,
    /// HF9: the solid brush of the last heavy hit (`fx::vfx::Brush`).
    pub brush: crate::fx::vfx::Brush,
    /// DUEL_HITFEEL §7 (B): the damage pose running (`draw::hurt`).
    pub dmg: crate::draw::hurt::Dmg,
    /// PAINT FLAKES' state (`draw::flakes`).
    pub flakes: crate::draw::flakes::Flakes,
}

/// An expression (draw.lisp FACE-OF; `*face-hides*`' rows).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Neutral,
    Shout,
    Hurt,
    /// Eyes shut (the body's `face-closed` parts; Rukia's RU-HAKKA-CINE f0-30, cines.json `face`).
    Closed,
}

impl<'d> Model<'d> {
    /// MODEL-TINT as an RGB: SILHOUETTE-BLACK's near black, else MIRROR (`*mirror-tint*`) on a mirror match's P2, else none.
    pub fn tint_rgb(&self, mirror: [f32; 3]) -> Option<[f32; 3]> {
        if self.sil {
            Some(crate::draw::fighter::SIL_INK)
        } else {
            self.tint.then_some(mirror)
        }
    }

    /// port: fighter.lisp SPAWN-FIGHTER's MAKE-MODEL (the struct's defaults) and MAKE-BLADE.
    fn new(
        e: Entity,
        body: &'d str,
        mirror: bool,
        flakes: crate::draw::flakes::Flakes,
    ) -> Model<'d> {
        Model {
            e,
            body,
            weapon: "",
            hide: &[],
            hide_x: &[],
            alpha: 1.0,
            tint: mirror,
            sil: false,
            rim: if mirror { Rim::Mirror } else { Rim::None },
            rim_saved: None,
            anim: Anim::default(),
            joints: [[0.0; 16]; NJ],
            flash: 0.0,
            sup: 0.0,
            hold: 0.0,
            smear: 0.0,
            smear_dir: [0.0; 2],
            ghost: [[0.0; 16]; NJ],
            ghost_age: -1.0,
            face: Face::Neutral,
            face_t: 0.0,
            beat: 0.0,
            last_sf: -1,
            face_was: Face::Neutral,
            looks: [0.0; 2],
            trail: [0.0; 6 * crate::fx::vfx::TRAIL_N + 1],
            blade_smear: [0.0; 12],
            swing_light: false,
            vib: crate::draw::fighter::Vib::default(),
            hit_flash: 0.0,
            hit_flash_n: 0,
            brush: [0.0; 13],
            dmg: crate::draw::hurt::Dmg::default(),
            flakes,
        }
    }
}

/// The look side of one match (and of the page's matches after it: `CosRng` runs on).
pub struct Scene<'d> {
    /// An art pack's meshes built this frame, for the page to upload (`load_art_in_play`).
    pub art_new: Option<crate::mesh::Meshes>,
    pub data: &'d Data,
    pub inputs: SceneInputs,
    /// The fighters' models (at most 2 live; a model of a cleared entity stays until its slot is spawned again).
    pub models: Vec<Model<'d>>,
    /// PAINT FLAKES pools made at start for models in slots not seen yet (a model's pool is on the heap: spawning allocates nothing).
    pub spare_flakes: Vec<crate::draw::flakes::Flakes>,
    /// SLOW-SNAPSHOT's `*slow-was*`: entity -> x y z yaw before the last sim frame.
    pub slow_was: Vec<(Entity, [f32; 4])>,
    /// `*cine-time-scale*` (CINE-SLOW; CINE-END resets it).
    pub cine_time_scale: f32,
    pub cos: CosRng,
    /// The draw side (camera, environment, post globals, stage): `draw::draw_frame`'s.
    pub draw: crate::draw::DrawState,
    /// SLOW-DRAW's state.
    pub slow: crate::draw::slow::SlowDraw,
    /// The FX state (particles, rings, lights, auras, the stage's marks, stamps).
    pub fx: crate::fx::FxState<'d>,
    /// The sounds asked for since the loop last cleared them (M3b plays them), and feedback.lisp `*hums*` (a Breaker hum runs, per side).
    pub sounds: Vec<SoundReq>,
    pub hums: [bool; 2],
    /// The LOG-MSG lines of this frame (the screens' and the flow's: `duel -> TITLE` …), for the page to print after the draw; cleared
    /// with `sounds`.
    pub msgs: Vec<duel_sim::screens::Msg>,
    /// The fighters' draw state outside MODEL (the mesh ids, proportions, knobs, the kits' per-side look state).
    pub fl: crate::draw::fighter::FighterLooks<'d>,
    /// The cinematic look state (cine/: the shot, the lens, the card, the grade, the captions, CINE-SCALE, `*aura-off*` …).
    pub cine: crate::cine::CineLooks<'d>,
    /// camera.lisp's cinematic knobs.
    pub cine_knobs: crate::cine::CineCamKnobs,
    /// brush.lisp `*glyphs*` (BRUSH-INIT) and hud.lisp `*words*` (the big words, newest first).
    pub glyphs: crate::canvas::Glyphs,
    pub words: Vec<crate::canvas::Word<'d>>,
    /// The battle HUD (lhud-*.lisp) and its model (webhud.lisp).
    pub hud: crate::hud::Hud<'d>,
    /// A debug command's replayed cinematic looks (`LookEvent::CineConsing`), drawn at the start of the frame's draw.
    pub cine_cons: Option<(duel_sim::cine::CineName, Entity, Entity, [i64; 6])>,
    /// ELAPSED-TIME (platform.c `f[10]`: seconds since the platform started, an f32), the driver's each frame: the title's orbit.
    pub elapsed: f32,
    /// The page's values this frame (the driver's): the HUD asks them when the window's size changes (LHUD-FRAME).
    pub page: crate::touch::PageValues,
    /// The open pads this frame (bit P: pad P; the driver's, `Pads::mask`): WEBHUD-PROMPT's PAD-CONNECTED-P.
    pub pads: u8,
    /// debug.lisp's portrait frame probe (debug 2700).
    pub probe: crate::draw::probe::FrameProbe,
    /// A kit probe's LOG-MSG lines this frame (formatted on the look side: debug commands' frames only), for the page to print after
    /// `msgs`; cleared with them.
    pub lines: Vec<String>,
    /// What a debug command's look half drew before this frame's draw (render.lisp: RUN-FRAME runs the commands after BEGIN-FRAME, so
    /// their draws are this frame's own): `draw_frame` takes it right after BEGIN-FRAME (`FrameOut::adopt`).
    pub pre_out: Option<Box<crate::draw::FrameOut>>,
    /// debug.lisp's look switches (debug 2103 / 2104 / 2509 / 2518: `draw::debug`).
    pub dbg: crate::draw::debug::Dbg,
    /// HF7's knobs (`audio::duck`).
    pub duck_kn: crate::audio::duck::DuckKnobs,
}

impl<'d> Scene<'d> {
    pub fn new(data: &'d Data, inputs: SceneInputs) -> Scene<'d> {
        let ids = crate::mesh::Meshes::build(data).ids;
        Self::new_with_ids(data, inputs, ids)
    }
    /// R6 (「出場時在載入」, docs/duel/DUEL_LILLE_CORE.md): the art pack of KIT's kit parsed, its meshes built and its rows installed in the
    /// data, when the kit plays; the meshes to upload (ids above every id built so far, `fl.ids` knows them). None for a kit with no pack
    /// or one already loaded. Allocates: called when a fighter of the kit appears, never in a counted frame.
    pub fn load_art(&mut self, kit: &str) -> Option<crate::mesh::Meshes> {
        if kit != duel_data::ART_KIT || self.fl.ids.arts.contains(&kit) {
            return None;
        }
        let d = self.data;
        let mut pack = d.parse_art();
        let m = crate::mesh::Meshes::build_art(d, &pack, self.fl.ids.next_id);
        pack.drop_mesh_sources();
        d.install_art(pack);
        self.fl.add_art(d, m.ids.clone());
        Some(m)
    }

    /// `load_art` for the fighters of M: once, the first time one of a kit with an art pack stands on the stage (a match, PRACTICE, SELECT).
    /// Before anything reads his rows: a frame's debug calls (`frame_begin`) and its steps (`flow_sync`, after the screens that start a
    /// match: the intro's first form plays his clips). The meshes wait in `art_new` for the page's upload.
    fn load_art_in_play(&mut self, m: &Match) {
        // (a table of (Character, kit) when a second kit has a pack: `duel_data::ART_KIT`)
        let barro = |e| m.fighter.get(e).and_then(|f| f.kit).is_some_and(|k| k.character == duel_sim::components::Character::Barro);
        if (barro(m.p1) || barro(m.p2)) && let Some(b) = self.load_art(duel_data::ART_KIT) {
            self.art_new = Some(b);
        }
    }

    pub fn new_with_ids(data: &'d Data, inputs: SceneInputs, ids: crate::mesh::Ids) -> Scene<'d> {
        let stage_meshes = crate::draw::stage::StageMeshes::from_ids(&ids.stage);
        Scene {
            data,
            inputs,
            art_new: None,
            models: Vec::with_capacity(8),
            spare_flakes: (0..8)
                .map(|_| crate::draw::flakes::Flakes::default())
                .collect(),
            slow_was: Vec::with_capacity(duel_sim::consts::MAX_ENTITIES),
            cine_time_scale: 1.0,
            cos: CosRng::default(),
            draw: crate::draw::DrawState::new_with_stage(data, stage_meshes),
            slow: crate::draw::slow::SlowDraw::with_reserve(),
            fx: crate::fx::FxState::new(data),
            sounds: Vec::with_capacity(SOUNDS_MAX),
            hums: [false; 2],
            msgs: Vec::with_capacity(MSGS_MAX),
            fl: crate::draw::fighter::FighterLooks::new_with_ids(data, ids),
            cine: crate::cine::CineLooks::default(),
            cine_knobs: crate::cine::CineCamKnobs::new(data),
            glyphs: crate::canvas::Glyphs::new(data),
            words: Vec::with_capacity(crate::canvas::WORDS_MAX),
            hud: crate::hud::Hud::new(data),
            cine_cons: None,
            elapsed: 0.0,
            page: crate::touch::PageValues::default(),
            pads: 0,
            probe: crate::draw::probe::FrameProbe::default(),
            lines: Vec::new(),
            pre_out: None,
            dbg: crate::draw::debug::Dbg::default(),
            duck_kn: crate::audio::duck::DuckKnobs::new(data),
        }
    }

    pub fn model(&self, e: Entity) -> Option<&Model<'d>> {
        self.models.iter().find(|m| m.e == e)
    }

    pub(crate) fn model_mut(&mut self, e: Entity) -> Option<&mut Model<'d>> {
        self.models.iter_mut().find(|m| m.e == e)
    }

    /// port: fighter.lisp PLAY-CLIP's choice and CLIP-OR-FALLBACK: the form's :look-clips entry, else the body's variant (BODY-CLIPS),
    /// else CLIP; a clip the art lacks falls back to the kit's stance. ponytail: the Lisp's "missing clip" log line (once per name) is
    /// not kept; no in-scope clip is missing.
    pub(crate) fn resolve(&self, body: &str, kit: &'d Kit, clip: &'d str) -> Option<&'d Clip> {
        let data: &'d Data = self.data;
        let name = kit
            .look_clips
            .get(clip)
            .map(|s| s.as_str())
            .or_else(|| data.bodies.get(body).and_then(|b| b.clips.get(clip)).map(|s| s.as_str()))
            .unwrap_or(clip);
        data.clips.get(name).or_else(|| data.clips.get(kit.stance.as_str()))
    }

    /// port: fighter.lisp REFRESH-LOOK's model half: body, weapon and hidden parts of KIT, alpha 1.
    pub(crate) fn refresh_look(&mut self, e: Entity, kit: &'d Kit) {
        if let Some(m) = self.model_mut(e) {
            (m.body, m.weapon, m.hide, m.hide_x, m.alpha) = (&kit.body, &kit.weapon, &kit.hide, &[], 1.0);
        }
    }

    /// The immediate calls still queued, applied and removed (the EMITs stay for FEEDBACK-SYSTEM): the sink's frame pass, and
    /// CINE-STEP's inline look forms first (ruling R9).
    pub(crate) fn apply_calls(&mut self, m: &mut Match) {
        self.calls_pass(m);
        m.looks.take_calls();
    }

    /// The immediate calls in program order. A queued frame-0 `CineAt` runs on its actors' places from START-CINE: the Lisp runs the
    /// AT forms inside START-CINE, before the step's later sim forms (one of which may move an actor by a float: Hisagi clamped at the
    /// arena's edge, M4B_NOTES §7.6), and every look form reads a place through the match (`pos_of` / `yaw_of`), so the two
    /// transforms are swapped in for the call and back after it, bit for bit (no copy of the match, no allocation).
    fn calls_pass(&mut self, m: &mut Match) {
        for i in 0..m.looks.v.len() {
            match m.looks.v[i] {
                LookEvent::Emit(_) => {}
                LookEvent::CineAt { name, cf, a, v, at } => {
                    let swap = |m: &mut Match, at: &mut [[f32; 4]; 2]| {
                        for (e, w) in [a, v].into_iter().zip(at.iter_mut()) {
                            if let Some(t) = m.transform.get_mut(e) {
                                let was = [t.pos[0], t.pos[1], t.pos[2], t.yaw];
                                (t.pos, t.yaw) = ([w[0], w[1], w[2]], w[3]);
                                *w = was;
                            }
                        }
                    };
                    let mut at = at;
                    swap(m, &mut at);
                    self.cine_at(m, name, cf, a, v);
                    swap(m, &mut at);
                }
                ev => self.call(m, &ev),
            }
        }
    }

    /// An immediate call (the sink's first pass, in program order).
    fn call(&mut self, m: &Match, ev: &LookEvent) {
        match *ev {
            LookEvent::Model { e, kit: KitRef(kit), mirror } => {
                // port: SPAWN-FIGHTER's MAKE-MODEL and MAKE-BLADE: the slot's earlier model goes
                // (its PAINT FLAKES pool is the slot's earlier one, cleared: a respawn allocates nothing)
                let flakes = match self.models.iter().position(|m| m.e.slot() == e.slot()) {
                    Some(i) => {
                        let mut f = self.models.remove(i).flakes;
                        f.reset();
                        f
                    }
                    None => self.spare_flakes.pop().unwrap_or_default(), // (a ninth slot: allocates)
                };
                self.models.retain(|m| m.e.slot() != e.slot());
                self.models.push(Model::new(e, &kit.body, mirror, flakes));
            }
            LookEvent::RefreshLook { e, kit: KitRef(kit) } => self.refresh_look(e, kit),
            LookEvent::Alpha { e, a } => {
                if let Some(m) = self.model_mut(e) {
                    m.alpha = a;
                }
            }
            LookEvent::Rim { e, parry } => {
                if let Some(m) = self.model_mut(e) {
                    match parry {
                        Some(l) => {
                            if m.rim_saved.is_none() {
                                m.rim_saved = Some(m.rim);
                            }
                            m.rim = Rim::Parry(l);
                        }
                        None => {
                            if let Some(r) = m.rim_saved.take() {
                                m.rim = r;
                            }
                        }
                    }
                }
            }
            LookEvent::Clip { e, clip, kit: KitRef(kit), blend, speed, time, restart } => {
                let Some(body) = self.model(e).map(|m| m.body) else { return };
                if let Some(c) = self.resolve(body, kit, clip) {
                    self.model_mut(e).unwrap().anim.play(c, blend, speed, time, restart);
                }
            }
            LookEvent::AnimSpeed { e, speed } => {
                if let Some(m) = self.model_mut(e) {
                    m.anim.speed = speed;
                }
            }
            LookEvent::RecoveryPace { e, rf, spd } => {
                // port: fighter.lisp RECOVERY-PACE's anim half (the sim checked SF past S + A and no cinematic)
                if let Some(m) = self.model_mut(e)
                    && let Some(c) = m.anim.clip
                    && !c.looping
                {
                    let an = &mut m.anim;
                    let rc = 60.0 * c.dur - 60.0 * an.time;
                    an.speed = if rc <= 0.0 || rf * spd <= rc + 0.5 { max_f32(an.speed, spd) } else { min_f32(spd, rc / rf) };
                }
            }
            LookEvent::AnimAdvance { e, dt } => {
                if let Some(m) = self.model_mut(e) {
                    m.anim.advance(dt);
                }
            }
            LookEvent::SlowSnapshot => {
                if self.slow_was.len() > 48 {
                    self.slow_was.clear(); // (dead hazards' entries)
                }
            }
            LookEvent::SlowKeep { e, x, y, z, yaw } => match self.slow_was.iter_mut().find(|w| w.0 == e) {
                Some(w) => w.1 = [x, y, z, yaw],
                None => self.slow_was.push((e, [x, y, z, yaw])),
            },
            LookEvent::CineActorStep { e } => {
                // port: cinema.lisp CINE-ACTOR-STEP
                let k = self.cine_time_scale;
                if let Some(m) = self.model_mut(e) {
                    m.anim.advance(STEP * k);
                }
            }
            LookEvent::CineEndLook => self.cine_end_looks(),
            LookEvent::CineAt { .. } => unreachable!("a frame-0 CineAt runs in `calls_pass`"),
            LookEvent::CineStart { .. } => self.cine_start_looks(),
            LookEvent::CineBegin { .. } => self.cine_begin_looks(),
            LookEvent::CineStop => self.cine_stop_looks(),
            LookEvent::CamCut => self.draw.cam.cut = true,
            LookEvent::CameraSnap { p, q, hurt, behind_yaw, view_x, view_z, view_behind } => {
                // port: BEGIN-BATTLE's (duel-camera *p1* *p2* 0.0 :snap t), on what the sim held then
                let pr = crate::draw::camera::Pair { p, q, hurt, behind_yaw, view_x, view_z, view_behind };
                self.duel_camera(&pr, 0.0, true);
            }
            LookEvent::Place => {
                self.fx_clear();
                self.draw.cam.punch_t = 0.0;
                for md in self.models.iter_mut() {
                    // (PLACE's two fighters: every live model; a cleared slot's model is never drawn)
                    (md.flash, md.sup, md.hit_flash) = (0.0, 0.0, 0.0);
                    md.vib = crate::draw::fighter::Vib::default(); // (HF1 / HF3 end with the placing too)
                    md.brush = [0.0; 13]; // (and HF9's brush)
                    md.dmg = crate::draw::hurt::Dmg::default(); // (and B's damage pose)
                }
            }
            LookEvent::Music { track, fade } => push_sound(&mut self.sounds, SoundReq::Music { key: track, fade }),
            LookEvent::MusicStop { fade } => push_sound(&mut self.sounds, SoundReq::MusicStop { fade }),
            LookEvent::ClearWords => self.words.clear(),
            LookEvent::FxClear => self.fx_clear(),
            LookEvent::StageClearCracks => self.fx.stage.clear_cracks(),
            LookEvent::UiFlash { r, g, b, a, fade } => self.fx.ui_flash = [r, g, b, a, fade],
            LookEvent::Sfx(key) => push_sound(&mut self.sounds, SoundReq::Play { key, gain: 1.0, pitch: 1.0 }),
            LookEvent::Log(msg) => {
                if let duel_sim::screens::Msg::Setting { .. } = msg {
                    // (SET-SETTING's APPLY-SETTINGS, before its log line: the master volume)
                    push_sound(&mut self.sounds, SoundReq::Volume(crate::audio::play::settings_volume(m)));
                }
                self.push_msg(msg);
            }
            LookEvent::PortraitProbe => crate::draw::probe::portrait_probe(self, m),
            LookEvent::PortraitConsing { p, q, behind_yaw } => crate::draw::probe::portrait_consing(self, p, q, behind_yaw),
            LookEvent::Weapon { e, weapon } => self.set_weapon(e, weapon),
            LookEvent::KitProbe { who, code } => crate::kits::probe(self, m, who, code),
            LookEvent::DebugLook { code } => crate::draw::debug::apply(self, m, code),
            LookEvent::CineConsing { name, a, v, frames } => self.cine_cons = Some((name, a, v, frames)), // (drawn by DRAW-FRAME)
            LookEvent::Emit(_) => {}                                     // (the second pass)
        }
    }

    /// A LOG-MSG line for the page (the frame's few; past `MSGS_MAX` dropped: the buffer never grows in a frame).
    pub(crate) fn push_msg(&mut self, msg: duel_sim::screens::Msg) {
        if self.msgs.len() < MSGS_MAX {
            self.msgs.push(msg);
        }
    }

    /// An EMIT (the sink's second pass: FEEDBACK-SYSTEM's DO-EVENTS, oldest first): fx/feedback.rs.
    fn event(&mut self, m: &Match, ev: &Event) {
        self.feedback(m, ev);
    }

    /// port: engine/lisp/fx.lisp FX-CLEAR — every particle and ring gone, the shake stopped.
    pub(crate) fn fx_clear(&mut self) {
        self.fx.clear();
        self.draw.cam.shake = [0.0; 8];
        self.draw.camera.shake = [0.0; 3];
        self.draw.cam.kick = crate::draw::camera::Kick::default();
    }
}

impl LookSink for Scene<'_> {
    fn step(&mut self, m: &mut Match) {
        self.calls_pass(m);
        {
            let m: &Match = m;
            for ev in m.looks.events() {
                self.event(m, ev);
            }
        }
        m.looks.clear();
    }

    /// port: main.lisp GAME-FRAME's first form, SCREEN-FX-UPDATE (cinema.lisp): last frame's impact frames, focus lines and silence
    /// run out by this frame's RDT (0 while paused or a debug-held cinematic stands at its hold frame: CINE-HELD-P). Last frame's sound
    /// requests are dropped first (the page's player took them after its draw; they stay readable until here), then the calls this
    /// frame's debug commands queued are applied (RUN-FRAME made them before GAME-FRAME).
    fn frame_begin(&mut self, m: &mut Match, rdt: f32) {
        self.sounds.clear();
        self.msgs.clear();
        self.lines.clear();
        self.load_art_in_play(m);
        self.apply_calls(m); // (the frame's debug commands' calls: made before GAME-FRAME in the Lisp)
        let dt = if m.paused || crate::draw::cine_held_p(m) { 0.0 } else { rdt };
        crate::fx::screen::screen_fx_update(&mut self.draw, &mut self.sounds, dt, self.cine.grade);
    }

    /// port: flow.lisp FLOW-UPDATE's WEBUI-SYNC and WEBHUD-SYNC — the menus' and the battle HUD's models from the match (webui.lisp,
    /// webhud.lisp), every frame.
    fn flow_sync(&mut self, m: &Match) {
        self.load_art_in_play(m);
        let portrait = self.inputs.height > self.inputs.width;
        self.hud.ui.sync(m, portrait);
        self.hud.web.sync(&mut self.hud.model, m, self.cine.caption, (self.inputs.width, self.inputs.height), self.pads);
    }

    /// port: flow.lisp FLOW-UPDATE's WEBUI-COMMANDS (the menus' queue, drained by its rule) and WEBHUD-COMMANDS (the pause rows'
    /// pointer, LHUD-PAUSE-POINTER on last frame's hot boxes while the pause is up).
    fn ui_commands(&mut self, m: &Match, out: &mut duel_sim::screens::UiCmds) {
        if m.thumb.tap.is_some() {
            self.hud.mn.input.tap = m.thumb.tap; // (TAP-P at TOUCH-TAP-X / -Y: this frame's tap, the thumb deck's poll)
        }
        self.hud.mn.input.drag = m.thumb.drag;
        self.hud.ui.take(crate::hud::webui::screen(m.flow), out);
        if m.paused && m.flow == duel_sim::components::Flow::Battle {
            let i = self.hud.mn.input;
            out.n_pause = self.hud.pause_pointer(i.mouse, i.click, i.tap, &mut out.pause);
        }
    }

    fn frame(&mut self, m: &mut Match) {
        self.apply_calls(m);
    }
}
