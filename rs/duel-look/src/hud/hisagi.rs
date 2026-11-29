//! port: duel/lisp/hisagi-draw.lisp's HUD bits (DUEL_HISAGI §29): the plate's status tag (HS-HUD-TAG, HS-BK-HUD-TAG: the :hud-tag
//! hooks), the portrait label (HS-HUD-LABEL: the meter's :label) and the one-hand deck's sickle dot (HS-DECK: the :deck hook). The
//! Bankai's pointer seals 散 / 聚 and 鎌 / 絞 are `*lhud-fighters*`' FORMS rows, picked by the tag (hud/data.rs `seals`). Constants:
//! 0 B.
use duel_sim::components::Form;
use duel_sim::ecs::Entity;
use duel_sim::hisagi::state::Sickle;
use duel_sim::state::Match;

/// `(hs e)` read without writing: a fighter without HSS reads MAKE-HSS's defaults (the sickle in hand, no unlock).
fn sickle_kin(m: &Match, e: Entity) -> (Sickle, bool) {
    m.hss.get(e).map_or((Sickle::In, false), |s| (s.state, s.kin))
}

/// port: hisagi-draw.lisp HS-HUD-TAG — the Shikai's tag: the sickle in hand, out, returning; " KIN" after it while a cancel's unlock
/// is on (LHUD-TAG-SEGMENTS draws 近).
pub fn hud_tag(m: &Match, e: Entity) -> &'static str {
    match sickle_kin(m, e) {
        (Sickle::In, true) => "KAZESHINI IN KIN",
        (Sickle::Ret, true) => "KAZESHINI ... KIN",
        (Sickle::Out, true) => "KAZESHINI OUT KIN",
        (Sickle::In, false) => "KAZESHINI IN",
        (Sickle::Ret, false) => "KAZESHINI ...",
        (Sickle::Out, false) => "KAZESHINI OUT",
    }
}

/// port: hisagi-draw.lisp HS-BK-HUD-TAG — the Bankai's tag (both modes): the mode's meter name, RANGED / BIND (the seals read it),
/// " KIN" after it while a cancel's unlock is on.
pub fn bk_hud_tag(m: &Match, e: Entity) -> &'static str {
    let bind = m.fighter.get(e).is_some_and(|f| f.form == Form::BankaiBind);
    match (bind, sickle_kin(m, e).1) {
        (true, true) => "BIND KIN",
        (true, false) => "BIND",
        (false, true) => "RANGED KIN",
        (false, false) => "RANGED",
    }
}

/// port: hisagi-draw.lisp HS-HUD-LABEL — the portrait label.
pub fn hud_label(_kit: &duel_data::Kit) -> &str {
    "KAZESHINI"
}

/// port: hisagi-draw.lisp HS-DECK — a dot above the thumb (CX CY, D the CSS px), lit while the sickle is in hand.
pub fn deck(ui: &mut Vec<f32>, m: &Match, e: Entity, cx: f32, cy: f32, d: f32) {
    let r = d * 52.0;
    let c = if sickle_kin(m, e).0 == Sickle::In { [0.93, 0.93, 0.9, 1.0] } else { [0.3, 0.3, 0.32, 0.6] };
    crate::canvas::ui_rect(ui, cx - 3.0 * d, cy - r - 3.0 * d, 6.0 * d, 6.0 * d, c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_data::Data;

    /// HS-HUD-TAG and HS-BK-HUD-TAG on every sickle state, mode and unlock (hisagi-draw.lisp 1858-1869), and HS-DECK's dot lit only
    /// with the sickle in hand: debug 83000's Hisagi (P1), his HSS and form set by hand.
    #[test]
    fn tags_and_deck_follow_his_state() {
        let d: &'static Data = Box::leak(Box::new(Data::embedded()));
        let mut m = Match::new(d);
        let mut s = duel_sim::cpu::Search::new();
        duel_sim::flow::go_title(&mut m);
        duel_sim::debug::debug_command(&mut m, &mut s, 83000);
        assert_eq!(m.unported, None);
        let e = m.p1;
        assert_eq!(hud_tag(&m, e), "KAZESHINI IN");
        for (st, kin, want) in [
            (Sickle::In, false, "KAZESHINI IN"),
            (Sickle::Out, false, "KAZESHINI OUT"),
            (Sickle::Ret, false, "KAZESHINI ..."),
            (Sickle::In, true, "KAZESHINI IN KIN"),
            (Sickle::Out, true, "KAZESHINI OUT KIN"),
            (Sickle::Ret, true, "KAZESHINI ... KIN"),
        ] {
            let h = duel_sim::hisagi::state::hs(&mut m, e);
            (h.state, h.kin) = (st, kin);
            assert_eq!(hud_tag(&m, e), want);
            let mut ui = vec![];
            deck(&mut ui, &m, e, 100.0, 200.0, 1.0);
            let c = if st == Sickle::In { [0.93, 0.93, 0.9, 1.0] } else { [0.3, 0.3, 0.32, 0.6] };
            assert_eq!(ui.len(), 6 * 8, "one rect");
            assert_eq!((ui[0], ui[1], &ui[4..8]), (97.0, 145.0, &c[..]), "{st:?}: the dot 52 px above the thumb, lit only in hand");
        }
        for (form, kin, want) in
            [(Form::Bankai, false, "RANGED"), (Form::Bankai, true, "RANGED KIN"), (Form::BankaiBind, false, "BIND"), (Form::BankaiBind, true, "BIND KIN")]
        {
            m.fighter.get_mut(e).unwrap().form = form;
            duel_sim::hisagi::state::hs(&mut m, e).kin = kin;
            assert_eq!(bk_hud_tag(&m, e), want);
        }
        assert_eq!(hud_label(&d.kits.kits["hisagi"]["base"]), "KAZESHINI");
    }

    /// tests/duel-rules/hisagi.lisp line 1007: the tag labels made once (ichigo.lisp `*ic-bunshin-labels*`, draw/ichigo.rs BUNSHIN)
    /// are the strings `(format nil "BUNSHIN x~d" n)` made.
    #[test]
    fn hisagi_lisp_bunshin_labels() {
        assert!((0..4).all(|n| crate::draw::ichigo::BUNSHIN[n] == format!("BUNSHIN x{n}")));
    }

    /// tests/duel-rules/hisagi.lisp line 1110: LHUD-TAG-KIN strips " KIN" (`(lhud-tag-kin nil)`: the Rust's NIL tag is ""), LHUD-SEALS
    /// picks 散 / 聚 and 鎌 / 絞 by the tag with " KIN" on it, LHUD-TAG-SEGMENTS draws 近 after the tag.
    #[test]
    fn hisagi_lisp_lhud_tag_kin() {
        use crate::hud::data::{seal, tag_kin, tag_segments, HudData, Segs};
        let d = Data::embedded();
        let hd = HudData::new(&d);
        let seals = |tag: &str| hd.seals(hd.fighter(8), "FUSHI NO KOJO", tag).iter().map(|s| seal(s).0).collect::<Vec<_>>();
        let segs = |label: &str, tag: &str| {
            let mut s = Segs::default();
            tag_segments(label, tag, &mut s);
            s.iter().map(|(a, b)| (a.to_string(), b)).collect::<Vec<_>>()
        };
        let sg = |v: &[(&str, bool)]| v.iter().map(|(a, b)| (a.to_string(), *b)).collect::<Vec<_>>();
        assert_eq!(tag_kin("RANGED KIN"), ("RANGED", true));
        assert_eq!(tag_kin("RANGED"), ("RANGED", false));
        assert_eq!(tag_kin(""), ("", false));
        assert_eq!(seals("RANGED KIN"), ["散", "聚"]);
        assert_eq!(seals("BIND KIN"), ["鎌", "絞"]);
        assert_eq!(
            segs("HISAGI  FUSHI NO KOJO", "RANGED KIN"),
            sg(&[("FUSHI NO KOJO", false), (" · ", true), ("RANGED", false), (" · ", true), ("近", false)])
        );
        assert_eq!(segs("HISAGI", "KAZESHINI IN KIN"), sg(&[("風死", false), (" · ", true), ("IN HAND", false), (" · ", true), ("近", false)]));
        assert_eq!(segs("HISAGI", "KAZESHINI IN"), sg(&[("風死", false), (" · ", true), ("IN HAND", false)]));
    }
}
