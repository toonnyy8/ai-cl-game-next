//! port: duel/lisp/yama.lisp's HUD bits (DUEL_YAMA_CORE §3, §4): the portrait label (YAMA-HUD-LABEL: the meter's :label, which the
//! Lisp HUD reads as the kit strip's kind, HEAT / GOKUEN: plate.rs `heat`) and the Bankai's plate tag (YAMA-BK-TAG: the :hud-tag hook,
//! the marks held, which LHUD-MARKS draws next to the pointer). His deck has no hook of its own: the phone deck's kit strip and marks are
//! the plate's (deck.rs). Constants: 0 B.
use duel_sim::ecs::Entity;
use duel_sim::state::Match;

/// port: yama.lisp YAMA-HUD-LABEL — HEAT in the Shikai, GOKUEN in 爆炎.
pub fn hud_label(kit: &duel_data::Kit) -> &str {
    if kit.form == "blaze" { "GOKUEN" } else { "HEAT" }
}

/// yama.lisp `*ya-bk-tags*`: the Bankai's plate tag by the marks held (bits 東 1 / 西 2 / 南 4); "" is the Lisp's NIL.
const BK_TAGS: [&str; 8] = ["", "MARK 1", "MARK 2", "MARK 12", "MARK 3", "MARK 13", "MARK 23", "MARK 123"];

/// port: yama.lisp YAMA-BK-TAG over the marks held (None: the fighter has no YSS yet) — the tag, else "" (NIL: no fall-through to the
/// meter's name in WEBHUD-TAG).
pub fn bk_tag_of(marks: Option<i64>) -> &'static str {
    // (marks outside 0-7 panic, as the Lisp's SVREF errs: YAMA-MARK! sets only bits 1 / 2 / 4)
    marks.map_or("", |n| BK_TAGS[n as usize])
}

/// port: yama.lisp YAMA-BK-TAG — the Bankai's :hud-tag: the marks held (LHUD-MARKS draws them by the pointer), else NIL. Reads E's YSS
/// without making one (`yss`, never `ys`).
pub fn bk_tag(m: &Match, e: Entity) -> &'static str {
    bk_tag_of(m.yss.get(e).map(|s| s.marks))
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_data::Data;

    /// YAMA-HUD-LABEL by form (yama.lisp 526), and YAMA-BK-TAG's every marks value (yama.lisp 877-882), NIL without YSS or marks.
    #[test]
    fn label_and_bk_tag_follow_his_state() {
        let d = Data::embedded();
        let ya = &d.kits.kits["yamamoto"];
        assert_eq!(hud_label(&ya["base"]), "HEAT");
        assert_eq!(hud_label(&ya["blaze"]), "GOKUEN");
        assert_eq!(bk_tag_of(None), "");
        let want = ["", "MARK 1", "MARK 2", "MARK 12", "MARK 3", "MARK 13", "MARK 23", "MARK 123"];
        for (n, w) in want.iter().enumerate() {
            assert_eq!(bk_tag_of(Some(n as i64)), *w, "marks {n}");
        }
        // the HUD reads them back: the kit strip's kind (LHUD-KIT-KIND) and the marks by the pointer (LHUD-MARKS)
        use crate::hud::data::{kit_kind, marks};
        assert_eq!((kit_kind("HEAT"), kit_kind("GOKUEN"), kit_kind("MARK 13")), (4, 5, 0));
        let mut out = [""; 3];
        assert_eq!(marks(bk_tag_of(Some(5)), &mut out), 2);
        assert_eq!(out[..2], ["東", "南"]);
        assert_eq!(marks(bk_tag_of(Some(0)), &mut out), 0);
    }

    /// tests/duel-rules/yamamoto.lisp 535-540: YAMA-BK-TAG on his fighter: NIL without YSS and with no marks, MARK 13 after 東 and 南,
    /// MARK 123 after 西 (YAMA-MARK!'s bits: duel_sim::yama::state::mark_add); the same constant string each read; and through the look
    /// table, the Bankai kit's :hud-tag is this function (no unported bit).
    #[test]
    fn yamamoto_lisp_bk_tag_on_yss() {
        let d: &'static Data = Box::leak(Box::new(Data::embedded()));
        let mut m = Match::new(d);
        let mut s = duel_sim::cpu::Search::new();
        duel_sim::flow::go_title(&mut m);
        duel_sim::debug::debug_command(&mut m, &mut s, 87030);
        let a = m.p1;
        m.yss.remove(a);
        assert_eq!(bk_tag(&m, a), "", "no YSS: NIL");
        duel_sim::yama::state::ys(&mut m, a).marks = 0;
        assert_eq!(bk_tag(&m, a), "");
        let mark = |m: &mut Match, n| {
            let y = duel_sim::yama::state::ys(m, a);
            y.marks = duel_sim::yama::state::mark_add(y.marks, n);
        };
        mark(&mut m, 1);
        mark(&mut m, 3);
        assert_eq!(bk_tag(&m, a), "MARK 13");
        assert!(std::ptr::eq(bk_tag(&m, a), bk_tag(&m, a)), "a constant string (the Lisp's EQ)");
        mark(&mut m, 2);
        assert_eq!(bk_tag(&m, a), "MARK 123");
        use duel_sim::components::{Character, Form, KitId};
        let t = crate::kits::LookTable::new(d);
        let lh = t.get(KitId { character: Character::Yamamoto, form: Form::Bankai });
        assert!(!lh.unported(crate::kits::Key::HudTag) && lh.hud_tag.is_some_and(|h| h(&m, a) == "MARK 123"), "the Bankai's :hud-tag");
    }

    /// tests/duel-rules/yamamoto.lisp 603-610: the Lisp HUD's side of his marks: the Bankai's seals 東 西 南 (the first named), the
    /// Shikai's 火 城 撫, the marks by the pointer, the kit strip's kinds, and the tag line showing no mark.
    #[test]
    fn yamamoto_lisp_lhud_marks() {
        use crate::hud::data::{kit_kind, marks, seal, tag_segments, HudData, Segs};
        let d = Data::embedded();
        let hd = HudData::new(&d);
        let e = hd.fighter(1);
        let seals = |form: &str, tag: &str| hd.seals(e, form, tag).iter().map(|s| seal(s).0).collect::<Vec<_>>();
        assert_eq!(seals("ZANKA NO TACHI", "MARK 13"), ["東", "西", "南"]);
        assert_eq!(seal(&hd.seals(e, "ZANKA NO TACHI", "")[0]).1, "東 · KYOKUJITSUJIN");
        assert_eq!(seals("", "HEAT"), ["火", "城", "撫"]);
        let mut out = [""; 3];
        assert_eq!((marks("MARK 13", &mut out), &out[..2]), (2, &["東", "南"][..]));
        assert_eq!((marks("MARK 123", &mut out), out), (3, ["東", "西", "南"]));
        assert_eq!((marks("HEAT", &mut out), marks("", &mut out)), (0, 0));
        assert_eq!((kit_kind("NORTH"), kit_kind("GOKUEN"), kit_kind("MARK 13")), (0, 5, 0));
        let mut s = Segs::default();
        tag_segments("YAMAMOTO  ZANKA NO TACHI", "MARK 12", &mut s);
        assert_eq!(s.iter().map(|(a, b)| (a.to_string(), b)).collect::<Vec<_>>(), [("ZANKA NO TACHI".to_string(), false)]);
    }
}
