//! port: Ichigo's cinematics' looks (ichigo-look.lisp): the AT and DURING look forms of his eight DEFCINEs and the looks they call (the
//! Cero's orb, thread, hook, flame and ring; the phantom charges; the black C; the split; the blood chains). The forms that move an actor
//! (FACE-EACH-OTHER, 血鎖's reel-in) are `duel_sim::ichigo::cine`; these run after them (ruling R9).
use super::{during, Card};
use crate::draw::FrameOut;
use crate::fx::paint::Paints;
use crate::fx::shapes::{fx_line, Toon, PAL_ASH, PAL_INK, PAL_REIATSU};
use crate::fx::stamps::vfx_shockwave;
use crate::fx::vfx::t_blob;
use crate::fx::{Ctx, Mode};
use crate::rig::{body_weapon_point, joint_index, joint_point};
use crate::scene::Scene;
use duel_sim::cl::{max_f32, min_f32};
use duel_sim::ecs::Entity;
use duel_sim::fighter::{pos_of, yaw_of};
use duel_sim::ichigo::cine::IcCine;
use duel_sim::math::{deg, dir_yaw, f_abs, f_cos, f_sin, fwd_x, fwd_z, hypot};
use duel_sim::state::Match;

const BLOOD_RIM: [f32; 3] = [0.82, 0.06, 0.11];
/// ichigo-look.lisp +IC-GOLD+, +IC-CERO-CORE+.
const GOLD: [f32; 3] = [1.0, 0.76, 0.23];
const CERO_CORE: [f32; 3] = [0.35, 0.04, 0.06];

/// FX-LINE with its keyword defaults (:mode :add, end width and alpha the start's).
fn line(c: &mut Ctx, p0: [f32; 3], p1: [f32; 3], w: f32, rgb: [f32; 3], a: f32) {
    fx_line(c, p0, p1, w, rgb[0], rgb[1], rgb[2], a, Mode::Add, w, a);
}

/// FX-LINE :mode :alpha.
fn line_a(c: &mut Ctx, p0: [f32; 3], p1: [f32; 3], w: f32, rgb: [f32; 3], a: f32) {
    fx_line(c, p0, p1, w, rgb[0], rgb[1], rgb[2], a, Mode::Alpha, w, a);
}

/// port: ichigo-look.lisp IC-LINE-FROM — A's feet, the unit vector to V, the distance (at least 0.5 m).
fn line_from(m: &Match, a: Entity, v: Entity) -> (f32, f32, f32, f32, f32) {
    let (p, q) = (pos_of(m, a), pos_of(m, v));
    let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
    let d = max_f32(0.5, hypot(dx, dz));
    (p[0], p[2], dx / d, dz / d, d)
}

impl<'d> Scene<'d> {
    /// port: ichigo-look.lisp IC-JOINT — the world point of E's joint J at the local offset L (its last drawn joints).
    fn ic_joint(&self, e: Entity, j: usize, l: [f32; 3]) -> [f32; 3] {
        self.model(e).map_or([0.0; 3], |md| joint_point(&md.joints[j], l))
    }

    /// port: ichigo-look.lisp IC-BLADE — E's held blade's base and tip (BODY-WEAPON-BASE / -TIP of its model's weapon, or WEAPON).
    fn ic_blade(&self, e: Entity, weapon: Option<&str>) -> ([f32; 3], [f32; 3]) {
        let Some(md) = self.model(e) else { return ([0.0; 3], [0.0; 3]) };
        let wd = &self.data.weapons[weapon.unwrap_or(md.weapon)];
        (body_weapon_point(&md.joints, wd.base), body_weapon_point(&md.joints, wd.len))
    }

    /// `(setf (model-hide (model e)) (hide-set TAGS))` for a set no kit lists (`Model.hide_x`).
    fn hide_set(&mut self, e: Entity, tags: &'static [&'static str]) {
        if let Some(md) = self.model_mut(e) {
            (md.hide, md.hide_x) = (&[], tags);
        }
    }

    /// Ichigo's scripts' step-mode look forms at frame CF.
    pub(crate) fn ichigo_at(&mut self, m: &Match, k: IcCine, cf: i64, a: Entity, v: Entity) {
        match k {
            IcCine::Kikon => self.ic_kikon_at(m, cf, a, v),
            IcCine::KessaKikon => self.ic_kessa_kikon_at(m, cf, a, v),
            IcCine::Haste => self.ic_haste_at(m, cf, a, v),
            IcCine::KessaGetsuga => self.ic_getsuga_at(m, cf, a, v),
            IcCine::HeavyKikon => self.ic_heavy_at(m, cf, a, v),
            IcCine::RushKikon => self.ic_rush_at(m, cf, a, v),
            IcCine::ChainKikon => self.ic_chain_at(m, cf, a, v),
            IcCine::Kessa => self.ic_kessa_at(m, cf, a, v),
            IcCine::Flame | IcCine::Clip | IcCine::Pose if cf == 0 => self.ic_preview_at(m, k, a, v),
            IcCine::Flame | IcCine::Clip | IcCine::Pose => {}
        }
    }

    /// port: ichigo-look.lisp IC-FLAME-CINE / IC-CLIP-CINE / IC-POSE-CINE's frame 0 after FACE-EACH-OTHER (the debug previews, 86130 /
    /// 86140+ / 74990+): a white card, the camera 90 deg round KESSA 9 m off (the flame) or at `*ic-pose-ang*` 4.2 m (the clip) / 3.6 m
    /// (a pose, no card), lens 42; the flame plays K1's swing, the clip stills hold `*ic-clip-test*` at frame `*ic-clip-t*`, the victim
    /// stands in his Kikon pose.
    fn ic_preview_at(&mut self, m: &Match, k: IcCine, a: Entity, v: Entity) {
        let ic = self.dbg.ic;
        if k != IcCine::Pose {
            self.card(Some(Card::White), None);
        }
        match k {
            IcCine::Flame => self.shot_on(m, a, 90.0, 9.0, 1.4, 1.2, 0.0, 0.0),
            IcCine::Clip => self.shot_on(m, a, ic.pose_ang, 4.2, 1.1, 1.0, 0.0, 0.0),
            _ => self.shot_on(m, a, ic.pose_ang, 3.6, 1.1, 1.0, 0.0, 0.0),
        }
        self.lens(42.0, 0.0);
        match k {
            IcCine::Flame => self.clip(m, a, "ic-k-f1", 0.0, 1.0, 0.0),
            IcCine::Clip => self.clip(m, a, ic.clip_test, 0.0, 0.0, ic.clip_t as f32 / 60.0),
            _ => return,
        }
        self.clip(m, v, "sh-kikon-victim", 0.0, 1.0, 0.0);
    }

    /// port: ichigo-look.lisp IC-FLAME-PREVIEW — the preview's Getsuga at frame CF of its loop (90 f): gathering on the blade (to f14),
    /// thrown (f14-24), flying on and thinning out; a violet light on it.
    fn ic_flame_preview(&mut self, m: &Match, e: Entity, cf: i64, out: &mut FrameOut) {
        let (p, yaw) = (pos_of(m, e), yaw_of(m, e));
        let (fx, fz, cf) = (fwd_x(yaw), fwd_z(yaw), cf as f32);
        let g = max_f32(0.0, cf - 14.0);
        let k = min_f32(1.0, g / 6.0) * (1.0 - min_f32(1.0, max_f32(0.0, cf - 62.0) / 24.0));
        let (r, d) = (0.5 + min_f32(0.9, 0.05 * g), 0.9 + min_f32(1.7, 0.06 * g));
        if k > 0.01 {
            let c = &mut self.ctx(out);
            let (x, z) = (p[0] + d * fx, p[2] + d * fz);
            ic_flame_sheets(c, x, 1.35, z, yaw, r, 3.2, k, cf / 60.0, 9); // (IC-GETSUGA-FLAME)
            c.light(x, 1.35, z, 0.45, 0.25, 0.9, 5.0, 1.5 * k, 8);
        }
    }

    /// The Kikons' frame 0 after FACE-EACH-OTHER: the opening shot (60 deg, DIST, 1.1 high), the strike and the victim's clip held 12
    /// frames, a negative, the sound.
    #[allow(clippy::too_many_arguments)]
    fn ic_open(&mut self, m: &Match, a: Entity, v: Entity, dist: f32, clip: &'d str, time: f32, sfx: &'static str, pitch: f32) {
        self.shot_on(m, a, 60.0, dist, 1.1, 1.1, 0.0, 0.0);
        self.lens(50.0, 0.0);
        self.clip(m, a, clip, 2.0, 1.0, time);
        self.clip(m, v, "sh-kikon-victim", 4.0, 1.0, 0.0);
        self.hold_both(a, v, 12.0);
        self.impact("ink", 2.0);
        self.sfx(sfx, pitch, 1.0);
    }

    /// The impact beat on V (the Kikon's 160, the Getsuga's 140): the Konpaku of N souls and a heavy hit at his chest, the splash.
    fn ic_hit(&mut self, m: &Match, v: Entity, n: i64, splash: f32) {
        let p = pos_of(m, v);
        let (x, y, z) = (p[0], p[1] + 1.0, p[2]);
        crate::fx::stamps::vfx_konpaku_shatter(&mut self.em(), x, y + 0.1, z, n.max(0) as usize);
        crate::fx::stamps::vfx_hit(&mut self.em(), x, y + 0.3, z, "heavy", 0.0, -1.0);
        self.impact_splash_at(m, v, 0.0, 14.0, splash);
    }

    /// The black-card ending of 千影, 超速連斬 and 連斬 (after FACE-EACH-OTHER 3.2): behind Ichigo, the victim collapsed, the stamp.
    #[allow(clippy::too_many_arguments)]
    fn ic_card_end(&mut self, m: &Match, a: Entity, v: Entity, rim: [f32; 3], stance: &'d str, kanji: &'d str, reading: &'d str, sub: &'d str) {
        self.card(Some(Card::Black), None);
        self.back_rim(56.0, rim);
        self.shot_on(m, a, 155.0, 3.2, 0.55, 1.3, 0.0, -0.5);
        self.clip(m, a, stance, 0.0, 1.0, 0.0);
        self.clip(m, v, "sh-crumple", 0.0, 1.0, 0.0);
        let mut b = self.bcap(kanji);
        (b.reading, b.sub, b.side, b.hanko) = (Some(reading), Some(sub), 1, true);
        self.caption(b);
    }

    /// The impact frame after the black card: a negative, the Konpaku, the sounds, a shake.
    fn ic_card_impact(&mut self, m: &Match, a: Entity, v: Entity) {
        self.impact("negative", 2.0);
        self.shatter(m, v, Self::kikon_n(m, a), 1.0, 0.1);
        self.sfx("konpaku-shatter", 1.0, 1.0);
        self.sfx("explode", 0.6, 0.6);
        self.shake(0.3, 0.4);
    }

    /// IC-KIKON-CINE's AT forms: 王虚の閃光 into 月牙天衝, redone from the anime (DUEL_ICHIGO "The two Getsuga Kikons, 2026-12-25"; the
    /// frames in docs/research/ichigo-rework/getsuga-kikons.md §1): the blade lit gold on black, the orb on its tip with the horn aimed at
    /// it, a white-out, the hooked blades wheeling round a dark disc (the charge), the cut, then the arc itself, a magenta rim with a
    /// white-hot outside over orange dust, sweeping past him, and breaking into red-pink flakes.
    fn ic_kikon_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => self.ic_open(m, a, v, 3.6, "ic-juji-x", 0.15, "whoosh-heavy", 1.1),
            14 => {
                self.card(Some(Card::Black), Some(a));
                self.shot_on(m, a, 38.0, 4.6, 0.45, 1.9, 0.0, -0.9);
                self.lens(46.0, -9.0);
                self.back_rim(48.0, CERO_VIOLET);
                self.clip(m, a, "ic-cero-raise", 0.0, 0.6, 0.2);
                self.silence(34.0);
                let mut b = self.bcap("月牙天衝");
                (b.kanji2, b.reading, b.sub, b.side, b.hanko) = (Some("王虚の閃光"), Some("GETSUGA TENSHO"), Some("GRAN REY CERO  KIKON"), 1, true);
                self.caption(b);
            }
            50 => self.sfx("awaken-rise", 0.8, 1.0),
            64 => self.caption_exit(),
            70 => {
                self.sky([0.13, 0.015, 0.045]);
                self.shot_on(m, a, 74.0, 7.6, 0.5, 2.7, 0.0, 0.0);
                self.lens(46.0, 0.0);
                self.sfx("parry-open", 0.7, 1.0);
            }
            104 => {
                self.ui_flash(1.0, 0.97, 0.88, 1.0, 9.0);
                self.sfx("awaken-boom", 0.8, 1.0);
                self.silence(8.0);
                self.shot_on(m, a, 74.0, 8.6, 0.5, 3.0, 0.0, 0.0);
            }
            124 => self.sfx("getsuga", 1.3, 0.8),
            146 => {
                self.sfx("getsuga", 1.1, 1.0);
                self.shake(0.12, 0.4);
            }
            168 => self.impact("manga", 6.0),
            174 => {
                self.sky([0.10, 0.01, 0.05]);
                self.shot_on(m, a, 90.0, 4.2, 1.2, 1.3, 0.0, 0.0);
                self.lens(46.0, 0.0);
                self.clip(m, a, "ic-getsuga", 0.0, 0.4, 0.06);
            }
            // (the blade comes down 26 frames in: the wind-up is seen first)
            200 => {
                self.impact("ink", 2.0);
                self.sfx("getsuga", 1.0, 1.0);
            }
            216 => {
                // (the arc over a field of orange dust, he a black shape on its edge)
                self.card(Some(Card::Black), Some(v));
                self.sky([0.56, 0.25, 0.14]);
                self.silhouette_black(v);
                self.shot_on(m, v, 140.0, 6.4, 0.7, 2.1, 0.0, 0.6);
                self.lens(50.0, 7.0);
                self.sfx("explode", 0.6, 1.0);
                self.shake(0.2, 0.3);
            }
            262 => {
                self.unsilhouette();
                self.card(None, None);
                self.shot_on(m, v, 150.0, 5.4, 1.0, 1.5, 0.0, 0.0);
                self.lens(58.0, 0.0);
                self.impact("negative", 2.0);
                self.ic_hit(m, v, 2, 0.08);
                self.sfx("getsuga", 0.7, 1.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.shake(0.3, 0.4);
            }
            264 => self.impact("manga", 10.0),
            298 => {
                self.shot_on(m, a, 160.0, 5.6, 0.7, 1.2, 0.0, 0.0);
                self.lens(48.0, 0.0);
                self.clip(m, a, "ic-drop", 6.0, 0.0, 26.0 / 60.0);
            }
            _ => {}
        }
    }

    /// port: ichigo-look.lisp IC-KESSA-KIKON-CINE's AT forms.
    fn ic_kessa_kikon_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => self.ic_open(m, a, v, 3.8, "ic-k-uchi", 7.0 / 60.0, "clone", 0.8),
            12 => {
                self.card(Some(Card::Black), Some(v));
                self.shot_on(m, v, 30.0, 5.0, 1.2, 1.2, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.sfx("hoho-out", 1.0, 1.0);
                self.silence(14.0);
            }
            30 => self.lens(40.0, 0.0),
            34 => self.sfx("cut", 1.0, 1.0),
            50 => self.sfx("cut", 1.1, 1.0),
            66 => self.sfx("cut", 0.95, 1.0),
            82 => self.sfx("cut", 1.15, 1.0),
            100 => {
                self.sfx("cut-heavy", 1.0, 1.0);
                self.sfx("clone", 0.6, 1.0);
                self.shake(0.2, 0.3);
            }
            110 => {
                self.card(None, None);
                self.ui_flash(1.0, 1.0, 1.0, 1.0, 6.0);
                self.silence(10.0);
                self.lens(50.0, 0.0);
            }
            120 => self.ic_card_end(m, a, v, BLOOD_RIM, "ic-k-stance", "千影", "SEN'EI", "KESSA NO ICHIGO  KIKON"),
            124 => self.ic_card_impact(m, a, v),
            126 => self.impact("manga", 12.0),
            176 => {
                self.card(None, None);
                self.caption_exit();
                self.shot_on(m, a, 150.0, 7.0, 2.0, 1.4, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            _ => {}
        }
    }

    /// port: ichigo-look.lisp IC-HASTE-KIKON-CINE's AT forms.
    fn ic_haste_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => self.ic_open(m, a, v, 3.8, "ic-k-f1", 14.0 / 60.0, "clone", 0.8),
            12 => {
                self.card(Some(Card::Black), Some(v));
                self.shot_on(m, v, 30.0, 5.0, 1.2, 1.2, 0.0, 0.0);
                self.lens(45.0, 0.0);
                self.sfx("hoho-out", 1.0, 1.0);
                self.silence(14.0);
            }
            30 => self.sfx("cut", 1.0, 1.0),
            44 => self.sfx("cut", 1.1, 1.0),
            56 => self.sfx("cut", 0.95, 1.0),
            66 => self.sfx("cut", 1.15, 1.0),
            74 => self.sfx("cut", 1.2, 1.0),
            80 => {
                self.sfx("cut-heavy", 1.0, 1.0);
                self.shake(0.2, 0.3);
            }
            96 => {
                self.card(None, None);
                self.ui_flash(1.0, 1.0, 1.0, 1.0, 6.0);
                self.silence(10.0);
                self.lens(50.0, 0.0);
            }
            106 => self.ic_card_end(m, a, v, BLOOD_RIM, "ic-k-stance", "超速連斬", "CHOSOKU RENZAN", "KESSA NO ICHIGO  KIKON"),
            110 => self.ic_card_impact(m, a, v),
            112 => self.impact("manga", 12.0),
            148 => {
                self.card(None, None);
                self.caption_exit();
                self.shot_on(m, a, 150.0, 7.0, 2.0, 1.4, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            _ => {}
        }
    }

    /// IC-KESSA-GETSUGA-CINE's AT forms: 漆黒の月牙天衝, redone from the anime (DUEL_ICHIGO "The two Getsuga Kikons, 2026-12-25"; the frames
    /// in getsuga-kikons.md §2): the black gathers with red embers, breaks out as brush strokes on white, one sweep, a white-out; then a
    /// drained grey night with the black ring lit white from inside, he between its two points; the hit; the ring goes out from inside.
    fn ic_getsuga_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.shot_on(m, a, 60.0, 4.0, 1.1, 1.1, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.clip(m, a, "ic-k-cut", 2.0, 1.0, 0.15);
                self.clip(m, v, "sh-kikon-victim", 4.0, 1.0, 0.0);
                self.hold_both(a, v, 12.0);
                self.impact("ink", 2.0);
                self.silence(12.0);
            }
            14 => {
                self.card(Some(Card::Black), Some(a));
                self.sky([0.11, 0.008, 0.02]);
                self.back_rim(26.0, [1.0, 0.36, 0.55]);
                self.shot_on(m, a, 20.0, 3.6, 0.6, 1.9, 0.0, 0.0);
                self.lens(54.0, 6.0);
                self.clip(m, a, "ic-k-f3", 6.0, 0.0, 13.0 / 60.0);
                self.sfx("awaken-rise", 0.5, 1.0);
            }
            60 => {
                // (the brush strokes on a pale ground)
                self.ui_flash(1.0, 1.0, 1.0, 1.0, 4.0);
                self.card(Some(Card::White), Some(a));
                self.sky([0.86, 0.90, 0.94]);
                self.silhouette_black(a);
                self.shot_on(m, a, 20.0, 4.6, 0.8, 1.4, 0.0, 0.9);
                self.lens(42.0, 0.0);
                self.sfx("cut-heavy", 0.6, 1.0);
                let mut b = self.bcap("月牙天衝");
                (b.kanji2, b.reading, b.sub, b.side, b.ink, b.hanko) =
                    (Some("漆黒"), Some("GETSUGA TENSHO"), Some("KESSA NO ICHIGO  SOUL BREAK"), 0, true, true);
                self.caption(b);
            }
            104 => self.caption_exit(),
            112 => {
                self.unsilhouette();
                self.card(Some(Card::Black), Some(a));
                self.shot_on(m, a, 90.0, 4.6, 0.8, 1.3, 0.6, 0.0);
                self.lens(44.0, -8.0);
                self.clip(m, a, "ic-k-f3", 0.0, 0.3, 17.0 / 60.0);
            }
            // (the sweep starts 13 frames in)
            124 => self.sfx("getsuga", 0.6, 1.0),
            146 => {
                // (the white-out: two black shapes, not a sound)
                self.ui_flash(1.0, 1.0, 1.0, 1.0, 8.0);
                self.card(Some(Card::White), None);
                self.silhouette_black(a);
                self.shot_pair(m, a, v, 1.0, 10.5, 0.35);
                self.lens(40.0, 0.0);
                self.silence(20.0);
            }
            164 => {
                self.unsilhouette();
                self.card(None, None);
                self.sky([0.10, 0.10, 0.11]);
                self.lens(46.0, 0.0);
                self.sfx("explode", 0.5, 1.0);
                self.shake(0.35, 0.5);
            }
            196 => {
                // (inside the ring: a pale void, its two points, he a red spark between them)
                self.card(Some(Card::White), Some(a));
                self.sky([0.74, 0.75, 0.77]);
                self.silhouette_black(a);
                self.lens(62.0, 0.0);
                self.silence(22.0);
            }
            222 => {
                self.unsilhouette();
                self.card(Some(Card::Black), Some(v));
                self.sky([0.40, 0.05, 0.17]);
                self.shot_on(m, v, 160.0, 5.0, 1.3, 1.3, 0.0, 0.0);
                self.lens(58.0, 0.0);
                self.impact("negative", 2.0);
                self.ic_hit(m, v, 4, 0.1);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.sfx("chain-snap", 1.0, 1.0);
                self.shake(0.3, 0.4);
            }
            224 => self.impact("manga", 5.0),
            250 => {
                self.card(None, None);
                self.sky([0.10, 0.10, 0.11]);
                self.clip(m, a, "ic-k-stance", 10.0, 1.0, 0.0);
                self.lens(46.0, 0.0);
            }
            _ => {}
        }
    }

    /// The cinematic's sky and haze all one colour (the fighters stay as lit).
    fn sky(&mut self, c: [f32; 3]) {
        let e = &mut self.draw.env;
        (e.sky_top, e.fog_color, e.sun_size, e.sun_glow) = (c, c, 0.0, 0.0); // (and no moon: the light is the ring's)
    }

    /// port: ichigo-look.lisp IC-HEAVY-KIKON-CINE's AT forms.
    fn ic_heavy_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => self.ic_open(m, a, v, 3.6, "ic-drop", 23.0 / 60.0, "whoosh-heavy", 0.9),
            12 => {
                self.card(Some(Card::White), Some(a));
                self.shot_on(m, a, 30.0, 3.2, 0.7, 1.1, 0.0, -0.8);
                self.lens(44.0, -8.0);
                self.silence(40.0);
                let mut b = self.bcap("落牙");
                (b.reading, b.sub, b.side, b.ink, b.hanko) = (Some("RAKUGA"), Some("ICHIGO  KIKON"), 1, true, true);
                self.caption(b);
            }
            52 => {
                self.card(None, None);
                self.caption_exit();
                // (FACE-EACH-OTHER 4.2 ran in the sim)
                self.shot_on(m, a, 50.0, 5.0, 0.5, 1.7, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.clip(m, a, "ic-ns1", 6.0, 0.0, 16.0 / 60.0);
                self.sfx("awaken-rise", 0.6, 1.0);
            }
            84 => {
                self.shake(0.08, 0.4);
                self.sfx("awaken-rise", 0.8, 0.6);
            }
            100 => {
                self.shot_on(m, a, 90.0, 7.0, 1.0, 1.2, 2.0, 0.0);
                self.lens(44.0, 0.0);
                self.clip(m, a, "ic-drop", 0.0, 1.0, 9.0 / 60.0);
                self.sfx("whoosh-heavy", 0.7, 1.0);
            }
            112 => {
                self.impact("ink", 2.0);
                self.sfx("ground-crack", 1.0, 1.0);
                self.sfx("explode", 0.5, 1.0);
                self.shake(0.45, 0.6);
                let (px, pz, ux, uz, _) = line_from(m, a, v);
                crate::fx::crack::crack_add(&mut self.em(), px + 1.6 * ux, pz + 1.6 * uz, 2.6);
                vfx_shockwave(&mut self.em(), px + 1.6 * ux, pz + 1.6 * uz, 4.0, PAL_REIATSU, true); // (:rgb (1.0 0.9 0.5): REIATSU)
            }
            114 => self.impact("manga", 6.0),
            118 => {
                self.shot_on(m, v, 150.0, 5.0, 1.0, 1.2, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            124 => {
                self.impact("negative", 2.0);
                self.clip(m, v, "sh-crumple", 3.0, 1.0, 0.0);
                self.shatter(m, v, Self::kikon_n(m, a), 1.0, 0.1);
                let p = pos_of(m, v);
                crate::fx::stamps::vfx_hit(&mut self.em(), p[0], (p[1] + 1.0) + 0.3, p[2], "heavy", 0.0, -1.0);
                self.impact_splash_at(m, v, 0.0, 14.0, 0.08);
                crate::fx::crack::crack_add(&mut self.em(), p[0], p[2], 2.0);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.sfx("explode", 0.6, 0.6);
                self.shake(0.3, 0.4);
            }
            126 => self.impact("manga", 12.0),
            142 => {
                self.shot_on(m, a, 165.0, 4.6, 0.5, 1.0, 0.0, 0.0);
                self.lens(40.0, 0.0);
                self.clip(m, a, "ic-stance", 12.0, 1.0, 0.0);
            }
            166 => {
                self.shot_on(m, a, 150.0, 7.5, 2.2, 1.2, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            _ => {}
        }
    }

    /// port: ichigo-look.lisp IC-RUSH-KIKON-CINE's AT forms.
    fn ic_rush_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => self.ic_open(m, a, v, 3.8, "ic-rangetsu", 17.0 / 60.0, "cut", 0.9),
            12 => {
                self.card(Some(Card::Black), Some(v));
                self.shot_on(m, v, 30.0, 5.0, 1.2, 1.2, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.sfx("hoho-out", 1.0, 1.0);
                self.silence(10.0);
            }
            22 => self.lens(40.0, 0.0),
            36 => {
                self.sfx("cut", 1.0, 1.0);
                self.clip(m, v, "sh-stagger", 2.0, 1.0, 0.0);
            }
            48 => self.sfx("cut", 1.1, 1.0),
            60 => {
                self.sfx("cut", 0.95, 1.0);
                self.clip(m, v, "sh-flinch", 2.0, 1.0, 0.0);
            }
            72 => self.sfx("cut", 1.15, 1.0),
            84 => {
                self.sfx("cut", 1.05, 1.0);
                self.clip(m, v, "sh-stagger", 2.0, 1.0, 0.0);
            }
            96 => {
                self.sfx("cut-heavy", 1.0, 1.0);
                self.shake(0.2, 0.3);
            }
            100 => {
                self.card(None, None);
                self.ui_flash(1.0, 1.0, 1.0, 1.0, 6.0);
                self.silence(6.0);
            }
            104 => {
                // (FACE-EACH-OTHER 2.4 ran in the sim)
                self.shot_on(m, a, 80.0, 6.0, 1.3, 1.4, 1.2, 0.0);
                self.lens(44.0, 0.0);
                self.clip(m, a, "ic-tsuki-otoshi", 0.0, 1.0, 6.0 / 60.0);
                self.clip(m, v, "sh-stagger", 0.0, 1.0, 0.0);
                self.sfx("whoosh-heavy", 1.0, 1.0);
            }
            116 => {
                self.impact("ink", 2.0);
                self.sfx("cut-heavy", 1.0, 1.0);
                self.sfx("explode", 0.6, 1.0);
                self.shake(0.35, 0.5);
                let q = pos_of(m, v);
                crate::fx::crack::crack_add(&mut self.em(), q[0], q[2], 2.2);
                vfx_shockwave(&mut self.em(), q[0], q[2], 3.5, PAL_REIATSU, true);
            }
            118 => self.ic_card_end(m, a, v, [1.0, 0.86, 0.45], "ic-stance", "連斬", "RENZAN", "ICHIGO  KIKON"),
            124 => self.ic_card_impact(m, a, v),
            126 => self.impact("manga", 12.0),
            166 => {
                self.card(None, None);
                self.caption_exit();
                self.shot_on(m, a, 150.0, 7.0, 2.0, 1.4, 0.0, 0.0);
                self.lens(50.0, 0.0);
            }
            _ => {}
        }
    }

    /// port: ichigo-look.lisp IC-CHAIN-KIKON-CINE's AT forms.
    fn ic_chain_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => self.ic_open(m, a, v, 3.8, "ic-k-whip", 26.0 / 60.0, "chain-snap", 1.0),
            12 => {
                self.card(Some(Card::Black), Some(a));
                self.back_rim(40.0, BLOOD_RIM);
                self.shot_on(m, a, 20.0, 4.2, 0.9, 1.1, 0.0, 0.9);
                self.lens(42.0, 0.0);
                self.silence(20.0);
                self.clip(m, a, "ic-k-st-chain", 6.0, 1.0, 0.0);
                self.sfx("chain-rattle", 0.7, 1.0);
                let mut b = self.bcap("血鎖");
                (b.reading, b.sub, b.side, b.hanko) = (Some("KESSA"), Some("KESSA NO ICHIGO  KIKON"), 0, true);
                self.caption(b);
            }
            52 => {
                self.card(None, None);
                self.caption_exit();
                // (FACE-EACH-OTHER 7.0 ran in the sim)
                self.shot_on(m, a, 150.0, 5.0, 1.6, 1.1, 0.0, 0.6);
                self.lens(44.0, 0.0);
                self.clip(m, a, "ic-k-whip", 3.0, 1.0, 6.0 / 60.0);
                self.sfx("chain-rattle", 1.0, 1.0);
            }
            66 => {
                self.sfx("chain-snap", 1.0, 1.0);
                self.shake(0.15, 0.3);
                self.clip(m, v, "sh-stagger", 2.0, 1.0, 0.0);
                self.impact("ink", 1.0);
            }
            72 => {
                self.shot_on(m, v, 35.0, 3.8, 0.9, 1.1, 0.0, 0.0);
                self.lens(52.0, 0.0);
                self.sfx("chain-rattle", 0.8, 1.0);
            }
            88 => {
                self.shot_on(m, a, 90.0, 7.5, 1.3, 1.1, 2.5, 0.0);
                self.lens(44.0, 0.0);
                self.clip(m, a, "ic-k-yank", 0.0, 1.0, 14.0 / 60.0);
                self.sfx("chain-snap", 0.8, 1.0);
                self.shake(0.2, 0.3);
            }
            100 => {
                self.clip(m, a, "ic-k-f3", 0.0, 1.0, 17.0 / 60.0);
                self.clip(m, v, "sh-launch", 0.0, 1.0, 0.0);
                self.shot_on(m, a, 60.0, 5.2, 1.2, 1.2, 1.2, 0.0);
                self.lens(44.0, 0.0);
                self.impact("ink", 2.0);
                self.sfx("cut-heavy", 1.0, 1.0);
                self.sfx("chain-snap", 1.0, 1.0);
                self.shake(0.3, 0.4);
            }
            112 => {
                self.card(Some(Card::Black), None);
                self.back_rim(40.0, BLOOD_RIM);
                self.shot_on(m, v, 150.0, 3.8, 1.1, 1.1, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.clip(m, v, "sh-crumple", 4.0, 1.0, 0.0);
            }
            124 => {
                self.impact("negative", 2.0);
                self.shatter(m, v, Self::kikon_n(m, a), 1.0, 0.1);
                let p = pos_of(m, v);
                crate::fx::stamps::vfx_hit(&mut self.em(), p[0], (p[1] + 1.0) + 0.3, p[2], "heavy", 0.0, -1.0);
                self.impact_splash_at(m, v, 0.0, 14.0, 0.1);
                self.sfx("konpaku-shatter", 1.0, 1.0);
                self.sfx("chain-snap", 1.0, 1.0);
                self.sfx("explode", 0.6, 0.6);
                self.shake(0.3, 0.4);
            }
            126 => self.impact("manga", 12.0),
            150 => {
                self.card(None, None);
                self.shot_on(m, a, -30.0, 6.0, 1.4, 1.1, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.clip(m, a, "ic-k-stance", 10.0, 1.0, 0.0);
            }
            _ => {}
        }
    }

    /// port: ichigo-look.lisp IC-KESSA-CINE's AT forms (the awakening).
    fn ic_kessa_at(&mut self, m: &Match, cf: i64, a: Entity, v: Entity) {
        match cf {
            0 => {
                self.set_weapon(a, "zangetsu-long");
                self.hide_set(a, &["kessa", "mark"]);
                self.cine.aura_off = Some(a);
                self.shot_on(m, a, 30.0, 3.4, 1.0, 1.0, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.clip(m, a, "ic-awaken", 3.0, 1.0, 0.0);
                self.clip(m, v, Self::stance(m, v), 6.0, 1.0, 0.0);
                self.hold_both(a, v, 12.0);
                self.impact("ink", 2.0);
                self.silence(12.0);
            }
            12 => {
                self.shot_on(m, a, 20.0, 1.3, 1.62, 1.62, 0.0, 0.0);
                self.lens(70.0, 0.0);
                self.sfx("awaken-rise", 0.6, 1.0);
            }
            26 => self.hide_set(a, &["kessa"]),
            40 => {
                self.shot_on(m, a, 40.0, 3.0, 0.5, 1.1, 0.0, 0.4);
                self.lens(64.0, -4.0);
            }
            58 => {
                self.set_weapon(a, "tensa");
                self.hide_set(a, &["shikai", "kessa"]);
                self.ui_flash(1.0, 1.0, 1.0, 1.0, 20.0);
                self.sfx("awaken-boom", 1.2, 1.0);
            }
            70 => {
                self.shot_on(m, a, 170.0, 3.6, 0.35, 1.0, 0.0, 0.0);
                self.lens(76.0, -6.0);
                self.hide_set(a, &["shikai", "mark"]);
                self.sfx("chain-rattle", 1.0, 1.0);
                self.sfx("awaken-boom", 1.0, 1.0);
            }
            80 => {
                self.sfx("chain-rattle", 0.8, 1.0);
                self.shake(0.15, 0.3);
            }
            96 => {
                self.card(Some(Card::Black), Some(a));
                self.back_rim(54.0, BLOOD_RIM);
                self.shot_on(m, a, 20.0, 4.4, 0.9, 1.1, 0.0, 0.9);
                self.lens(42.0, 0.0);
                let mut b = self.bcap("血鎖の一護");
                (b.reading, b.sub, b.side) = (Some("KESSA NO ICHIGO"), Some("TENSA ZANGETSU"), 0);
                self.caption(b);
            }
            150 => {
                self.card(None, None);
                self.caption_exit();
                self.shot_on(m, a, -30.0, 6.0, 1.4, 1.1, 0.0, 0.0);
                self.lens(50.0, 0.0);
                self.cine.aura_off = None;
                self.clip(m, a, "ic-k-stance", 10.0, 1.0, 0.0);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ the DURING forms

    /// Ichigo's scripts' draw-mode look forms at frame CF (in script order), into OUT.
    #[allow(clippy::too_many_arguments, clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
    pub(crate) fn ichigo_during(&mut self, m: &Match, k: IcCine, cf: i64, a: Entity, v: Entity, out: &mut FrameOut, _dt: f32) {
        match k {
            IcCine::Kikon => self.ic_kikon_during(m, cf, a, v, out),
            IcCine::KessaKikon => {
                if let Some(u) = during(cf, 30, 110) {
                    let q = pos_of(m, v);
                    let ang = 0.5 + 6.2832 * u;
                    self.cine_cam(q[0] + 5.0 * f_cos(ang), 1.6, q[2] + 5.0 * f_sin(ang), q[0], 1.1, q[2]);
                }
                if during(cf, 30, 116).is_some() {
                    let q = pos_of(m, v);
                    const CLIPS: [&str; 3] = ["ic-k-f1", "ic-k-f3", "ic-k-cut"];
                    let (waves, per) = (4i64, 3i64); // (*cine-clone-waves*)
                    for w in 0..waves {
                        for i in 0..per {
                            let ang = ((0.5 + 3.1416) + 6.2832 * ((8 + 16 * w) as f32 / 80.0)) + (i - 1) as f32 * 0.6;
                            let h0 = if i == 1 { 3.5 } else { 0.0 };
                            self.ic_cine_charge(out, q[0], q[2], ang, 30 + 16 * w, cf, 22.0, h0, CLIPS[((w + i) % 3) as usize], false);
                        }
                    }
                    for i in 0..12usize {
                        self.ic_cine_charge(out, q[0], q[2], i as f32 * 0.5236, 96, cf, 45.0, if i % 2 == 1 { 2.5 } else { 0.0 }, CLIPS[i % 3], false);
                    }
                }
            }
            IcCine::Haste => {
                if let Some(u) = during(cf, 24, 96) {
                    let q = pos_of(m, v);
                    let ang = 0.5 + 4.0 * u;
                    self.cine_cam(q[0] + 4.6 * f_cos(ang), 1.5, q[2] + 4.6 * f_sin(ang), q[0], 1.1, q[2]);
                }
                if during(cf, 24, 100).is_some() {
                    let q = pos_of(m, v);
                    let c = &mut self.ctx(out);
                    for back in 0..5 {
                        let k = cf - back;
                        let th = 2.399963 * k as f32;
                        let dy = 0.7 * f_sin(1.3 * k as f32);
                        let fade = 1.0 - 0.2 * back as f32;
                        if k % 2 == 0 {
                            let (cs, sn) = (f_cos(th), f_sin(th));
                            line(c, [q[0] + 1.9 * cs, 1.1 + dy, q[2] + 1.9 * sn], [q[0] - 1.9 * cs, 1.1 - dy, q[2] - 1.9 * sn], 0.03, [1.0; 3], fade);
                        }
                    }
                }
            }
            IcCine::KessaGetsuga => self.ic_getsuga_during(m, cf, a, v, out),
            IcCine::HeavyKikon => {
                if let Some(u) = during(cf, 58, 112) {
                    self.vfx_ic_glow_blade(a, min_f32(1.0, 1.5 * u), out);
                }
                if during(cf, 60, 112).is_some() {
                    let p = pos_of(m, a);
                    let mut cx = self.ctx(out);
                    let c = &mut cx.em();
                    if c.rnd() < 0.6 {
                        let x = p[0] + c.rr(-1.6, 1.6);
                        let z = p[2] + c.rr(-1.6, 1.6);
                        t_blob(c, x, 0.1, z, 0.0, 0.6, 0.0, 0.9, 0.06, -0.05, 0.1, PAL_ASH);
                    }
                }
                if during(cf, 112, 180).is_some() {
                    let (px, pz, ux, uz, d) = line_from(m, a, v);
                    let l = (d + 6.0) * min_f32(1.0, (cf - 112) as f32 / 12.0);
                    let k = if cf < 150 { 0.95 } else { max_f32(0.0, 0.95 - 0.03 * (cf - 150) as f32) };
                    let mut cx = self.ctx(out);
                    vfx_ic_split(&mut cx, px + 1.6 * ux, pz + 1.6 * uz, ux, uz, l, k);
                    let c = &mut cx.em();
                    if cf < 136 && c.rnd() < 0.7 {
                        let s = c.rr(0.0, l);
                        let vx = c.rr(-1.0, 1.0);
                        let vy = c.rr(3.0, 6.0);
                        let vz = c.rr(-1.0, 1.0);
                        super::ken::t_shard(c, px + (1.6 + s) * ux, 0.1, pz + (1.6 + s) * uz, vx, vy, vz, 0.3, 0.06, 0.0, PAL_INK);
                    }
                }
            }
            IcCine::RushKikon => {
                if let Some(u) = during(cf, 22, 98) {
                    let q = pos_of(m, v);
                    let ang = 0.5 + 4.4 * u;
                    self.cine_cam(q[0] + 5.5 * f_cos(ang), 1.5, q[2] + 5.5 * f_sin(ang), q[0], 1.1, q[2]);
                }
                if during(cf, 22, 104).is_some() {
                    let q = pos_of(m, v);
                    const DIRS: [f32; 6] = [0.4, 3.0, 5.2, 1.7, 4.1, 0.9]; // (*cine-rush-dirs*)
                    for (i, ang) in DIRS.into_iter().enumerate() {
                        let st = 22 + 12 * i as i64;
                        let r = 9.0 - 40.0 * ((cf - st) as f32 / 60.0);
                        self.ic_cine_charge(out, q[0], q[2], ang, st, cf, 40.0, 0.0, if i % 2 == 0 { "ic-rangetsu" } else { "ic-f1" }, true);
                        if cf >= st && r < 8.0 && r > -6.0 {
                            let (r0, r1, k) = (min_f32(9.0, r + 6.0), max_f32(-6.0, r), min_f32(0.8, 0.12 * (r + 6.0)));
                            let (cs, sn) = (f_cos(ang), f_sin(ang));
                            fx_line(&mut self.ctx(out), [q[0] + r0 * cs, 1.0, q[2] + r0 * sn], [q[0] + r1 * cs, 1.0, q[2] + r1 * sn], 0.03, 1.0, 0.9, 0.55, k, Mode::Add, 0.12, k);
                        }
                    }
                }
                if during(cf, 104, 116).is_some() {
                    self.vfx_ic_glow_blade(a, 0.9, out);
                }
            }
            IcCine::ChainKikon => self.ic_chain_during(m, cf, a, v, out),
            IcCine::Kessa => {
                if during(cf, 70, 168).is_some() {
                    let g = min_f32(1.0, (cf - 70) as f32 / 10.0);
                    let p = pos_of(m, a);
                    for (i, j) in ["neck", "hand-r", "hand-l", "shin-r", "shin-l"].into_iter().enumerate() {
                        let [x, y, z] = self.ic_joint(a, joint_index(&self.data.rig, j), [0.0; 3]);
                        let (dx, dz) = (x - p[0], z - p[2]);
                        let l = max_f32(0.05, hypot(dx, dz));
                        let r = g * (0.8 + 0.3 * f_sin(0.1 * cf as f32 + i as f32));
                        let y1 = (y + 0.4 * g) + 0.2 * f_sin(0.13 * cf as f32 + i as f32);
                        crate::draw::ichigo::vfx_ic_chain(&mut self.ctx(out), [x, y, z], [x + r * (dx / l), y1, z + r * (dz / l)], 0.9);
                    }
                }
            }
            IcCine::Flame => {
                if during(cf, 0, 9999).is_some() {
                    self.ic_flame_preview(m, a, cf.rem_euclid(90), out);
                }
            }
            IcCine::Clip | IcCine::Pose => {}
        }
    }

    /// IC-KIKON-CINE's DURING forms.
    fn ic_kikon_during(&mut self, m: &Match, cf: i64, a: Entity, v: Entity, out: &mut FrameOut) {
        let t = cf as f32 / 60.0;
        if let Some(u) = during(cf, 16, 104) {
            // the blade alight in gold
            let (b, w) = self.ic_blade(a, None);
            blade_fire(&mut self.ctx(out), b, w, min_f32(1.0, 5.0 * u), &CHARGE_GOLD);
        }
        if let Some(u) = during(cf, 70, 104) {
            // the orb on the tip, the horn's thread to it
            let (_, w) = self.ic_blade(a, None);
            let head = self.ic_joint(a, joint_index(&self.data.rig, "head"), [-0.047, 0.299, -0.552]);
            let c = &mut self.ctx(out);
            cero_orb(c, w, 0.12 + 0.34 * u, u);
            line(c, head, w, 0.014, GOLD, if cf % 6 < 2 { 0.95 } else { 0.55 });
        }
        if let Some(u) = during(cf, 106, 174) {
            // the charge over the blade: a gold hook, a violet square with gold corners, then the hooked blades wheeling round the disc
            let (_, w) = self.ic_blade(a, None);
            // the camera pushes in and rolls with it
            let (p, yaw) = (pos_of(m, a), yaw_of(m, a));
            let ang = yaw + deg(74.0 - 14.0 * u);
            let dist = 8.6 - 2.2 * u;
            self.cine_cam(p[0] + dist * fwd_x(ang), 0.5, p[2] + dist * fwd_z(ang), p[0], 2.9 + 0.3 * u, p[2]);
            self.lens(46.0, 14.0 * u);
            let c = &mut self.ctx(out);
            cero_charge(c, [w[0], w[1] + 0.9, w[2]], 56.0 * u, t);
        }
        if let Some(u) = during(cf, 174, 216) {
            let (b, w) = self.ic_blade(a, None);
            blade_fire(&mut self.ctx(out), b, w, min_f32(1.0, 3.0 * u), &CERO_RIM);
            if let Some(u) = during(cf, 198, 216) {
                cut_wedge(&mut self.ctx(out), b, w, u, &CERO_RIM);
            }
        }
        if let Some(u) = during(cf, 216, 262) {
            let q = pos_of(m, v);
            cero_arc(&mut self.ctx(out), [q[0], q[1] + 1.2, q[2]], 7.0, 5.5 - 6.4 * ease_out(u), 1.0, 0.0);
        }
        if during(cf, 262, 326).is_some() {
            let q = pos_of(m, v);
            cero_arc(&mut self.ctx(out), [q[0], q[1] + 1.2, q[2]], 7.0, -0.9, 1.0, (cf - 261) as f32 / 100.0);
        }
    }

    /// IC-KESSA-GETSUGA-CINE's DURING forms.
    fn ic_getsuga_during(&mut self, m: &Match, cf: i64, a: Entity, v: Entity, out: &mut FrameOut) {
        if let Some(u) = during(cf, 14, 60) {
            // the black drawn into the blade in curling strands, red embers riding in with it
            let (b, w) = self.ic_blade(a, Some("tensa"));
            let c = &mut self.ctx(out);
            blade_fire(c, b, w, u, &BLACK_GETSUGA);
            black_gather(c, b, w, u, cf as f32);
        }
        if let Some(u) = during(cf, 60, 112) {
            let p = pos_of(m, a);
            brush_burst(&mut self.ctx(out), [p[0], p[1] + 1.2, p[2]], u);
        }
        if let Some(u) = during(cf, 112, 146) {
            let (b, w) = self.ic_blade(a, Some("tensa"));
            let c = &mut self.ctx(out);
            blade_fire(c, b, w, min_f32(1.0, 0.4 + 2.0 * u), &BLACK_GETSUGA);
            if let Some(u) = during(cf, 124, 146) {
                cut_wedge(c, b, w, u, &WHITE_BLUE);
            }
        }
        let ln = line_from(m, a, v);
        let (px, pz, ux, uz, d) = ln;
        // the ring from the side, low: at its birth and as it goes out
        let side = |s: &mut Self, dist: f32| {
            let (hx, hz) = (px + 0.5 * d * ux, pz + 0.5 * d * uz);
            s.cine_cam(hx - dist * uz, 0.45, hz + dist * ux, hx, 3.0, hz);
        };
        if let Some(u) = during(cf, 164, 196) {
            self.draw.post.grade_desat = 1.0;
            side(self, 13.0 - 1.5 * u);
            black_ring(&mut self.ctx(out), ln, min_f32(1.0, 2.0 * u), 1.0, 1.0);
        }
        if let Some(u) = during(cf, 196, 222) {
            // inside the ring, looking back through its gap: a point above his head, a point at his feet
            self.draw.post.grade_desat = 0.9;
            let cc = 0.84 * d - 0.5 * u;
            self.cine_cam(px + cc * ux, 2.4, pz + cc * uz, px, 2.4, pz);
            let eyes = self.ic_joint(a, joint_index(&self.data.rig, "head"), [-0.034, 0.149, -0.12]);
            let c = &mut self.ctx(out);
            ring_points(c, [px, 2.4, pz], u);
            crate::fx::shapes::fx_star(c, eyes[0], eyes[1], eyes[2], 0.02, 0.14 + 0.05 * f_sin(0.9 * cf as f32), 4, 0.785, 0.0, 0.0, 0.0, 3.0, crate::fx::shapes::PAL_BLOOD, 1.0, 0.6);
        }
        if let Some(u) = during(cf, 222, 250) {
            self.draw.post.grade_desat = 0.0;
            let q = pos_of(m, v);
            black_bars(&mut self.ctx(out), [q[0], q[1] + 1.2, q[2]], u);
        }
        if let Some(u) = during(cf, 250, 272) {
            self.draw.post.grade_desat = 1.0 - ease_out(max_f32(0.0, (u - 0.7) / 0.3));
            side(self, 11.5);
            // (from the inside out: the light first, the rim last)
            black_ring(&mut self.ctx(out), ln, 1.0, 1.0 - max_f32(0.0, (u - 0.55) / 0.45), 1.0 - min_f32(1.0, 1.7 * u));
        }
    }

    /// port: ichigo-look.lisp IC-CHAIN-KIKON-CINE's DURING forms.
    fn ic_chain_during(&mut self, m: &Match, cf: i64, a: Entity, v: Entity, out: &mut FrameOut) {
        let n = self.fl.kn.kits.ic.chain_roots.len();
        let root = |sc: &Scene, i: usize| sc.fl.kn.kits.ic.chain_roots[i];
        if let Some(u) = during(cf, 12, 52) {
            // the chains uncoiling round him
            let p = pos_of(m, a);
            let g = min_f32(1.0, 2.0 * u);
            for i in 0..n {
                let (j, l) = root(self, i);
                let mut p0 = self.ic_joint(a, j, l);
                for k in 0..3 {
                    let an = (0.06 * cf as f32 + i as f32 * 1.571) + (k + 1) as f32 * 0.6;
                    let rr = g * (0.7 + 0.25 * k as f32);
                    let p1 = [p[0] + rr * f_cos(an), (0.4 + 0.35 * (i % 2) as f32) + (g * 0.3) * k as f32, p[2] + rr * f_sin(an)];
                    crate::draw::ichigo::vfx_ic_chain(&mut self.ctx(out), p0, p1, 0.9);
                    p0 = p1;
                }
            }
        }
        if let Some(u) = during(cf, 52, 66) {
            self.vfx_ic_chain_bind(a, v, u, 0.95, out);
        }
        if during(cf, 66, 108).is_some() {
            self.vfx_ic_chain_bind(a, v, 1.0, 0.95, out);
        }
        if let Some(u) = during(cf, 70, 108) {
            vfx_ic_chain_wrap(&mut self.ctx(out), pos_of(m, v), cf as f32, min_f32(0.9, 4.0 * u));
        }
        if let Some(u) = during(cf, 100, 112) {
            let (q, yaw) = (pos_of(m, v), yaw_of(m, v));
            let k = 0.95 - 0.8 * u;
            let (fx, fz) = (fwd_x(yaw), fwd_z(yaw));
            let p0 = [q[0] + 1.0 * fz, 2.0, q[2] - 1.0 * fx];
            let p1 = [q[0] - 1.0 * fz, 0.3, q[2] + 1.0 * fx];
            let c = &mut self.ctx(out);
            line_a(c, p0, p1, 0.16, BLOOD_RIM, k);
            line(c, p0, p1, 0.04, [1.0; 3], k);
        }
        if let Some(u) = during(cf, 150, 180) {
            // the chains back round him
            let p = pos_of(m, a);
            let g = min_f32(1.0, 3.0 * u);
            for i in 0..n {
                let (j, l) = root(self, i);
                let r = self.ic_joint(a, j, l);
                let an = 0.05 * cf as f32 + i as f32 * 1.571;
                let rr = g * 0.85;
                let p1 = [p[0] + rr * f_cos(an), 0.5 + 0.3 * (i % 2) as f32, p[2] + rr * f_sin(an)];
                crate::draw::ichigo::vfx_ic_chain(&mut self.ctx(out), r, p1, 0.8);
            }
        }
    }

    /// port: ichigo-look.lisp VFX-IC-CHAIN-BIND — KESSA's four chains cast at V: each tip REACH of the way to its grip on him, arcing up
    /// on the way; presence K.
    fn vfx_ic_chain_bind(&mut self, a: Entity, v: Entity, reach: f32, k: f32, out: &mut FrameOut) {
        let grips = ["upper-arm-l", "upper-arm-r", "thigh-l", "thigh-r"].map(|n| joint_index(&self.data.rig, n)); // (*cine-chain-grips*)
        for (i, g) in grips.into_iter().enumerate().take(self.fl.kn.kits.ic.chain_roots.len()) {
            let (j, l) = self.fl.kn.kits.ic.chain_roots[i];
            let r = self.ic_joint(a, j, l);
            let w = self.ic_joint(v, g, [0.0; 3]);
            let s = min_f32(1.0, max_f32(0.0, 1.2 * reach - 0.05 * i as f32));
            let [x0, y0, z0] = r;
            if s > 0.0 {
                // (* 0.9 (sin (* pi s)) (- 1.0 s)): a long-float pi, so a double, added last and rounded once by the call
                let arc = (0.9 * duel_sim::math::sin_d(std::f64::consts::PI * s as f64)) * (1.0 - s) as f64;
                let y1 = ((y0 + s * (w[1] - y0)) as f64 + arc) as f32;
                let p1 = [x0 + s * (w[0] - x0), y1, z0 + s * (w[2] - z0)];
                crate::draw::ichigo::vfx_ic_chain(&mut self.ctx(out), r, p1, if i == 0 { k } else { 0.85 * k });
            }
        }
    }

    /// port: ichigo-look.lisp VFX-IC-GLOW-BLADE — the Shikai's yellow-white reiatsu along E's held cleaver, presence K.
    fn vfx_ic_glow_blade(&mut self, e: Entity, k: f32, out: &mut FrameOut) {
        let (b, w) = self.ic_blade(e, None);
        let c = &mut self.ctx(out);
        line_a(c, b, w, 0.1 + 0.2 * k, [1.0, 0.86, 0.45], 0.6 * k);
        line(c, b, w, 0.03 + 0.06 * k, [1.0, 0.97, 0.85], k);
        c.light(w[0], w[1], w[2], 1.0, 0.86, 0.45, 5.0, 2.0 * k, 8);
    }

    /// port: ichigo-look.lisp IC-CINE-CHARGE — one phantom of a charge: from 9 m out at ANG (H0 up) at SPEED m/s from frame START
    /// through the victim at (VX VZ), dissolving 1 m past him; the ink streak and the white flash where it passes.
    #[allow(clippy::too_many_arguments)]
    fn ic_cine_charge(&mut self, out: &mut FrameOut, vx: f32, vz: f32, ang: f32, start: i64, cf: i64, speed: f32, h0: f32, clip: &str, shikai: bool) {
        let tt = (cf - start) as f32 / 60.0;
        let r = 9.0 - speed * tt;
        if cf >= start && r > -1.0 {
            let (cs, sn) = (f_cos(ang), f_sin(ang));
            let (x, z, y) = (vx + r * cs, vz + r * sn, h0 * max_f32(0.0, r / 9.0));
            let yaw = dir_yaw(-cs, -sn);
            let a = if r < 0.0 { 0.5 * (1.0 + r) } else { 0.5 };
            let Scene { fl, cos, fx, draw, data, .. } = self;
            let c = &mut Ctx { out, cam: &draw.camera, cos, fx, clock: draw.post.fx_clock };
            crate::draw::ichigo::ic_body_at(c, fl, data, x, y, z, yaw, clip, 0.3 * tt, a, shikai, 5.0 + 2.3 * ang);
            if f_abs(r) < 1.2 {
                line_a(c, [vx + 1.5 * cs, 1.1, vz + 1.5 * sn], [vx - 1.5 * cs, 1.0, vz - 1.5 * sn], 0.06, [0.02, 0.02, 0.03], 0.9);
                line(c, [vx + 1.2 * cs, 1.1, vz + 1.2 * sn], [vx - 1.2 * cs, 1.0, vz - 1.2 * sn], 0.025, [1.0; 3], 0.9);
            }
        }
    }
}

// ---------------------------------------------------------------- the two Getsuga Kikons (2026-12-25), in paint flakes
const CERO_VIOLET: [f32; 3] = [0.73, 0.17, 0.84];
const fn paints(a: [f32; 3], b: [f32; 3], c: [f32; 3], glow: f32) -> Paints {
    Paints { cols: [a, b, c], n: 3, glow }
}
/// The charge's gold (hot to amber), its violet, and the two together as it turns red-pink; the arc: violet, hot magenta, white-hot.
const CHARGE_GOLD: Paints = paints([1.0, 0.88, 0.50], [0.98, 0.64, 0.12], [0.80, 0.36, 0.04], 0.25);
const CHARGE_VIOLET: Paints = paints([0.68, 0.15, 0.80], [0.56, 0.08, 0.70], [0.34, 0.05, 0.50], 0.15);
const CHARGE_PINK: Paints = paints([1.0, 0.62, 0.46], [0.93, 0.25, 0.34], [0.74, 0.10, 0.42], 0.12);
const CERO_RIM: Paints = paints([0.62, 0.10, 0.66], [0.95, 0.18, 0.44], [1.0, 0.72, 0.72], 0.2);
/// The black Getsuga's body, and the white-blue of its sweep.
const BLACK_GETSUGA: Paints = paints([0.02, 0.02, 0.03], [0.05, 0.05, 0.06], [0.16, 0.16, 0.18], 0.0);
const WHITE_BLUE: Paints = paints([1.0, 1.0, 1.0], [0.80, 0.90, 1.0], [0.46, 0.62, 0.95], 0.5);

// The three painted strokes, with plain ones in their middle paint when PAINT FLAKES is off in the settings.
#[allow(clippy::too_many_arguments)]
fn band(c: &mut Ctx, at: &dyn Fn(f32) -> ([f32; 3], [f32; 3], f32), n: usize, seed: f32, k: f32, ps: &Paints, burst: f32) {
    if !crate::fx::paint::paint_band(c, at, n, seed, k, ps, burst) {
        let a = k * (1.0 - min_f32(1.0, 2.0 * burst));
        for i in 0..32 {
            let ((p0, _, w0), (p1, _, w1)) = (at(i as f32 / 32.0), at((i + 1) as f32 / 32.0));
            let [r, g, b] = ps.cols[1];
            fx_line(c, p0, p1, w0, r, g, b, a, Mode::Alpha, w1, a);
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn cut(c: &mut Ctx, p0: [f32; 3], p1: [f32; 3], m: [f32; 3], w: f32, seed: f32, k: f32, push: f32, ps: &Paints) {
    if !crate::fx::paint::paint_cut(c, p0, p1, m, w, seed, k, push, ps) {
        crate::fx::shapes::fx_crescent_wash(c, p0, p1, m, w, ps.cols[1], k, push);
    }
}
#[allow(clippy::too_many_arguments)]
fn ribbon(c: &mut Ctx, p: [f32; 3], a: [f32; 3], w0: f32, w1: f32, t: &Toon, k: f32, ps: &Paints) {
    if !crate::fx::paint::paint_ribbon(c, p, a, w0, w1, t, k, ps) {
        let ([r, g, b], q) = (ps.cols[1], [p[0] + a[0], p[1] + a[1], p[2] + a[2]]);
        fx_line(c, p, q, w0, r, g, b, k, Mode::Alpha, w1, 0.0);
    }
}

fn ease_out(u: f32) -> f32 {
    let v = 1.0 - min_f32(1.0, max_f32(0.0, u));
    1.0 - v * v
}

/// The camera plane's point round O: R at angle A.
fn on_screen(c: &Ctx, o: [f32; 3], a: f32, r: f32) -> [f32; 3] {
    let (ca, sa) = (r * f_cos(a), r * f_sin(a));
    [0, 1, 2].map(|j| o[j] + ca * c.cam.right[j] + sa * c.cam.upv[j])
}

/// A filled disc facing the camera: centre O, radius R, RGB at alpha A.
fn disc(c: &mut Ctx, o: [f32; 3], r: f32, rgb: [f32; 3], a: f32, mode: Mode) {
    let (rt, up) = (c.cam.right, c.cam.upv);
    let pt = |i: usize| {
        let t = i as f32 * std::f32::consts::TAU / 48.0;
        [0, 1, 2].map(|j| o[j] + r * (f_cos(t) * rt[j] + f_sin(t) * up[j]))
    };
    crate::fx::shapes::fx_fan(c, o, 48, &pt, rgb, a, a, mode);
}

/// A band's own light under its flakes, so a thin rim reads as one line: RGB, alpha A, WID x its half-thickness.
fn under(c: &mut Ctx, at: &dyn Fn(f32) -> ([f32; 3], [f32; 3], f32), rgb: [f32; 3], a: f32, wid: f32, mode: Mode) {
    for i in 0..48 {
        let ((p0, _, w0), (p1, _, w1)) = (at(i as f32 / 48.0), at((i + 1) as f32 / 48.0));
        fx_line(c, p0, p1, wid * w0, rgb[0], rgb[1], rgb[2], a, mode, wid * w1, a);
    }
}

/// A blade burning in PS from base B to tip W, the flames streaming up off it, presence K.
fn blade_fire(c: &mut Ctx, b: [f32; 3], w: [f32; 3], k: f32, ps: &Paints) {
    if k < 0.02 {
        return;
    }
    let d = [0, 1, 2].map(|j| w[j] - b[j]);
    for i in 0..7 {
        let f = (i as f32 + 0.5) / 7.0;
        let p = [0, 1, 2].map(|j| b[j] + f * d[j]);
        let l = (0.45 + 0.5 * f) * (0.8 + 0.2 * f_sin(9.0 * c.clock + 2.1 * i as f32));
        ribbon(c, p, [0.22 * d[0], l + 0.22 * d[1], 0.22 * d[2]], 0.24 * k, 0.0, &Toon { sway: 0.10, segs: 6, ..Toon::new(-91.0 - i as f32, 0.0) }, k, ps);
    }
    ribbon(c, b, d, 0.22 * k, 0.10 * k, &Toon { segs: 6, ..Toon::new(-99.0, 0.0) }, k, ps);
}

/// The swing as one wedge of light behind the blade (base B, tip W), U through it.
fn cut_wedge(c: &mut Ctx, b: [f32; 3], w: [f32; 3], u: f32, ps: &Paints) {
    let k = 1.0 - u;
    for i in 0..3 {
        let o = 0.35 + 0.4 * i as f32;
        let p0 = [w[0] - 0.4 * c.cam.right[0], w[1] + 2.4, w[2] - 0.4 * c.cam.right[2]];
        let m = [0.5 * (b[0] + w[0]) + o * c.cam.right[0], 1.6, 0.5 * (b[2] + w[2]) + o * c.cam.right[2]];
        cut(c, p0, w, m, 0.34 - 0.08 * i as f32, 31.0 + i as f32, k, 0.1, ps);
    }
}

/// The gold orb P (radius R) with four long needles of light, U grown.
fn cero_orb(c: &mut Ctx, p: [f32; 3], r: f32, u: f32) {
    disc(c, p, 1.5 * r, GOLD, 0.35, Mode::Add);
    disc(c, p, r, [1.0, 0.93, 0.62], 0.95, Mode::Alpha);
    for i in 0..4 {
        let a = 0.12 + i as f32 * std::f32::consts::FRAC_PI_2;
        let (q0, q1) = (on_screen(c, p, a, 1.1 * r), on_screen(c, p, a, r + if i % 2 == 0 { 2.8 } else { 1.8 } * u));
        fx_line(c, q0, q1, 0.05, 1.0, 0.98, 0.9, 0.95, Mode::Add, 0.0, 0.0);
    }
    c.light(p[0], p[1], p[2], GOLD[0], GOLD[1], GOLD[2], 6.0, 3.0, 8);
}

/// The Gran Rey Cero folding into the Getsuga at O, F frames in (56 long), T seconds: 0-9 a gold hook, 9-18 a violet square with gold
/// corners round a dark disc, then four hooked blades (gold inside, violet outside) wheeling out round it, going red-pink from 34.
fn cero_charge(c: &mut Ctx, o: [f32; 3], ff: f32, t: f32) {
    // an arc on the camera plane: centre Q, radius R from angle A0 over SPAN, half-thickness W at its fat end (needle at the other)
    let arc = |c: &mut Ctx, q: [f32; 3], r: f32, a0: f32, span: f32, w: f32, n: usize, seed: f32, ps: &Paints| {
        let (rt, up) = (c.cam.right, c.cam.upv);
        let at = move |u: f32| {
            let a = a0 + span * u;
            let d = [0, 1, 2].map(|j| f_cos(a) * rt[j] + f_sin(a) * up[j]);
            ([0, 1, 2].map(|j| q[j] + r * d[j]), d, w * duel_sim::math::f_sqrt(max_f32(0.0, u * (1.0 - u))) * (1.0 + u))
        };
        band(c, &at, n, seed, 1.0, ps, 0.0);
    };
    if ff < 9.0 {
        arc(c, o, 0.35 + 0.05 * ff, 0.6, 4.6, 0.16, 60, 11.0, &CHARGE_GOLD);
        c.light(o[0], o[1], o[2], GOLD[0], GOLD[1], GOLD[2], 7.0, 2.5, 8);
        return;
    }
    if ff < 18.0 {
        let r = 1.0 + 0.07 * (ff - 9.0);
        let rot = std::f32::consts::FRAC_PI_4 + 0.1;
        for i in 0..4 {
            let (a0, a1) = (rot + i as f32 * std::f32::consts::FRAC_PI_2, rot + (i + 1) as f32 * std::f32::consts::FRAC_PI_2);
            let (p0, p1) = (on_screen(c, o, a0, 1.45 * r), on_screen(c, o, a1, 1.45 * r));
            let mid = [0, 1, 2].map(|j| 0.5 * (p0[j] + p1[j]));
            cut(c, p0, p1, mid, 0.28, 17.0 + i as f32, 1.0, 0.0, &CHARGE_VIOLET);
            let (g0, g1) = (on_screen(c, o, a0 - 0.2, 1.28 * r), on_screen(c, o, a0 + 0.2, 1.28 * r));
            cut(c, g0, g1, p0, 0.12, 23.0 + i as f32, 1.0, 0.0, &CHARGE_GOLD);
        }
        disc(c, o, 0.86 * r, CERO_CORE, 0.95, Mode::Alpha);
        c.light(o[0], o[1], o[2], CERO_VIOLET[0], CERO_VIOLET[1], CERO_VIOLET[2], 8.0, 2.5, 8);
        return;
    }
    let u = (ff - 18.0) / 38.0;
    let (r, rot) = (0.9 + 3.6 * ease_out(u), 0.4 - 7.5 * u * u - 1.5 * u);
    let pink = ff >= 34.0;
    disc(c, o, 0.62, CERO_CORE, 0.95, Mode::Alpha);
    for i in 0..4 {
        let a0 = rot + i as f32 * std::f32::consts::FRAC_PI_2;
        // each blade an arc whose own centre is off the disc's: it leaves the disc's edge and hooks round
        let q = on_screen(c, o, a0, 0.52 * r);
        arc(c, q, 0.56 * r, a0 + 2.9, 2.7, 0.24 * r, 110, 41.0 + i as f32, if pink { &CHARGE_PINK } else { &CHARGE_VIOLET });
        arc(c, q, 0.47 * r, a0 + 3.0, 2.5, 0.13 * r, 60, 51.0 + i as f32, &CHARGE_GOLD);
    }
    arc(c, o, 0.70, rot, 5.9, 0.11, 46, 61.0, if pink { &CERO_RIM } else { &CHARGE_GOLD });
    // torn slabs thrown past
    for i in 0..14 {
        let h = |k: f32| crate::fx::shapes::hash01(i as f32 * 3.1 + k, 5.0);
        let s = duel_sim::math::f_mod(h(1.0) + 1.4 * t, 1.0);
        let p = on_screen(c, o, std::f32::consts::TAU * h(2.0), 1.2 + 6.0 * s);
        let d = [c.cam.right, c.cam.upv].map(|v| v.map(|x| x * (h(3.0) - 0.5)));
        crate::fx::shapes::fx_shard(c, p[0], p[1], p[2], d[0][0] + d[1][0], d[0][1] + d[1][1] + 0.4, d[0][2] + d[1][2], 0.3 + 0.5 * h(4.0), 0.16, 0.1, 70.0 + i as f32, PAL_ASH, 0.9 * (1.0 - s), 0.0);
    }
    let l = if pink { [0.95, 0.25, 0.42] } else { CERO_VIOLET };
    c.light(o[0], o[1], o[2], l[0], l[1], l[2], 11.0, 3.5, 9);
}

/// The Cero Getsuga passing behind Q: a circle of radius R on the camera plane, its near edge GAP metres to the camera's right of him
/// (falling below 0 as it sweeps over him): dark inside with magenta glitter, a thin violet to magenta rim, white-hot outside, dust
/// sheets across it. BURST seconds after it broke (0: whole).
fn cero_arc(c: &mut Ctx, q: [f32; 3], r: f32, gap: f32, k: f32, burst: f32) {
    let (rt, up, eye) = (c.cam.right, c.cam.upv, c.cam.eye);
    let to = [q[0] - eye[0], 0.0, q[2] - eye[2]];
    let tl = max_f32(0.1, hypot(to[0], to[2]));
    let o = [0, 1, 2].map(|j| q[j] + 1.6 * to[j] / tl + (r + gap) * rt[j] + 1.2 * up[j]);
    let at = |rr: f32, wm: f32| {
        move |u: f32| {
            let a = 1.75 + 2.9 * u;
            let d = [0, 1, 2].map(|j| f_cos(a) * rt[j] + f_sin(a) * up[j]);
            ([0, 1, 2].map(|j| o[j] + rr * d[j]), d, wm * (0.35 + 0.65 * f_sin(std::f32::consts::PI * u)))
        }
    };
    if burst <= 0.0 {
        disc(c, o, r, [0.05, 0.025, 0.09], 0.88, Mode::Alpha);
        // the white heat outside the rim, fading into the dust
        let g = at(r + 0.9, 1.0);
        for i in 0..28 {
            let ((p0, _, _), (p1, _, _)) = (g(i as f32 / 28.0), g((i + 1) as f32 / 28.0));
            let e = f_sin(std::f32::consts::PI * (i as f32 + 0.5) / 28.0);
            fx_line(c, p0, p1, 1.5 * e, 1.0, 0.86, 0.80, 0.55 * k * e, Mode::Alpha, 1.5 * e, 0.55 * k * e);
        }
        for i in 0..44 {
            let h = |j: f32| crate::fx::shapes::hash01(i as f32 * 5.3 + j, 9.0);
            let p = on_screen(c, o, 1.7 + 3.0 * h(1.0), r * (0.45 + 0.52 * h(2.0)));
            let tw = 0.5 + 0.5 * f_sin(20.0 * c.clock + 9.0 * h(3.0));
            line(c, p, [p[0], p[1] + 0.05, p[2]], 0.02 + 0.03 * h(4.0), [1.0, 0.36, 0.63], tw);
        }
        under(c, &at(r, 0.30), [0.95, 0.14, 0.42], 0.95 * k, 1.0, Mode::Alpha);
        under(c, &at(r + 0.42, 0.24), [1.0, 0.94, 0.90], 0.95 * k, 1.0, Mode::Alpha);
        // the dust sheets lying over it
        for i in 0..5 {
            let h = |j: f32| crate::fx::shapes::hash01(i as f32 * 2.9 + j, 13.0);
            let (y, s) = (-1.4 + 0.75 * i as f32, 0.6 * f_sin(0.8 * c.clock + i as f32));
            let p0 = [0, 1, 2].map(|j| q[j] - 0.9 * to[j] / tl + (-7.0 + s) * rt[j] + (y + 0.8 * h(1.0)) * up[j]);
            let p1 = [0, 1, 2].map(|j| p0[j] + 14.0 * rt[j] + (1.4 * h(2.0) - 0.7) * up[j]);
            fx_line(c, p0, p1, 0.35 + 0.3 * h(3.0), 0.66, 0.30, 0.17, 0.30, Mode::Alpha, 0.2, 0.05);
        }
        c.light(q[0], q[1], q[2], 1.0, 0.3, 0.5, 9.0, 3.0 * k, 9);
    }
    band(c, &at(r, 0.26), 380, 71.0, k, &CERO_RIM, burst);
    band(c, &at(r + 0.4, 0.22), 130, 83.0, k, &CHARGE_PINK, burst);
}

/// The black strands curling into the blade (base B, tip W), U through the gathering, CF the frame, with red embers.
fn black_gather(c: &mut Ctx, b: [f32; 3], w: [f32; 3], u: f32, cf: f32) {
    for i in 0..10 {
        let h = |j: f32| crate::fx::shapes::hash01(i as f32 * 4.7 + j, 21.0);
        let f = h(1.0);
        let q = [0, 1, 2].map(|j| b[j] + f * (w[j] - b[j]));
        let (a, r) = (std::f32::consts::TAU * h(2.0) + 0.05 * cf, (1.0 - 0.75 * u) * (1.4 + 1.6 * h(3.0)));
        let p = on_screen(c, q, a, r);
        let m = on_screen(c, q, a + 1.1, 0.7 * r);
        cut(c, p, q, m, 0.13 + 0.10 * u, 101.0 + i as f32, min_f32(1.0, 4.0 * u), 0.0, &BLACK_GETSUGA);
        let e = on_screen(c, q, a + 0.5 + 0.1 * f_sin(0.4 * cf), 0.8 * r);
        line(c, e, [e[0], e[1] + 0.04, e[2]], 0.035, [0.95, 0.10, 0.12], 0.6 + 0.4 * f_sin(0.7 * cf + i as f32));
    }
}

/// Black brush strokes breaking out from O on the pale ground, U through the beat: long curled strokes thrown out, drying at the end.
fn brush_burst(c: &mut Ctx, o: [f32; 3], u: f32) {
    let g = ease_out(min_f32(1.0, 5.0 * u));
    let k = 1.0 - max_f32(0.0, (u - 0.8) / 0.2);
    let (rt, up) = (c.cam.right, c.cam.upv);
    for i in 0..11 {
        let h = |j: f32| crate::fx::shapes::hash01(i as f32 * 6.1 + j, 33.0);
        let a = std::f32::consts::TAU * (i as f32 + 0.6 * h(1.0)) / 11.0;
        // (shorter toward the title's side)
        let l = g * (1.5 + 2.3 * h(2.0)) * (1.0 + 0.12 * u) * if f_cos(a) < 0.0 { 0.75 } else { 1.0 };
        let (curl, w) = (if i % 2 == 0 { 1.0 } else { -1.0 } * (0.5 + 0.8 * h(4.0)), 0.13 + 0.12 * h(3.0));
        // out and curling over at the end, thick at the shoulder and thin at both ends
        let at = move |s: f32| {
            let (r, t) = (l * f_sin(1.75 * s), a + curl * s * s * s);
            let d = [0, 1, 2].map(|j| f_cos(t) * rt[j] + f_sin(t) * up[j]);
            ([0, 1, 2].map(|j| o[j] + r * d[j]), [0, 1, 2].map(|j| f_cos(t) * up[j] - f_sin(t) * rt[j]), w * (0.12 + f_sin(3.0 * s) * (1.0 - 0.4 * s)))
        };
        under(c, &at, [0.03, 0.03, 0.04], k, 0.55, Mode::Alpha);
        band(c, &at, 54, 201.0 + i as f32, k, &BLACK_GETSUGA, 0.0);
    }
}

/// The ring's two points seen from inside it, over and under him (P his place): a black V hanging, a black Λ standing, U through.
fn ring_points(c: &mut Ctx, p: [f32; 3], u: f32) {
    let (rt, up) = (c.cam.right, c.cam.upv);
    for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
        let q = |x: f32, y: f32| [0, 1, 2].map(|j| p[j] + x * rt[j] + s * y * up[j]);
        let (tip, far) = (0.95 - 0.25 * u, 6.0);
        crate::fx::shapes::fx_fan(c, q(0.0, tip), 1, &|i| q(if i == 0 { -1.9 } else { 1.9 }, far), [0.02, 0.02, 0.03], 1.0, 1.0, Mode::Alpha);
        // (the lower one stands in the floor: no flakes under it)
        for e in if i == 0 { [-1.0f32, 1.0].iter() } else { [].iter() } {
            let at = |t: f32| (q(e * 1.85 * t, tip + (far - tip) * t), [e * rt[0], e * rt[1], e * rt[2]], 0.05 + 0.18 * t);
            band(c, &at, 46, 333.0 + e, 1.0, &BLACK_GETSUGA, 0.0);
        }
    }
    // grey smoke streaming out from between them
    for i in 0..10 {
        let h = |j: f32| crate::fx::shapes::hash01(i as f32 * 3.7 + j, 47.0);
        let (e, y) = (if i % 2 == 0 { 1.0 } else { -1.0 }, 1.6 * (h(1.0) - 0.5));
        let q = |x: f32, y: f32| [0, 1, 2].map(|j| p[j] + x * rt[j] + y * up[j]);
        fx_line(c, q(e * 0.6, 0.3 * y), q(e * (4.0 + 3.0 * h(2.0)), 2.2 * y), 0.1, 0.42, 0.43, 0.45, 0.0, Mode::Alpha, 1.2, 0.28);
    }
}

/// 漆黒の月牙: the ring standing in the plane from A's feet (PX PZ) along (UX UZ), D to him, its gap at Ichigo and its thick side
/// past the other: a black band of flakes; GROW 0..1 its birth, K the rim's presence, GLOW the white light inside, its rays and the
/// clouds it tears away.
fn black_ring(c: &mut Ctx, (px, pz, ux, uz, d): (f32, f32, f32, f32, f32), grow: f32, k: f32, glow: f32) {
    let (h, cy, ry) = (0.5 * d, 2.7, 3.1);
    let on = |th: f32, s: f32| {
        let (ct, st) = (f_cos(th), f_sin(th));
        [px + ux * (h - s * h * ct), max_f32(0.03, cy + s * ry * st), pz + uz * (h - s * h * ct)]
    };
    let o = [px + ux * h, cy, pz + uz * h];
    if glow > 0.02 {
        let edge = |i: usize| on(i as f32 * std::f32::consts::TAU / 48.0, 0.99 * grow);
        crate::fx::shapes::fx_fan(c, o, 48, &edge, [0.93, 0.94, 0.95], 0.70 * glow, 0.98 * glow, Mode::Alpha);
        for i in 0..16 {
            // the rays outside it
            let th = i as f32 * std::f32::consts::TAU / 16.0 + 0.1 * f_sin(2.0 * i as f32);
            let fl = 0.85 + 0.15 * f_sin(1.7 * i as f32 + 5.0 * c.clock);
            fx_line(c, on(th, 1.05 * grow), on(th, grow * (1.6 + 0.7 * f_abs(f_sin(2.3 * i as f32)))), 0.22, 0.88, 0.89, 0.90, 0.42 * glow * fl, Mode::Alpha, 0.65, 0.0);
        }
        c.light(o[0], o[1], o[2], 1.0, 1.0, 1.0, 12.0, 4.0 * glow, 9);
    }
    let (g0, g1) = (deg(20.0), deg(340.0));
    let rim = move |s: f32, w: f32| {
        move |u: f32| {
            let th = g0 + (g1 - g0) * u;
            let p = on(th, s);
            let q = on(th, s + 0.1);
            let l = max_f32(1e-3, crate::fx::f_hypot3(q[0] - p[0], q[1] - p[1], q[2] - p[2]));
            let e = max_f32(0.0, f_sin(std::f32::consts::PI * u));
            (p, [0, 1, 2].map(|j| (q[j] - p[j]) / l), w * (0.10 + 0.90 * e * duel_sim::math::f_sqrt(e)))
        }
    };
    under(c, &rim(1.05 * grow, 0.60), [0.02, 0.02, 0.03], k, 1.0, Mode::Alpha);
    band(c, &rim(1.08 * grow, 0.70), (330.0 * grow) as usize, 301.0, k, &BLACK_GETSUGA, 0.0);
    // its torn edge, blown outward
    band(c, &rim(1.30 * grow, 0.42), (70.0 * grow * k) as usize, 317.0, 0.6 * k, &BLACK_GETSUGA, 0.0);
}

/// The slash on him: two thick black bars, a pale blue light along their edges, U through it.
fn black_bars(c: &mut Ctx, q: [f32; 3], u: f32) {
    let (g, k) = (ease_out(min_f32(1.0, 6.0 * u)), 1.0 - max_f32(0.0, (u - 0.45) / 0.55));
    for (i, a) in [0.62f32, 0.86].into_iter().enumerate() {
        let o = on_screen(c, q, a + std::f32::consts::FRAC_PI_2, 0.55 - 1.1 * i as f32);
        let (p0, p1) = (on_screen(c, o, a, 5.0 * g), on_screen(c, o, a, -5.0 * g));
        fx_line(c, p0, p1, 0.42 * k, 0.72, 0.84, 1.0, 0.9 * k, Mode::Add, 0.42 * k, 0.9 * k);
        cut(c, p0, p1, o, 0.34, 401.0 + i as f32, k, 0.25, &BLACK_GETSUGA);
        cut(c, p1, p0, o, 0.30, 411.0 + i as f32, k, 0.25, &BLACK_GETSUGA);
    }
}

/// port: ichigo-look.lisp VFX-IC-SPLIT — RAKUGA's split: a jagged ink gash L m from (PX PZ) along (UX UZ), a yellow-white ember in it.
fn vfx_ic_split(c: &mut Ctx, px: f32, pz: f32, ux: f32, uz: f32, l: f32, k: f32) {
    let (n, rx, rz) = (14, -uz, ux);
    let pt = |j: i32| {
        let s = l * (j as f32 / n as f32);
        let o = (0.18 * f_sin(2.7 * j as f32)) * (1.0 - j as f32 / n as f32);
        ((px + s * ux) + o * rx, (pz + s * uz) + o * rz)
    };
    for i in 0..n {
        let ((x0, z0), (x1, z1)) = (pt(i), pt(i + 1));
        let w = 0.32 * (1.0 - 0.8 * (i as f32 / n as f32));
        fx_line(c, [x0, 0.03, z0], [x1, 0.03, z1], w, 0.02, 0.02, 0.03, k, Mode::Alpha, 0.85 * w, k);
        fx_line(c, [x0, 0.04, z0], [x1, 0.04, z1], 0.3 * w, 1.0, 0.9, 0.55, 0.9 * k, Mode::Add, 0.25 * w, 0.9 * k);
    }
}

/// port: ichigo-look.lisp VFX-IC-CHAIN-WRAP — two coils of blood chain round the fighter at Q's chest and thighs, turning with TM.
fn vfx_ic_chain_wrap(c: &mut Ctx, q: [f32; 3], tm: f32, k: f32) {
    for hy in [1.2f32, 0.6] {
        for i in 0..8 {
            let a0 = (0.05 * tm) * hy + i as f32 * 0.785;
            let a1 = (0.05 * tm) * hy + (i + 1) as f32 * 0.785;
            crate::draw::ichigo::vfx_ic_chain(
                c,
                [q[0] + 0.42 * f_cos(a0), hy + 0.04 * i as f32, q[2] + 0.42 * f_sin(a0)],
                [q[0] + 0.42 * f_cos(a1), hy + 0.04 * (i + 1) as f32, q[2] + 0.42 * f_sin(a1)],
                k,
            );
        }
    }
}

/// port: ichigo-look.lisp IC-FLAME-SHEETS — N wide flat flame ribbons along an arc of SPAN radians and radius R at (CX CY CZ) facing
/// YAW, each flowing back and curling at the tips, broad at the base and narrowing to a point: a black sheet, a blood-red one riding
/// on it, an ember core on every third (presence K, time TM).
#[allow(clippy::too_many_arguments, clippy::approx_constant)] // (the Lisp's own `pi*` 3.14159)
fn ic_flame_sheets(c: &mut Ctx, cx: f32, cy: f32, cz: f32, yaw: f32, r: f32, span: f32, k: f32, tm: f32, n: usize) {
    use crate::fx::shapes::{tongue, PAL_BLACK_SMOKE, PAL_BLOOD, PAL_EMBER, TOON_FLAME};
    let (fx, fz, pi) = (fwd_x(yaw), fwd_z(yaw), 3.14159f32);
    for i in 0..n {
        let fi = i as f32;
        let u = (fi + 0.5) / n as f32;
        let a = span * (u - 0.5);
        let (ca, sa, sg) = (f_cos(a), f_sin(a), if a < 0.0 { -1.0 } else { 1.0 });
        let env = f_sin(pi * u);
        let (px, py, pz) = (cx + r * ca * fx, cy + r * sa, cz + r * ca * fz);
        let len = r * (0.9 + 1.7 * env) * (0.9 + 0.1 * f_sin(4.0 * tm + 1.9 * fi));
        let cur = 0.9 * (1.0 - env);
        let ax = len * (-0.9 * fx + cur * sg * -sa * fx);
        let ay = len * (cur * sg * ca);
        let az = len * (-0.9 * fz + cur * sg * -sa * fz);
        let (w, sway, ph, sd) = (r * (0.14 + 0.3 * env), 0.14 * len, 3.0 * tm + 1.3 * fi, 2.0 * fi); // (one seed a sheet)
        tongue(c, [px, py, pz], [ax, ay, az], w, PAL_BLACK_SMOKE + TOON_FLAME, 0.95 * k, sd, ph, sway, 12, 0.0);
        let q = |o: f32| [px + o * r * fx, py, pz + o * r * fz];
        tongue(c, q(0.04), [0.85 * ax, 0.85 * ay, 0.85 * az], 0.8 * w, PAL_BLOOD + TOON_FLAME, 0.85 * k, sd + 50.0, ph + 1.1, 1.2 * sway, 10, 0.0);
        if i % 3 == 0 {
            tongue(c, q(0.06), [0.7 * ax, 0.7 * ay, 0.7 * az], 0.3 * w, PAL_EMBER, 0.8 * k, sd + 90.0, ph + 2.0, 1.1 * sway, 8, 0.0);
        }
    }
}
