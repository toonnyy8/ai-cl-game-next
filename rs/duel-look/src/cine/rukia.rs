//! Rukia's cinematic's look: RU-HAKKA-CINE, the Bankai's release (docs/research/rukia-awaken-anim/hakka-cine.md, DUEL_RUKIA_CORE §18 R21).
//! Its AT forms are the shots, clips, caption, flashes and sounds; its DURING forms the camera moves and the effects, built from the
//! existing fx primitives only (0 allocations). The sim side only stages the pair (`duel_sim::rukia::cine`, ran first).
//! Deferred, not built yet (each is the storyboard's own): RU-HAKKA-BREATH's mouth mist, RU-HAKKA-RIME up the blade, the closed-eyes
//! `Face::Closed`, RU-HAKKA-GATHER's crystals as shards (stars stand in), the rime on him, the long ice blade W1 `ru-hakka-blade` (the white-out swaps
//! in `ru-ice` (1.34 m); a line stands in for the blade's growth), the ribbons' updraft, the clip
//! `ru-hakka-slide` (`ru-hakka` stands in) and the entry clip `ru-hakka-in`'s f0-11 (`ru-s-stance-3` stands in).
use super::during;
use crate::draw::FrameOut;
use crate::fx::shapes::{f_clamp, fx_disc, fx_line, fx_star, fx_wall, tring, PAL_ASH, PAL_HIT, PAL_STEEL};
use crate::fx::Mode;
use crate::scene::Scene;
use duel_sim::ecs::Entity;
use duel_sim::fighter::{pos_of, yaw_of};
use duel_sim::math::{f_cos, f_sin, fwd_x, fwd_z, hypot};
use duel_sim::rukia::cine::RuCine;
use duel_sim::state::Match;

const TAU: f32 = std::f32::consts::TAU;
/// The release's beats (frames): the eyes open, the gather, the white-out, the bloom, the pillar, the blade, the still.
const OPEN: i64 = 30;
const GATHER: i64 = 36;
const WHITE: i64 = 46;
const BLOOM: i64 = 50;
const PILLAR: i64 = 90;
const BLADE: i64 = 126;
const STILL: i64 = 156;

/// A smooth 0..1 ease-out.
fn ease(u: f32) -> f32 {
    1.0 - (1.0 - f_clamp(u, 0.0, 1.0)).powi(2)
}

impl<'d> Scene<'d> {
    /// Her scripts' step-mode look forms at frame CF.
    pub(crate) fn rukia_at(&mut self, m: &Match, k: RuCine, cf: i64, a: Entity, v: Entity) {
        match k {
            RuCine::Hakka => self.ru_hakka_at(m, cf, a, v),
        }
    }

    /// Her scripts' draw-mode look forms at frame CF.
    pub(crate) fn rukia_during(&mut self, m: &Match, k: RuCine, cf: i64, a: Entity, v: Entity, out: &mut FrameOut) {
        match k {
            RuCine::Hakka => self.ru_hakka_during(m, cf, a, v, out),
        }
    }

    /// RU-HAKKA-CINE's AT forms (the beat table). She keeps the Shikai's body and blade until the white-out, where the Bankai's `rukia-bankai` and `ru-ice` replace them (`set_form` ran first).
    fn ru_hakka_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.set_body(a, "rukia");
                self.set_weapon(a, "sode-no-shirayuki");
                self.lens(40.0, 0.0);
                self.clip(m, a, "ru-s-stance-3", 0.0, 1.0, 0.0);
                self.clip(m, v, Self::stance(m, v), 0.0, 1.0, 0.0);
                self.silence(30.0);
            }
            18 => self.sfx("freeze", 0.5, 0.4),
            OPEN => {
                self.shot_on(m, a, 0.0, 0.55, 1.5, 1.48, 0.0, 0.0);
                self.lens(30.0, 0.0);
            }
            GATHER => {
                self.shot_on(m, a, 10.0, 3.0, 0.5, 1.4, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.sfx("awaken-rise", 1.3, 1.0);
            }
            WHITE => {
                self.set_body(a, "rukia-bankai");
                self.set_weapon(a, "ru-ice");
                self.ui_flash(1.0, 1.0, 1.0, 1.0, 0.0);
                self.sfx("awaken-boom", 1.0, 1.0);
                self.silence(24.0);
            }
            BLOOM => {
                self.ui_flash(1.0, 1.0, 1.0, 1.0, 12.0);
                self.impact("ink", 2.0);
                self.lens(50.0, 0.0);
                self.sfx("freeze", 0.8, 1.0);
            }
            56 => self.sfx("ground-crack", 1.0, 0.5),
            62 => self.sfx("freeze", 1.0, 1.0),
            72 => self.sfx("freeze", 1.2, 1.0),
            82 => self.sfx("freeze", 1.4, 1.0),
            PILLAR => {
                self.silhouette_black(a);
                self.lens(60.0, 0.0);
                self.sfx("awaken-rise", 0.7, 1.0);
            }
            106 => {
                self.sfx("awaken-boom", 0.8, 1.0);
                self.shake(0.2, 0.4);
            }
            BLADE => {
                self.unsilhouette();
                self.clip(m, a, "ru-hakka", 6.0, 1.0, 0.0);
                if self.portrait_p() {
                    self.shot_on(m, a, -160.0, 2.4, 1.5, 1.3, 0.0, 0.0);
                } else {
                    self.shot_on(m, a, -75.0, 2.2, 1.3, 1.25, 0.6, 0.0);
                }
                self.lens(45.0, 0.0);
            }
            140 => {
                let mut b = self.bcap("卍解");
                (b.kanji2, b.reading, b.sub, b.side, b.ink, b.hanko) = (Some("白霞罸"), Some("BANKAI"), Some("HAKKA NO TOGAME"), 1, true, false); // (no seal: the only one drawn is 鬼, not hers)
                self.caption(b);
            }
            146 => self.sfx("freeze", 1.6, 1.0),
            STILL => {
                self.clip(m, a, Self::stance(m, a), 12.0, 1.0, 0.0);
                let (p, q) = (pos_of(m, a), pos_of(m, v));
                let d = hypot(q[0] - p[0], q[2] - p[2]);
                if self.portrait_p() {
                    self.shot_on(m, a, 160.0, 4.0, 1.6, 1.2, 3.0, 0.0);
                } else {
                    self.shot_on(m, a, 30.0, 3.0 + 0.6 * d, 1.4, 1.2, 0.5 * d, -(1.0 + 0.3 * d));
                }
                self.lens(44.0, 0.0);
            }
            180 => self.caption_exit(),
            _ => {}
        }
    }

    /// RU-HAKKA-CINE's DURING forms: the camera moves (0-30 push-in, 50-90 crane, 90-126 tilt) and the effects.
    fn ru_hakka_during(&mut self, m: &Match, cf: i64, a: Entity, v: Entity, out: &mut FrameOut) {
        let (p, q, yaw) = (pos_of(m, a), pos_of(m, v), yaw_of(m, a));
        let (fx, fz) = (fwd_x(yaw), fwd_z(yaw));
        if let Some(u) = during(cf, 0, OPEN) {
            self.shot_on(m, a, 20.0, 1.3 - 0.2 * u, 1.55, 1.45, 0.0, 0.0);
            self.draw.post.grade_desat = 0.4 * u;
        }
        if during(cf, OPEN, WHITE).is_some() {
            self.draw.post.grade_desat = 0.4;
        }
        if during(cf, OPEN, GATHER).is_some() {
            // an ice-blue glint at each eye
            let k = 1.0 - (cf - OPEN) as f32 / 6.0;
            let c = &mut self.ctx(out);
            for s in [-1.0f32, 1.0] {
                fx_star(c, p[0] + 0.1 * fx - s * 0.045 * fz, 1.5, p[2] + 0.1 * fz + s * 0.045 * fx, 0.01, 0.07, 4, 0.0, 0.0, 0.0, 0.0, 3.0, PAL_HIT, k, 0.02);
            }
        }
        if let Some(u) = during(cf, GATHER, WHITE) {
            // snow crystals spiral in from 3 m to the blade, the white builds
            self.ui_flash(1.0, 1.0, 1.0, 0.6 * u, 0.0);
            let c = &mut self.ctx(out);
            for i in 0..12 {
                let r = 3.0 * (1.0 - u) + 0.2;
                let th = i as f32 * TAU / 12.0 + 4.0 * u;
                fx_star(c, p[0] + r * f_cos(th), 0.5 + 1.0 * u + 0.05 * i as f32, p[2] + r * f_sin(th), 0.02, 0.06, 4, th, 0.0, 0.0, 0.0, 5.0 + i as f32, PAL_HIT, 0.9, 0.02);
            }
        }
        if during(cf, BLOOM, PILLAR).is_some() {
            // a high crane over the plaza; her -> him runs up the screen
            let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
            let d = hypot(dx, dz).max(1.0);
            let (ux, uz) = (dx / d, dz / d);
            self.cine_cam(p[0] - 2.5 * ux, 11.0, p[2] - 2.5 * uz, 0.5 * (p[0] + q[0]), 0.0, 0.5 * (p[2] + q[2]));
        }
        if cf >= BLOOM {
            self.ru_bloom(m, cf, a, v, out);
        }
        if let Some(u) = during(cf, PILLAR, BLADE) {
            self.shot_on(m, a, 90.0, 7.0, 0.3, 1.2 + 10.8 * f_clamp(u * 36.0 / 30.0, 0.0, 1.0), 0.0, 0.0);
        }
        if (BLADE..180).contains(&cf) {
            // the ice blade pushed out toward him: the Shikai's blade reaching on (a line stands in for W1)
            let u = f_clamp((cf - BLADE) as f32 / 20.0, 0.0, 1.0);
            let (x0, z0) = (p[0] + 0.5 * fx, p[2] + 0.5 * fz);
            let c = &mut self.ctx(out);
            fx_line(c, [x0, 1.3, z0], [x0 + 1.6 * ease(u) * fx, 1.3, z0 + 1.6 * ease(u) * fz], 0.05, 0.8, 0.95, 1.0, 0.9, Mode::Add, 0.02, 0.5);
        }
    }

    /// The bloom, the pillar and the lake (cf 50 on): a six-armed snowflake on the plaza from her feet, a column to the sky, mist that
    /// stays at ankle height.
    fn ru_bloom(&mut self, m: &Match, cf: i64, a: Entity, v: Entity, out: &mut FrameOut) {
        let (p, q) = (pos_of(m, a), pos_of(m, v));
        let base = (q[2] - p[2]).atan2(q[0] - p[0]); // one arm runs under him
        let r = 7.0 * ease((cf - BLOOM) as f32 / 40.0);
        let fade = if cf >= 156 { 0.55 } else { 0.9 };
        let c = &mut self.ctx(out);
        for k in 0..6 {
            let th = base + k as f32 * TAU / 6.0;
            let (ax, az) = (f_cos(th), f_sin(th));
            fx_line(c, [p[0], 0.06, p[2]], [p[0] + r * ax, 0.06, p[2] + r * az], 0.14, 0.8, 0.95, 1.0, fade, Mode::Add, 0.04, 0.4 * fade);
            for br in [2.0f32, 4.0, 6.0] {
                if r > br {
                    let n = 0.35 * (r - br).min(1.0) * (1.0 + 0.4 * (6.0 - br) / 4.0);
                    for s in [-1.0f32, 1.0] {
                        let bt = th + s * std::f32::consts::FRAC_PI_3;
                        let (bx, bz) = (p[0] + br * ax, p[2] + br * az);
                        fx_line(c, [bx, 0.06, bz], [bx + n * f_cos(bt) * 2.0, 0.06, bz + n * f_sin(bt) * 2.0], 0.09, 0.8, 0.95, 1.0, 0.8 * fade, Mode::Add, 0.03, 0.3);
                    }
                }
            }
        }
        // the lake: mist rings under the arms at 0.2 m, ankle high once the pillar is done
        tring(c, p[0], 0.2, p[2], r, 0.35, PAL_ASH, 0.5 * fade, 81.0, 36);
        tring(c, p[0], 0.1, p[2], 0.6 * r, 0.3, PAL_STEEL, 0.4 * fade, 83.0, 28);
        if (80..156).contains(&cf) {
            // rime on his feet as an arm passes under him
            fx_disc(c, q[0], 0.15, q[2], 0.5, 0.1, 85.0, PAL_HIT, 0.5, 0.05);
        }
        if (PILLAR..180).contains(&cf) {
            // the pillar: r 1.6 to 30 m in 16 f, thinning to a strand from f126; the disc of mist at 26 m from f106
            let rise = f_clamp((cf - PILLAR) as f32 / 16.0, 0.0, 1.0);
            let (rr, k) = if cf >= BLADE { (1.6 - 1.45 * f_clamp((cf - BLADE) as f32 / 30.0, 0.0, 1.0), 0.8 - 0.8 * f_clamp((cf - 150) as f32 / 30.0, 0.0, 1.0)) } else { (1.6, 0.8) };
            let mut xs = [0.0f32; 13];
            let mut zs = [0.0f32; 13];
            for i in 0..=12 {
                let t = i as f32 * TAU / 12.0;
                (xs[i], zs[i]) = (p[0] + rr * f_cos(t), p[2] + rr * f_sin(t));
            }
            fx_wall(c, &xs, &zs, 13, 30.0 * rise, 6, 0.12, 91.0, PAL_STEEL, k);
            if cf >= 106 {
                let dr = 9.0 * ease((cf - 106) as f32 / 20.0);
                tring(c, p[0], 26.0, p[2], dr, 0.5, PAL_ASH, k, 93.0, 36);
            }
        }
        if cf >= PILLAR {
            // snow starts falling and drifts on
            let k = f_clamp((cf - PILLAR) as f32 / 12.0, 0.0, 1.0);
            for i in 0..24 {
                let (th, rad) = (i as f32 * 2.4, 1.0 + (i % 7) as f32 * 0.9);
                let y = 14.0 - (0.06 * (cf - PILLAR) as f32 + 0.9 * (i % 9) as f32) % 14.0;
                fx_star(c, p[0] + rad * f_cos(th), y, p[2] + rad * f_sin(th), 0.02, 0.05, 4, th, 0.0, 0.0, 0.0, 95.0 + i as f32, PAL_HIT, 0.8 * k, 0.02);
            }
        }
    }
}
