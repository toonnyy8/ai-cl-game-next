//! port: duel/lisp/feedback.lisp FEEDBACK-SYSTEM — every event a step emitted, shown oldest first (the sink's second pass): the
//! stamps and scraps, the shake, the screen punctuation, the stage's marks, the sounds (collected in `Scene.sounds`), and
//! ken-art.lisp's Bankai bursts, and the model looks the fighters' draw shows (SMEAR, HOLD-POSE, MODEL-SUPER / -FLASH, START-GHOST,
//! FACE-BEAT: draw/fighter.rs). The big words (ANNOUNCE) are the canvas' (`canvas.rs` draws them); the HUD's cues are M3b's.
use super::crack::{stage_debris, stage_mark};
use super::screen::{focus_lines, hit_kick, impact_frame, shake};
use super::shapes::{INK_BLOOD, INK_CORE, PAL_BLOOD, PAL_DUST, PAL_HIT};
use super::stamps::*;
use super::{Em, P_T_SHARD};
use crate::draw::fighter::{face_beat, hit_flash, hold_pose, smear, start_ghost, vibrate};
use crate::scene::{push_sound, Face, Scene, SoundReq};
use duel_sim::components::Burst;
use duel_sim::ecs::Entity;
use duel_sim::fighter::{kit_of, pos_of, yaw_of};
use duel_sim::look::Event;
use duel_sim::math::{f_cos, f_sin, fwd_x, fwd_z, hypot};
use duel_sim::state::Match;

/// port: feedback.lisp HIT-DIR — the unit direction from ATT to DEF.
pub(crate) fn hit_dir(m: &Match, att: Entity, def: Entity) -> (f32, f32) {
    let (p, q) = (pos_of(m, att), pos_of(m, def));
    let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
    let d = duel_sim::cl::max_f32(0.01, hypot(dx, dz));
    (dx / d, dz / d)
}

impl<'d> Scene<'d> {
    /// port: feedback.lisp SFX-ON — KEY at E's chest (pos + 1 m).
    pub(crate) fn sfx_on(&mut self, m: &Match, key: &'static str, e: Entity, gain: f32, pitch: f32) {
        let p = pos_of(m, e);
        self.sfx_at(key, p[0], p[1] + 1.0, p[2], gain, pitch);
    }
    /// port: audio.lisp SFX-AT — KEY at (X Y Z), heard from the camera as it stands now (the last drawing's).
    pub(crate) fn sfx_at(&mut self, key: &'static str, x: f32, y: f32, z: f32, gain: f32, pitch: f32) {
        let ear = crate::audio::play::ear(self.draw.camera.pos, self.draw.camera.forward);
        push_sound(&mut self.sounds, SoundReq::At { key, p: [x, y, z], ear, gain, pitch, jitter: true });
    }
    fn play(&mut self, key: &'static str, gain: f32) {
        push_sound(&mut self.sounds, SoundReq::Play { key, gain, pitch: 1.0 });
    }
    /// port: feedback.lisp STOP-HUM — the side's Breaker hum, if one runs.
    fn stop_hum(&mut self, m: &Match, e: Entity) {
        let i = m.fighter.get(e).map_or(0, |f| f.side as usize);
        if self.hums[i] {
            self.hums[i] = false;
            push_sound(&mut self.sounds, SoundReq::HumStop { side: i });
        }
    }
    /// E's model, when it has one (a fighter's: every event's subject).
    pub(crate) fn md(&mut self, e: Entity) -> Option<&mut crate::scene::Model<'d>> {
        self.models.iter_mut().find(|md| md.e == e)
    }
    /// port: draw.lisp SMEAR of E along its facing (the sim's yaw at the step).
    fn smear_fwd(&mut self, m: &Match, e: Entity) {
        let yaw = yaw_of(m, e);
        if let Some(md) = self.md(e) {
            smear(md, fwd_x(yaw), fwd_z(yaw));
        }
    }
    /// port: draw.lisp START-GHOST of E at the step (the sim's place and yaw; the joints of its last drawing).
    fn ghost(&mut self, m: &Match, e: Entity) {
        let (p, yaw) = (pos_of(m, e), yaw_of(m, e));
        if let Some(md) = self.md(e) {
            start_ghost(md, p, yaw);
        }
    }
    /// HF1 (docs/duel/DUEL_HITFEEL.md §3): both drawn models shake through the hitstop (the event's HS frames, or the global freeze
    /// when a hook made it longer): DEF along the hit (DX DZ) by the LOOK's amplitude (a cut, a heavy, a breaker or counter, a guard),
    /// a third of it upward when airborne; ATT by `*HF-VIB-ATT*` of it. None under reduced motion, nor in the step a cinematic starts
    /// (its placing holds).
    #[allow(clippy::too_many_arguments)]
    fn vib_hit(&mut self, m: &Match, att: Entity, def: Entity, dx: f32, dz: f32, hs: i64, look: &str) {
        if self.page.reduced_motion || m.cine.is_some() {
            return;
        }
        let kn = &self.fl.kn;
        let amp = match look {
            "counter" | "breaker" => kn.vib_big,
            "cut" => kn.vib_cut,
            "guard" => kn.vib_block,
            _ => kn.vib_heavy,
        };
        let (ka, secs) = (kn.vib_att, hs.max(m.time.hitstop) as f32 / 60.0);
        let up = if m.motion.get(def).is_some_and(|mo| !mo.grounded) { amp / 3.0 } else { 0.0 };
        let off = [amp * dx, up, amp * dz];
        if let Some(md) = self.md(def) {
            vibrate(md, off, secs);
        }
        if let Some(md) = self.md(att) {
            vibrate(md, off.map(|o| ka * o), secs);
        }
    }

    /// DUEL_HITFEEL §7 (B): start DEF's damage pose. The attacker's striker at the hit (his clip at the hit, at the sim's place: the
    /// step already advanced it) against DEF's last drawing; its motion since ATT's last drawing gives the side. Mid
    /// for a hazard's hit (the striker far off) or an airborne DEF. Held through the hitstop that runs (as HF1).
    #[allow(clippy::too_many_arguments)]
    fn dmg_hit(&mut self, m: &Match, att: Entity, def: Entity, hs: i64, counter: bool, dmg: i64, kind: &str) {
        use crate::draw::hurt;
        let (kn, data) = (&self.fl.kn, self.data);
        let (Some(a), Some(v)) = (self.models.iter().find(|md| md.e == att), self.models.iter().find(|md| md.e == def)) else { return };
        let Some(pr) = self.fl.props.iter().find(|q| q.0 == a.body).map(|q| &q.1) else { return };
        let b = &data.bodies[a.body];
        let pose = *a.anim.clone().eval(kn.key_ease); // (the clip at the hit, even when HOLD-POSE (just set) shows the drawing before)
        let (p, yaw) = (pos_of(m, att), yaw_of(m, att));
        let mut jm = [[0.0; 16]; crate::rig::NJ];
        crate::rig::pose_fk(&pose, pr, p[0], p[1], p[2], yaw, b.scale, b.hunch, &mut jm);
        let wlen = (!a.weapon.is_empty()).then(|| data.weapons[a.weapon].len);
        let (i, now, dist) = hurt::striker(&jm, wlen, [v.joints[0][12], v.joints[0][14]]);
        let prev = hurt::strikers(&a.joints, wlen)[i].unwrap_or(now);
        let mid = hurt::hazard_p(dist) || m.motion.get(def).is_some_and(|mo| !mo.grounded);
        let (height, side) = hurt::classify(now, prev, &v.joints, pos_of(m, def)[1], mid, &kn.dmg);
        let (k, hold) = (kn.dmg, hs.max(m.time.hitstop) as f32 / 60.0);
        if let Some(md) = self.md(def) {
            hurt::dmg_start(&mut md.dmg, height, side, hurt::tier(kind, counter, dmg), hold, &k);
        }
    }

    /// port: feedback.lisp SHOW-HIT.
    #[allow(clippy::too_many_arguments)]
    fn show_hit(&mut self, m: &Match, att: Entity, def: Entity, x: f32, y: f32, z: f32, hs: i64, counter: bool, dmg: i64, kind: &str) {
        let (dx, dz) = hit_dir(m, att, def);
        let look = if counter {
            "counter"
        } else {
            match kind {
                "breaker" => "breaker",
                "fire" => "fire",
                "bind" | "quick" => "cut",
                _ => "heavy",
            }
        };
        vfx_hit(&mut self.em(), x, y, z, look, dx, dz);
        // (STYLE_INKWASH §8: a heavy-look hit of a LIGHT swing, an NA or NS link, takes the light brush and the light slash marks)
        let light = look == "heavy" && super::vfx::swing_light_of(m, self.data, att);
        if matches!(look, "heavy" | "counter" | "breaker") {
            if let Some(md) = self.md(att) {
                hold_pose(md, 3.0);
            }
            if let Some(md) = self.md(def) {
                smear(md, dx, dz);
            }
        }
        let staged = m.cine.is_some(); // (the hit that starts a cinematic: its placing holds, HF1 / HF8 / HF9 skip it)
        if !staged {
            self.hf_brush(att, look, light, x, y, z);
        }
        self.hit_sound(m, def, x, y, z, kind, counter); // (DUEL_HITFEEL HF5 + HF6: audio/hit.rs)
        if let Some(md) = self.md(def) {
            hit_flash(md, duel_sim::cl::max_f32(0.06, hs as f32 / 60.0));
        }
        self.vib_hit(m, att, def, dx, dz, hs, look);
        hit_kick(&mut self.draw, dmg, kind == "breaker", dx, dz);
        if kind == "fire" {
            stage_mark(&mut self.em(), false, x, z, 0.8);
        } else if dmg >= 150 || kind == "breaker" {
            stage_mark(&mut self.em(), true, x, z, 0.9);
            stage_debris(&mut self.em(), x, z, 3, 1.0);
        }
        if !staged {
            let q = pos_of(m, def); // (STYLE_INKWASH §7: the slash marks out of the victim's back, from its axis at the hit's height)
            // (STYLE_OIL §7: the marks in the attacker's blade paint)
            let col = self.md(att).map(|md| md.weapon).and_then(|w| self.fl.ids.weapon_samples.get(w)).and_then(|ss| super::paint::blade_paint(ss));
            vfx_slash(&mut self.em(), [q[0], y, q[2]], dx, dz, slash_tier(if light { "cut" } else { look }), counter, col);
            super::splat::on_hit(&mut self.em(), x, y, z, dx, dz, look, dmg);
            self.dmg_hit(m, att, def, hs, counter, dmg, kind);
        }
        if counter {
            impact_frame(&mut self.draw, "manga", 2.0);
            self.announce("COUNTER", None, [0.82, 0.06, 0.11, 1.0], 0.6, true, None);
        }
    }

    /// port: feedback.lisp FEEDBACK-SYSTEM's arm for one event.
    pub(crate) fn feedback(&mut self, m: &Match, ev: &Event) {
        match *ev {
            Event::Swing { e, kind } => {
                if kind != "quick" {
                    self.smear_fwd(m, e); // (a heavy swing starts)
                }
                let key = if kind == "quick" { "whoosh-light" } else { kit_of(m, e).swing_sfx.as_deref().unwrap_or("whoosh-heavy") };
                self.sfx_on(m, key, e, 0.7, 1.0);
            }
            Event::Super { e } => {
                let k = self.fl.kn.super_flash / 60.0;
                if let Some(md) = self.md(e) {
                    md.sup = k;
                }
                self.sfx_on(m, "whoosh-heavy", e, 1.0, 0.7);
            }
            Event::Breaker { e } => {
                self.stop_hum(m, e);
                let i = m.fighter.get(e).map_or(0, |f| f.side as usize);
                self.hums[i] = true;
                push_sound(&mut self.sounds, SoundReq::HumStart { side: i, gain: 0.7 });
            }
            Event::BreakerEnd { e } => self.stop_hum(m, e),
            Event::Rush { e } => {
                let p = pos_of(m, e);
                vfx_kikon_rush(&mut self.em(), p[0], p[2]);
                self.smear_fwd(m, e);
                if let Some(md) = self.md(e) {
                    md.sup = 0.12;
                }
                self.sfx_on(m, "whoosh-heavy", e, 1.0, 0.6);
            }
            Event::RushDash { e } => {
                let Some(mv) = m.fighter.get(e).and_then(|f| f.mv).map(|id| duel_sim::fighter::mv(m, id)) else { return };
                let (p, yaw) = (pos_of(m, e), yaw_of(m, e));
                if let Some(sfx) = mv.params.sfx.as_deref() {
                    self.sfx_on(m, sfx, e, 1.0, 1.0);
                }
                vfx_rush_dash(&mut self.em(), p[0], p[2], fwd_x(yaw), fwd_z(yaw), mv.params.look.as_deref());
                if mv.params.look.as_deref() == Some("flash-step") {
                    self.ghost(m, e);
                }
            }
            Event::KikonFollow { att, .. } => {
                let p = pos_of(m, att);
                vfx_kikon_rush(&mut self.em(), p[0], p[2]);
                self.sfx_on(m, "whoosh-heavy", att, 1.0, 0.6);
                focus_lines(&mut self.draw, 10.0);
                let sub = if duel_sim::round::kikon_ready_p(m, att) { None } else { Some("GUARD IT!") };
                self.announce("KIKON", sub, [0.82, 0.06, 0.11, 1.0], 0.6, true, None);
            }
            Event::Hit { att, def, x, y, z, hs, counter, dmg, kind } => {
                self.show_hit(m, att, def, x, y, z, hs, counter, dmg, kind);
                self.duck_hit(m, def, dmg);
                if let Some(h) = self.fl.looks.of(m, att).hit_fx {
                    h(self, m, att, def, x, y, z, hs, counter, dmg, kind);
                }
            }
            Event::Blocked { att, def, x, y, z } => {
                let (dx, dz) = hit_dir(m, att, def);
                vfx_hit(&mut self.em(), x, y, z, "guard", dx, dz);
                self.vib_hit(m, att, def, dx, dz, m.knobs.hitstop_block, "guard");
                if duel_sim::fighter::passive_p(m, att, "pierce") {
                    vfx_hit(&mut self.em(), x + 0.7 * dx, y, z + 0.7 * dz, "cut", dx, dz);
                }
                self.sfx_at("clang", x, y, z, 1.0, 1.0);
            }
            Event::Armored { def, x, y, z } => {
                match self.fl.looks.of(m, def).armored_fx {
                    Some(h) => h(self, m, def, x, y, z),
                    None => vfx_hit(&mut self.em(), x, y, z, "reiatsu", 0.0, -1.0),
                }
                self.sfx_at("cut", x, y, z, 0.7, 1.0);
                if let Some(k) = kit_of(m, def).absorb_sfx.as_deref() {
                    self.sfx_on(m, k, def, 0.8, 1.0);
                }
            }
            Event::Parried { att, def, x, y, z } => {
                let (dx, dz) = hit_dir(m, att, def);
                vfx_ember(&mut self.em(), x, y, z, -dx, -dz, 1.3);
                self.sfx_at("clang", x, y, z, 1.0, 1.0);
                self.sfx_at("sizzle", x, y, z, 1.0, 1.0);
                shake(&mut self.draw, 0.12, 0.2);
                impact_frame(&mut self.draw, "ink", 1.0);
                self.announce("PARRY", None, [1.0, 0.55, 0.2, 1.0], 0.7, true, None);
            }
            Event::Refused { e, cmd } => {
                self.sfx_on(m, "clang", e, 0.35, 1.6);
                if cmd == duel_sim::fighter::Cmd::Sp {
                    self.hud.web.refused(m.fighter.get(e).expect("a fighter").side as usize); // (WEBHUD-REFUSED!: the HUD's cue)
                }
            }
            Event::SpBreak { def, .. } => self.hud.web.brk(m.fighter.get(def).expect("a fighter").side as usize), // (WEBHUD-BREAK!)
            Event::Absorbed { def, x, y, z } => {
                vfx_hit(&mut self.em(), x, y, z, "guard", 0.0, -1.0);
                self.sfx_at("cut", x, y, z, 0.7, 1.0);
                if let Some(k) = kit_of(m, def).absorb_sfx.as_deref()
                    && self.cos.rnd01() < 0.5
                {
                    self.sfx_on(m, k, def, 0.8, 1.0);
                }
            }
            Event::GuardCrush { att, def, x, y, z } => {
                let (dx, dz) = hit_dir(m, att, def);
                vfx_hit(&mut self.em(), x, y, z, "guard-crush", dx, dz);
                self.sfx_at("guard-break", x, y, z, 1.0, 1.2);
                self.sfx_at("clang", x, y, z, 1.0, 0.8);
                shake(&mut self.draw, 0.15, 0.25);
                impact_frame(&mut self.draw, "ink", 1.0);
                self.announce("GUARD CRUSH", None, [0.78, 0.83, 0.89, 1.0], 1.0, false, None);
            }
            Event::GuardBack { e } => {
                self.sfx_on(m, "clang", e, 0.5, 1.4);
                let side = m.fighter.get(e).map(|f| f.side as i32);
                self.announce("GUARD", None, [0.78, 0.83, 0.89, 1.0], 0.7, false, side);
            }
            Event::GuardBreak { att, def, x, y, z } => {
                let (dx, dz) = hit_dir(m, att, def);
                vfx_hit(&mut self.em(), x, y, z, "guard-break", dx, dz);
                self.sfx_at("guard-break", x, y, z, 1.0, 1.0);
                shake(&mut self.draw, 0.2, 0.3);
                self.fx.ui_flash = [1.0, 1.0, 1.0, 0.9, 50.0];
                stage_mark(&mut self.em(), true, x, z, 1.1);
                stage_debris(&mut self.em(), x, z, 4, 1.0);
                self.announce("GUARD BREAK", None, [1.0; 4], 1.0, false, None);
            }
            Event::StanceBreak { att, def, x, y, z } => {
                let (dx, dz) = hit_dir(m, att, def);
                vfx_hit(&mut self.em(), x, y, z, "guard-break", dx, dz);
                self.sfx_at("guard-break", x, y, z, 1.0, 1.0);
                self.announce("BROKEN", None, [1.0; 4], 0.9, true, None);
            }
            Event::Clash { x, y, z } => {
                vfx_hit(&mut self.em(), x, y, z, "clash", 0.0, -1.0);
                self.sfx_at("clash", x, y, z, 1.0, 1.0);
                shake(&mut self.draw, 0.25, 0.3);
                stage_mark(&mut self.em(), true, x, z, 1.2);
                stage_debris(&mut self.em(), x, z, 4, 1.0);
                impact_frame(&mut self.draw, "ink", 2.0);
                self.focus(20.0, Some([x, y, z]));
                self.announce("CLASH", None, [1.0; 4], 0.9, false, None);
            }
            Event::HazardCut { x, y, z } => {
                vfx_hit(&mut self.em(), x, y, z, "heavy", 0.0, -1.0);
                self.sfx_at("cut-heavy", x, y, z, 1.0, 1.0);
            }
            Event::Step { e } => {
                let p = pos_of(m, e);
                let v = m.motion.get(e).map_or([0.0; 3], |mo| mo.kb);
                let l = hypot(v[0], v[2]);
                let yaw = yaw_of(m, e);
                let (dx, dz) = if l > 1e-4 { (v[0] / l, v[2] / l) } else { (fwd_x(yaw), fwd_z(yaw)) };
                vfx_step_dust(&mut self.em(), p[0], p[2], -dx, -dz);
                if let Some(md) = self.md(e) {
                    smear(md, dx, dz);
                }
                self.sfx_on(m, "step", e, 0.6, 1.0);
                let leap = self.data.clips.get("ke-b-step-b");
                if self.model(e).and_then(|md| md.anim.clip).zip(leap).is_some_and(|(a, b)| std::ptr::eq(a, b)) {
                    if let Some(md) = self.md(e) {
                        face_beat(md, Face::Shout, 0.4, false);
                    }
                    self.sfx_on(m, "oni-roar", e, 1.0, 1.0);
                }
            }
            Event::HohoOut { e, x, z } => {
                let yaw = yaw_of(m, e);
                vfx_hoho(&mut self.em(), x, 1.0, z, false, fwd_x(yaw), fwd_z(yaw));
                self.ghost(m, e);
                self.sfx_on(m, "hoho-out", e, 1.0, 1.0);
            }
            Event::HohoIn { e, x, z } => {
                let yaw = yaw_of(m, e);
                vfx_hoho(&mut self.em(), x, 1.0, z, true, fwd_x(yaw), fwd_z(yaw));
                self.sfx_on(m, "hoho-in", e, 1.0, 1.0);
            }
            Event::Perfect { .. } => {
                self.play("perfect", 1.0);
                self.draw.cam.punch_t = 0.5;
                self.announce("PERFECT", None, [1.0; 4], 0.9, false, None);
            }
            Event::Burst { e, mode, .. } => {
                let p = pos_of(m, e);
                vfx_burst(&mut self.em(), p[0], p[1], p[2], match mode { Burst::White => 0, Burst::Blue => 1, _ => 2 });
                self.sfx_on(m, "clash", e, 1.0, if mode == Burst::White { 0.9 } else { 0.7 });
                self.sfx_on(m, "hoho-in", e, 1.0, 1.0);
                shake(&mut self.draw, 0.15, 0.25);
                // port: vfx.lisp BURST-NAME / BURST-COLOR (`*c-burst-white*` …)
                let (name, col) = match mode {
                    Burst::White => ("SOUL REVERSE", [0.95, 0.96, 1.0, 1.0]),
                    Burst::Blue => ("BURST REVERSE", [0.4, 0.66, 1.0, 1.0]),
                    _ => ("CHAIN REVERSE", [1.0, 0.58, 0.18, 1.0]),
                };
                self.announce(name, None, col, 1.0, true, None);
            }
            Event::BurstEnd { e } => self.sfx_on(m, "hoho-out", e, 0.5, 0.8),
            Event::Launch { e } => self.sfx_on(m, "launch", e, 0.8, 1.0),
            Event::Land { e } => {
                self.sfx_on(m, "land", e, 1.0, 1.0);
                let p = pos_of(m, e);
                // STYLE_INKWASH §7: :land is only a launched fighter's knockdown (fighter/states.rs air_step), so its grey puffs are a
                // hit's mist: the ring stays, the puffs go.
                vfx_shockwave(&mut self.em(), p[0], p[2], 1.2, PAL_DUST, false);
                stage_mark(&mut self.em(), true, p[0], p[2], 0.6);
                stage_debris(&mut self.em(), p[0], p[2], 2, 0.6);
            }
            Event::Konpaku { victim, lost } => {
                // port: hud.lisp PIPS-SHATTER (the glass burst at ACTOR-POINT 1.6, its sound)
                let p = pos_of(m, victim);
                vfx_konpaku_shatter(&mut self.em(), p[0], p[1] + 1.6, p[2], lost.max(0) as usize);
                self.play("konpaku-shatter", 1.0);
            }
            Event::Kikon { att, .. } => {
                self.ko_negative(m);
                self.play("bell", 1.0);
                if let Some(md) = self.md(att) {
                    md.sup = 0.15;
                }
            }
            Event::SoulBreak { .. } => self.ko_negative(m),
            Event::Bankai { .. } => {}
            Event::Hellfire { e } => {
                // port: feedback.lisp FEEDBACK-SYSTEM :hellfire — a FIRE shockwave (VFX-SHOCKWAVE's :rgb (1 0.5 0.15)), the shake, a scorch
                let p = pos_of(m, e);
                vfx_shockwave(&mut self.em(), p[0], p[2], 6.0, super::shapes::PAL_FIRE, true);
                shake(&mut self.draw, 0.2, 0.4);
                stage_mark(&mut self.em(), false, p[0], p[2], 2.0);
            }
            Event::Rung { e, up } => {
                // port: feedback.lisp FEEDBACK-SYSTEM :rung — a cup up: TIER-UP and RYOTE (small, on his side). Only FORCE-SPECIAL 65 emits
                // it, up, in his Shikai; the cup down's smoke and TSUMANNEE and :nomihose's manga page need what no command makes now.
                assert!(up, "feedback :rung down: no command emits it");
                self.sfx_on(m, "tier-up", e, 1.0, 1.0);
                let side = m.fighter.get(e).map_or(0, |f| f.side as i32);
                self.announce("RYOTE", None, [1.0, 0.85, 0.25, 1.0], 0.8, true, Some(side));
            }
            Event::Awaken { e } => self.sfx_on(m, "awaken-boom", e, 1.0, 1.0),
            Event::Form { e, .. } => {
                if let Some(c) = duel_sim::fighter::kit_of(m, e).callout.as_deref() {
                    self.announce(c, None, [1.0, 0.5, 0.15, 1.0], 1.0, true, None);
                }
            }
            Event::Evolution { e } => {
                self.play("evolution", 1.0);
                let side = m.fighter.get(e).map(|f| f.side as i32);
                self.announce("EVOLUTION", None, [1.0, 0.85, 0.3, 1.0], 1.0, true, side);
            }
            Event::Sfx { key, e } => self.sfx_on(m, key, e, 1.0, 1.0),
            Event::GroundScar { x, z, yaw, ds, n, r } => {
                // port: feedback.lisp GROUND-SCAR
                for &d in &ds[..n as usize] {
                    let (mx, mz) = (x + d * fwd_x(yaw), z + d * fwd_z(yaw));
                    stage_mark(&mut self.em(), true, mx, mz, r);
                    stage_debris(&mut self.em(), mx, mz, 3, 1.0);
                }
            }
            Event::Reset => {
                self.play("bell", 0.6);
                self.fx.stage.clear_marks();
            }
            Event::KenBkBurst { e, kind } => self.ken_bk_burst(m, e, kind),
        }
    }

    /// HF4 (DUEL_HITFEEL): the hit that ends the match (its Kikon or Soul Break's cinematic goes on to MATCH-OVER) gets the
    /// negative frame, 2 frames, over the cinematic's frame-0 forms (they ran in the sink's first pass).
    fn ko_negative(&mut self, m: &Match) {
        if matches!(m.cine.as_ref().and_then(|c| c.after), Some(duel_sim::cine::After::MatchOver(_))) {
            impact_frame(&mut self.draw, "negative", 2.0);
        }
    }

    /// FEEDBACK-SYSTEM's :ken-bk-burst arm (Kenpachi's special AS, DUEL_KEN_V3 §30).
    fn ken_bk_burst(&mut self, m: &Match, e: Entity, kind: &'static str) {
        let (p, yaw) = (pos_of(m, e), yaw_of(m, e));
        let ahead = (p[0] + 2.2 * fwd_x(yaw), p[2] + 2.2 * fwd_z(yaw));
        match kind {
            "bankai" => {
                vfx_ken_bk_burst(&mut self.em(), p[0], p[2], true);
                vfx_shockwave(&mut self.em(), p[0], p[2], 7.0, PAL_BLOOD, true);
                impact_frame(&mut self.draw, "red", 6.0);
                self.sfx_on(m, "awaken-boom", e, 1.0, 1.0);
                self.sfx_on(m, "oni-roar", e, 1.0, 1.0);
                self.sfx_on(m, "explode", e, 0.7, 1.0);
                shake(&mut self.draw, 0.45, 0.6);
            }
            "chigiri-draw" => {
                impact_frame(&mut self.draw, "ink", 1.0);
                self.sfx_on(m, "rift-open", e, 1.0, 1.0);
            }
            "chigiri-still" => {
                let f = self.data.tuning["*CHIGIRI-STILL-FRAMES*"].as_f64().expect("tuning *CHIGIRI-STILL-FRAMES*") as f32;
                impact_frame(&mut self.draw, "manga", f);
            }
            "chigiri-quake" => {
                self.sfx_on(m, "awaken-rise", e, 1.0, 1.0);
                self.sfx_on(m, "rift-open", e, 1.2, 1.0);
                shake(&mut self.draw, 0.15, 0.12);
            }
            "chigiri" => {
                vfx_ken_bk_burst(&mut self.em(), p[0], p[2], true);
                impact_frame(&mut self.draw, "red", 10.0);
                self.sfx_on(m, "oni-roar", e, 1.0, 1.0);
                self.sfx_on(m, "konpaku-shatter", e, 1.0, 1.0);
                self.sfx_on(m, "rift-cut", e, 1.0, 1.0);
                shake(&mut self.draw, 0.35, 0.5);
            }
            "tategoto-cut" => {
                vfx_ken_tategoto_cut(&mut self.em(), ahead.0, ahead.1);
                self.sfx_on(m, "rift-cut", e, 1.0, 1.0);
                self.sfx_on(m, "kikon-slash", e, 0.8, 1.0);
                shake(&mut self.draw, 0.35, 0.45);
            }
            _ => {
                vfx_ken_bk_burst(&mut self.em(), ahead.0, ahead.1, false);
                self.sfx_on(m, "ground-crack", e, 1.0, 1.0);
                self.sfx_on(m, "kikon-slash", e, 0.7, 1.0);
                self.sfx_on(m, "rift-open", e, 1.0, 1.0);
                shake(&mut self.draw, 0.3, 0.4);
            }
        }
    }
}

/// port: ken-art.lisp VFX-KEN-BK-BURST — CHIGIRI: 28 white and BLOOD shards round (x z), a white ring; else (TATE-GOTO) 12 and a
/// DUST ring; a light.
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
pub fn vfx_ken_bk_burst(c: &mut Em, x: f32, z: f32, chigiri: bool) {
    let n = if chigiri { 28 } else { 12 };
    for i in 0..n {
        let a = c.rr(0.0, 6.2832);
        let sp = c.rr(3.0, 7.0);
        let r = c.rr(0.6, 2.4);
        let (ca, sa) = (f_cos(a), f_sin(a));
        let y = c.rr(0.4, 2.4);
        let vy = c.rr(0.5, 4.0);
        let l = c.rr(0.5, 0.9);
        let s = c.rr(0.12, 0.26);
        let pal = if i % 3 == 0 { INK_BLOOD } else { INK_CORE }; // (STYLE_INKWASH: blood red and ink, each with its rim)
        c.fx.emit_a(P_T_SHARD, x + r * ca, y, z + r * sa, sp * ca, vy, sp * sa, l, s, 7.0, 0.05, 0.0, 0.0, pal);
    }
    vfx_shockwave(c, x, z, if chigiri { 4.5 } else { 3.0 }, if chigiri { PAL_HIT } else { PAL_DUST }, true);
    super::vfx::flash_light(c, x, 1.4, z, 1.0, 0.95, 0.9);
}

/// port: ken-art.lisp VFX-KEN-TATEGOTO-CUT — the heavy white hit, the INK gash stood up from the floor, 14 shards, a light.
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
pub fn vfx_ken_tategoto_cut(c: &mut Em, x: f32, z: f32) {
    vfx_hit(c, x, 1.2, z, "heavy", 0.0, -1.0);
    stamp(c, Kind::Gash, x, 0.2, z, 0.0, 1.0, 0.0, 5.5, 0.0);
    for i in 0..14 {
        let a = c.rr(0.0, 6.2832);
        let sp = c.rr(2.5, 6.0);
        let y = c.rr(0.3, 3.0);
        let vy = c.rr(0.5, 3.5);
        let l = c.rr(0.5, 0.9);
        let s = c.rr(0.12, 0.24);
        let pal = if i % 3 == 0 { INK_BLOOD } else { INK_CORE }; // (STYLE_INKWASH: blood red and ink, each with its rim)
        c.fx.emit_a(P_T_SHARD, x, y, z, sp * f_cos(a), vy, sp * f_sin(a), l, s, 7.0, 0.05, 0.0, 0.0, pal);
    }
    super::vfx::flash_light(c, x, 1.4, z, 1.0, 0.95, 0.9);
}
