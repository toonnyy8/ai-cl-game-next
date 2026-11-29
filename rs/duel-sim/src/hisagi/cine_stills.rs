//! port: duel/lisp/hisagi-stills.lisp's cinematics' stills (debug 83965-83978, 83995-83998: HISAGI-CINE-SCENE, HISAGI-CINE-DEBUG,
//! HS-RANGED-CINE-CONS, `*hs-cine-k*`, `*hs-cine-beats*`): each of his nine cinematics started from a fresh scene against an idle
//! Kenpachi and played through, or held at one of its beats' middle frames; 83976 lets go.
use super::cine::HsCine;
use super::state::hs;
use crate::cine::{abort_cine, start_cine, CineName};
use crate::components::{Character, Form};
use crate::cpu::Search;
use crate::debug::{brain_off, ensure_battle, force_form, full_gauges, place};
use crate::state::Match;

/// port: HISAGI-CINE-SCENE — 83965+C's scene and its cinematic: 0 the awakening (AWAKEN! itself, 6 m), 1 刈れ / 4 首掛 / 5 綴雷電 / 6 刈
/// (the Shikai, 4 m), 2 降鎖 / 9 鎖雨 (the ranged mode, 7.5 m), 3 絞首 and 7 / 8 the bind kit's pointer 1 / 2 Kikon (a bind, 2 m).
fn scene(m: &mut Match, s: &mut Search, c: i64) {
    abort_cine(m);
    ensure_battle(m, s, Character::Hisagi, Character::Kenpachi, false);
    let (p1, p2) = (m.p1, m.p2);
    brain_off(m, p2, true);
    hs(m, p1).bound = false;
    m.gauges.get_mut(p1).expect("gauges").awakened = false;
    force_form(m, p1, Form::Base);
    super::hooks::reset(m, p1);
    place(m, match c {
        0 => 6.0,
        1 | 4 | 5 | 6 => 4.0,
        2 | 9 => 7.5,
        _ => 2.0,
    });
    full_gauges(m, p1, None);
    full_gauges(m, p2, None);
    let play = |m: &mut Match, h: HsCine| start_cine(m, CineName::Hisagi(h), p1, p2, None);
    match c {
        0 => crate::gauges::awaken(m, p1),
        1 => play(m, HsCine::Kare),
        4 => play(m, HsCine::Kubikake),
        5 => play(m, HsCine::Raiden),
        6 => play(m, HsCine::Kari),
        2 | 9 => {
            super::debug::awaken_now(m, p1);
            play(m, if c == 2 { HsCine::Kosa } else { HsCine::KusariAme });
        }
        _ => {
            super::debug::awaken_now(m, p1);
            super::bankai::bind_start(m, p1);
            crate::gauges::set_form(m, p1, Form::BankaiBind);
            let name = if c == 7 || c == 8 {
                let sym = crate::core_sim::core_pointer_cine(m, p1, c - 6).expect("the bind kit's :kikon-cines");
                CineName::from_lisp(sym).unwrap_or_else(|| panic!("{sym}: not a ported cinematic"))
            } else {
                CineName::Hisagi(HsCine::Koshu)
            };
            start_cine(m, name, p1, p2, None);
        }
    }
}

/// port: HISAGI-CINE-DEBUG — 83965-83969 / 83977 / 83978 / 83995 / 83996 / 83997 / 83998: cinematic c 0-4 / 5 / 6 / 9 / 2 / 7 / 8 played
/// (83995 / 83996 also log the ranged Kikons' looks' consing); 83970-83975: the last one held at beat b (`*hs-cine-beats*`); 83976
/// lets go.
pub fn cine_debug(m: &mut Match, s: &mut Search, c: i64) {
    if !(83970..83977).contains(&c) {
        let k = match c {
            83977 => 5,
            83978 => 6,
            83995 => 9,
            83996 => 2,
            83997 => 7,
            83998 => 8,
            _ => c - 83965,
        };
        (m.hs_cine_k, m.cine_hold) = (k, false);
        scene(m, s, k);
        if c == 83995 || c == 83996 {
            ranged_cine_cons(m, k);
        }
    } else if c < 83976 {
        let beats = &m.data.tuning["*HS-CINE-BEATS*"][m.hs_cine_k as usize];
        if let Some(f) = beats.get((c - 83970) as usize).and_then(|f| f.as_i64()) {
            m.cine_hold = true;
            scene(m, s, m.hs_cine_k);
            if let Some(cn) = m.cine.as_mut() {
                cn.hold = Some(f);
            }
        }
    } else {
        abort_cine(m);
        m.cine_hold = false;
    }
}

/// port: HS-RANGED-CINE-CONS — the `duel hisagi cine consing` line of 鎖雨's (K 9) or 降鎖's (K 2) looks at a frame of each beat. The
/// Lisp measures 10 calls of HS-KA-LOOK / HS-KS-LOOK twice per frame; the port's looks allocate nothing, so every count is 0 (the key's
/// too). The calls are looks: `LookEvent::CineConsing` (they draw into the command's frame).
fn ranged_cine_cons(m: &mut Match, k: i64) {
    let (name, fs) = if k == 9 { ("KUSARI-AME", [10, 40, 70, 96, 108, 126]) } else { ("KOSA", [10, 40, 66, 76, 104, 126]) };
    let cine = CineName::Hisagi(if k == 9 { HsCine::KusariAme } else { HsCine::Kosa });
    m.look(crate::look::LookEvent::CineConsing { name: cine, a: m.p1, v: m.p2, frames: fs }); // look: the 120 calls (drawn)
    let parts: Vec<String> = fs.iter().map(|f| format!("f{f} 0")).collect();
    crate::clog!(m, "duel hisagi cine consing {name} {}", parts.join(" "));
}
