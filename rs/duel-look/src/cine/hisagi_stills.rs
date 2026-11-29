//! port: duel/lisp/hisagi-stills.lisp's held stills, their looks: HS-STRIP-CINE (a clip strip's frame, 83940+3i+v; the pose is the
//! sim's HS-STRIP-POSE), HS-LOOK-CINE (the Shikai's model sheet, 83980+k) and HS-BK-LOOK-CINE (the Bankai's, 83986+k). Each is one AT
//! at frame 0: him alone on a white card, a cinematic shot, the lens; no DURING.
use super::Card;
use crate::scene::Scene;
use duel_sim::cl::min_f32;
use duel_sim::ecs::Entity;
use duel_sim::hisagi::cine::HsCine;
use duel_sim::state::Match;

/// The moves whose strips frame him from farther (HS-STRIP-CINE's FAR: the Shikai's long throws, 刈's 2.4-3 m, 縛雷's).
const FAR: [&str; 16] = [
    "hs-k1", "hs-raiden", "hs-kikon", "hs-k2s", "hs-shibari", "hs-k2", "hs-k3h", "hs-modoshi", "hs-k3", "hs-n2a", "hs-n2c", "hs-as2",
    "hs-as2b", "hs-n3b", "hs-sa-hoden", "hs-as1",
];

impl<'d> Scene<'d> {
    /// A still's AT forms at frame CF (only frame 0 has any).
    pub(crate) fn hisagi_still_at(&mut self, m: &Match, k: HsCine, cf: i64, a: Entity) {
        if cf != 0 {
            return;
        }
        match k {
            HsCine::StripStill => self.strip_still(m, a),
            HsCine::LookStill => {
                let k = m.hs_stills.look_k;
                self.sheet(m, a, if k == 5 && self.portrait_p() { None } else { Some(("*HS-LOOK-SHOTS*", k)) })
            }
            HsCine::BkLookStill => {
                let k = m.hs_stills.bk_look_k;
                self.sheet(m, a, if k == 4 && self.portrait_p() { None } else { Some(("*HS-BK-LOOK-SHOTS*", k)) })
            }
            _ => unreachable!("not a still: {k:?}"),
        }
    }

    /// port: HS-STRIP-CINE's AT 0 — A alone on a white card (the pose: the sim's HS-STRIP-POSE), the shot by the slot's reach and the
    /// view (v 0 his right side, else 33 deg to his left; the Bankai's long reach wider), lens 40.
    fn strip_still(&mut self, m: &Match, a: Entity) {
        self.card(Some(Card::White), Some(a));
        let s = duel_sim::hisagi::stills::slot(m.data, &m.hs_stills);
        let far = s.mv.is_some_and(|n| FAR.contains(&n));
        let wide = s.form.is_some() && s.dist >= 4.0;
        let v0 = m.hs_stills.fv[1] == 0;
        let dist = s.dist;
        match (wide, v0) {
            (true, true) => self.shot_on(m, a, -90.0, 12.0, 1.6, 1.2, min_f32(4.6, 0.55 * dist), 0.0),
            (true, false) => self.shot_on(m, a, 33.0, 11.0, 1.8, 1.2, 2.4, 0.0),
            (false, true) => {
                let ahead = if far { min_f32(3.2, 0.5 * dist) } else { 0.6 };
                self.shot_on(m, a, -90.0, if far { 9.5 } else { 5.2 }, 1.2, 1.0, ahead, 0.0)
            }
            (false, false) => self.shot_on(m, a, 33.0, if far { 8.0 } else { 4.8 }, 1.4, 1.0, if far { 1.6 } else { 0.3 }, 0.0),
        }
        self.lens(40.0, 0.0);
    }

    /// port: HS-LOOK-CINE / HS-BK-LOOK-CINE's AT 0 — the sheet's shot (table, row; None: `*hs-look-weapon-tall*`, the weapon close-up
    /// on a tall screen): A alone on a white card in the shot's clip, the camera ANG round his facing, DIST, H high, at LOOK, OFF to
    /// the left, the lens.
    fn sheet(&mut self, m: &Match, a: Entity, shot: Option<(&str, usize)>) {
        let d: &'d duel_data::Data = self.data;
        let row = match shot {
            Some((t, k)) => &d.tuning.get(t).and_then(|v| v.as_array()).unwrap_or_else(|| panic!("tuning: {t}"))[k],
            None => d.tuning.get("*HS-LOOK-WEAPON-TALL*").expect("tuning: *HS-LOOK-WEAPON-TALL*"),
        };
        let r = row.as_array().expect("a shot row");
        let x = |i: usize| r[i].as_f64().expect("a number") as f32;
        let clip: &'d str = r[6].as_str().expect("a clip");
        self.card(Some(Card::White), Some(a));
        self.clip(m, a, clip, 0.0, 1.0, 0.0);
        self.shot_on(m, a, x(0), x(1), x(2), x(3), 0.0, x(5));
        self.lens(x(4), 0.0);
    }
}
