//! `duel-tools draw`'s devices (docs/bevy/M3B_NOTES.md §1, §7, §8; tools/port/oracle/stubs-draw.c's header is the specification): a
//! scene's scripted keys, fingers, pad buttons, focus losses, page values and viewport changes from INDEX.json, applied each frame as the
//! stub's pump applies them (the view, a focus loss, the keys, the fingers stamped at the previous pump's clock, the pad), and the
//! human vpad recorder: each
//! read of a human side's vpad (P1-READER / P2-READER, rollouts included) compared with `<scene>.vpad` record by record, byte for byte.
use duel_look::touch::{normalized, PageValues, Phase, TouchDeck};
use duel_sim::cpu::Search;
use duel_sim::flow::PilotInput;
use duel_sim::screens::ScreenInput;
use duel_sim::state::Match;
use serde_json::Value;

/// A scene's scripted devices: the keys (frame, SDL scancode, down), pad 0's buttons (frame, platform.c button, down), the frames whose
/// pump loses the focus, the saved data (page codes 10-20 the SETTINGS, 20000-20199 the bindings: what ONEHAND-INIT reads), the fingers
/// (frame, id, phase, CSS x, y), the page's other values, the viewport changes (frame, CSS w, h, DPR) and the window's CSS size
/// (DRAW_CSS).
#[derive(Default)]
pub struct Devices {
    pub keys: Vec<(u32, u16, bool)>,
    pub pad: Vec<(u32, u8, bool)>,
    pub focus: Vec<u32>,
    pub saved: Vec<(i64, i64)>,
    pub touch: Vec<(u32, u64, Phase, f32, f32)>,
    pub page: PageValues,
    pub view: Vec<(u32, f32, f32, f32)>,
    pub css: Option<(f64, f64)>,
}

/// Why a scene cannot be driven (exit 2: Ok) or a bad INDEX entry (Err).
pub type Refusal = Result<String, String>;

/// The `from_*` sources INDEX resolves into keys, fingers and commands (gen.py `script_steps`); any other is refused.
const FROM_KNOWN: [&str; 2] = ["from_script", "from_looks"];

/// The scene SC's devices (INDEX `devices`, `page`, `focus`, `view`, `css`, `from_*`). NAME for the messages; J the whole INDEX.
pub fn parse(name: &str, sc: &Value, j: &Value) -> Result<Devices, Refusal> {
    let bad = |s: &str| Err(format!("INDEX.json {name}: {s}"));
    let mut dev = Devices::default();
    if let Some(k) = sc.as_object().into_iter().flatten().map(|(k, _)| k).find(|k| k.starts_with("from_") && !FROM_KNOWN.contains(&k.as_str())) {
        return Err(Ok(format!("{name}: needs the source {k}, which INDEX does not resolve; no driver (INDEX `{k}`)")));
    }
    let page = sc.get("page").and_then(|v| v.as_object());
    if let Some(d) = sc.get("devices").filter(|v| !v.is_null()) {
        // (the exact strings the stub got: `devices.env`'s DRAW_PAD "F:B:down|up"; `devices.pad` lists the same events)
        for item in d["env"]["DRAW_PAD"].as_str().unwrap_or("").split(',').filter(|s| !s.is_empty()) {
            let f: Vec<&str> = item.split(':').collect();
            let num = |i: usize| f.get(i).and_then(|s| s.parse::<u32>().ok()).ok_or(Err(format!("INDEX.json {name}: DRAW_PAD item {item}")));
            let down = match f.get(2).copied() {
                Some("down") => true,
                Some("up") => false,
                _ => return Err(bad(&format!("DRAW_PAD item {item}"))),
            };
            dev.pad.push((num(0)?, num(1)? as u8, down));
        }
        if dev.pad.len() != d["pad"].as_array().map_or(0, |v| v.len()) + d["pad_press"].as_array().map_or(0, |v| 2 * v.len()) {
            return Err(bad("devices.env's DRAW_PAD is not devices.pad"));
        }
        let map = &j["key_map"];
        for e in d["keys"].as_array().into_iter().flatten() {
            let (f, code, ud) = (e[0].as_u64(), e[1].as_str(), e[2].as_str());
            let sc = code.and_then(|c| map[c].as_u64()).ok_or(bad("devices.keys: a key not in key_map"))?;
            dev.keys.push((f.ok_or(bad("devices.keys"))? as u32, sc as u16, ud == Some("down")));
        }
        for st in d.get("dropped_steps").and_then(|v| v.as_array()).into_iter().flatten() {
            // (gamePage.testInsets = [t, b] is the scene's page values 3 / 4 from the start: M3B_NOTES §1 "Scripts -> frames")
            let insets = st["eval"].as_str().is_some_and(|e| e.contains("gamePage.testInsets"))
                && page.is_some_and(|p| p.contains_key("3") && p.contains_key("4"));
            if !insets {
                return Err(Ok(format!("{name}: its script has a step INDEX could not resolve (`devices.dropped_steps`: {st})")));
            }
        }
        {
            // (the exact strings the stub got: `devices.env`'s DRAW_TOUCH; `devices.touch` lists the same events)
            for item in d["env"]["DRAW_TOUCH"].as_str().unwrap_or("").split(',').filter(|s| !s.is_empty()) {
                let f: Vec<&str> = item.split(':').collect();
                let ph = match f.get(2).copied() {
                    Some("start") => Phase::Start,
                    Some("move") => Phase::Move,
                    Some("end") => Phase::End,
                    Some("cancel") => Phase::Cancel,
                    _ => return Err(bad(&format!("DRAW_TOUCH item {item}"))),
                };
                let num = |i: usize| f.get(i).and_then(|s| s.parse::<f64>().ok()).ok_or(Err(format!("INDEX.json {name}: DRAW_TOUCH item {item}")));
                dev.touch.push((num(0)? as u32, num(1)? as u64, ph, num(3)? as f32, num(4)? as f32)); // (atof, then (float))
            }
            if dev.touch.len() != d["touch"].as_array().map_or(0, |v| v.len()) {
                return Err(bad("devices.env's DRAW_TOUCH is not devices.touch"));
            }
        }
    }
    dev.focus = sc["focus"].as_array().into_iter().flatten().filter_map(|v| v.as_u64()).map(|f| f as u32).collect();
    for (k, v) in page.into_iter().flatten() {
        let v = v.as_i64().ok_or(bad("page"))?;
        match k.parse::<usize>() {
            Ok(0) => dev.page.coarse = v > 0,
            Ok(1) => dev.page.back_presses = v,
            Ok(c @ 3..=6) => dev.page.insets[c - 3] = v as f32,
            Ok(7) => dev.page.reduced_motion = v == 1,
            Ok(c @ (10..=20 | 20000..=20199)) => dev.saved.push((c as i64, v)),
            _ => return Err(Ok(format!("{name}: needs page value {k}; no driver (INDEX `page`)"))),
        }
    }
    for e in sc["view"].as_array().into_iter().flatten() {
        let n = |i: usize| e[i].as_f64().ok_or(Err(format!("INDEX.json {name}: view")));
        dev.view.push((n(0)? as u32, n(1)? as f32, n(2)? as f32, n(3)? as f32));
    }
    if let Some(c) = sc["css"].as_array() {
        dev.css = Some((c[0].as_f64().ok_or(bad("css"))?, c[1].as_f64().ok_or(bad("css"))?));
    }
    Ok(dev)
}

/// The stub's viewport: pf_width / pf_height / pf_density and the touch mapping's CSS client size.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: u32,
    pub h: u32,
    pub dpr: f32,
    pub css: (f64, f64),
}

impl View {
    /// DRAW_W / DRAW_H / DRAW_DPR, the CSS size DRAW_CSS or W / DPR.
    pub fn start(w: u32, h: u32, dpr: f32, css: Option<(f64, f64)>) -> View {
        View { w, h, dpr, css: css.unwrap_or((w as f64 / dpr as f64, h as f64 / dpr as f64)) }
    }
}

impl Devices {
    /// Does frame F have an event that may change a screen: a key, a pad button, a finger (in F or F - 1: the menus queue a tap's press at the draw
    /// and the screens take it the next frame), a focus loss, a view change?
    pub fn any_at(&self, f: u32) -> bool {
        self.keys.iter().any(|k| k.0 == f)
            || self.pad.iter().any(|p| p.0 == f)
            || self.touch.iter().any(|t| t.0 == f || t.0 + 1 == f)
            || self.focus.contains(&f)
            || self.view.iter().any(|v| v.0 == f)
    }

    /// The pump of frame F (stubs-draw.c dr_devices): the view from F on, a focus loss (at NS_NOW), the keys, the fingers (stamped
    /// NS_PREV, the previous pump's clock), the pad, then the window into DECK.
    pub fn pump(&self, f: u32, v: &mut View, deck: &mut TouchDeck, ns_prev: u64, ns_now: u64) {
        for &(_, cw, ch, dpr) in self.view.iter().filter(|e| e.0 == f) {
            *v = View { w: (cw * dpr).round() as u32, h: (ch * dpr).round() as u32, dpr, css: (cw as f64, ch as f64) };
        }
        if self.focus.contains(&f) {
            deck.keys.lose_focus();
            deck.fingers.focus_lost(ns_now);
        }
        for &(_, k, down) in self.keys.iter().filter(|k| k.0 == f) {
            deck.keys.key(k, down);
        }
        for &(_, id, ph, x, y) in self.touch.iter().filter(|t| t.0 == f) {
            deck.fingers.pointer(id, ph, normalized(x, v.css.0), normalized(y, v.css.1), ns_prev);
        }
        // stubs-draw.c's pad: one pad in slot 0 while the list is non-empty, its buttons' presses against the last pump, LT / RT down
        // also axis 4 / 5 at 1 (no stick)
        let p = &mut deck.pads;
        p.begin();
        p.on[0] = !self.pad.is_empty();
        for &(_, b, down) in self.pad.iter().filter(|e| e.0 == f) {
            if (b as usize) < duel_sim::pads::PF_NBTN {
                p.b[0][b as usize] = down;
            }
        }
        (p.axes[0][4], p.axes[0][5]) = (p.b[0][16] as u8 as f32, p.b[0][17] as u8 as f32);
        deck.win = duel_look::touch::onehand::Win { w: v.w, h: v.h, dpr: v.dpr };
        deck.keys.portrait = v.h > v.w;
    }
}

/// The human vpad key (`<scene>.vpad`): its 24-byte records (frame, `*match-tick*`, side, buttons, sx, sy), and the replay's position.
pub struct VpadKey {
    pub recs: Vec<[u8; 24]>,
    pub i: usize,
    pub first: Option<String>,
}

impl VpadKey {
    pub fn read(path: &std::path::Path) -> Result<Option<VpadKey>, String> {
        if !path.exists() {
            return Ok(None);
        }
        let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if b.get(..8) != Some(b"SDVPD1\0\0".as_slice()) || (b.len() - 8) % 24 != 0 {
            return Err(format!("{}: not a vpad key", path.display()));
        }
        Ok(Some(VpadKey { recs: b[8..].as_chunks::<24>().0.to_vec(), i: 0, first: None }))
    }
}

/// The frame's input for `flow::frame`: the touch deck, each human read recorded and compared with the key as it is made (0 B).
pub struct Rec<'a> {
    pub dev: &'a mut TouchDeck,
    pub key: Option<&'a mut VpadKey>,
    pub frame: u32,
}

fn rec_of(frame: u32, m: &Match, side: usize) -> [u8; 24] {
    let e = if side == 0 { m.p1 } else { m.p2 };
    let vp = &m.pilot.get(e).expect("a pilot").vpad;
    let bits = vp.downs.iter().enumerate().fold(0u32, |b, (i, &d)| b | ((d as u32 & 1) << i));
    let mut r = [0u8; 24];
    for (i, w) in [frame, m.match_tick as u32, side as u32, bits, vp.sx.to_bits(), vp.sy.to_bits()].into_iter().enumerate() {
        r[4 * i..4 * i + 4].copy_from_slice(&w.to_le_bytes());
    }
    r
}

fn fmt_rec(r: &[u8; 24]) -> String {
    let w = |i: usize| u32::from_le_bytes(r[4 * i..4 * i + 4].try_into().unwrap());
    format!("frame {} tick {} side {} buttons {:#05x} stick ({:?}, {:?})", w(0), w(1), w(2), w(3), f32::from_bits(w(4)), f32::from_bits(w(5)))
}

impl Rec<'_> {
    fn record(&mut self, m: &Match, side: usize) {
        if !duel_sim::keys::human(m, side) {
            return;
        }
        let Some(k) = self.key.as_deref_mut() else { return };
        let r = rec_of(self.frame, m, side);
        match k.recs.get(k.i) {
            Some(want) if *want == r => {}
            Some(want) if k.first.is_none() => k.first = Some(format!("vpad read {}: {} key {}", k.i, fmt_rec(&r), fmt_rec(want))),
            None if k.first.is_none() => k.first = Some(format!("vpad read {}: {} past the key's {} reads", k.i, fmt_rec(&r), k.recs.len())),
            _ => {}
        }
        k.i += 1;
    }
}

impl PilotInput for Rec<'_> {
    fn poll(&mut self, m: &mut Match) {
        self.dev.poll(m);
    }
    fn read(&mut self, m: &mut Match, side: usize) {
        self.dev.read(m, side);
        self.record(m, side);
    }
    fn step_end(&mut self, m: &mut Match, s: &mut Search) {
        self.dev.step_end(m, s);
    }
    fn after_brain(&mut self, m: &mut Match, s: &mut Search) {
        self.dev.after_brain(m, s);
    }
    fn rollout_read(&mut self, m: &mut Match, side: usize) {
        self.dev.rollout_read(m, side);
        self.record(m, side);
    }
}

impl ScreenInput for Rec<'_> {
    fn key_pressed(&self, sc: u16) -> bool {
        self.dev.key_pressed(sc)
    }
    fn pad_pressed(&self, b: u8, i: usize) -> bool {
        self.dev.pad_pressed(b, i)
    }
    fn back_press(&self) -> bool {
        self.dev.back_press()
    }
    fn tap(&self) -> bool {
        self.dev.tap()
    }
    fn focus_lost(&self) -> bool {
        self.dev.focus_lost()
    }
    fn touch_pause(&self) -> bool {
        self.dev.touch_pause()
    }
    fn portrait(&self) -> bool {
        self.dev.portrait()
    }
    fn now_ms(&self) -> f64 {
        self.dev.now_ms()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review M2's carry: a `from_*` source INDEX does not resolve is refused (exit 2), the two it resolves are driven; a dropped script
    /// step is refused unless it is insets' testInsets with the page codes 3 / 4; the pad and binding codes are driven (Task 8).
    #[test]
    fn unresolved_sources_are_refused() {
        let j = serde_json::json!({ "key_map": {} });
        let refused = |sc: Value| matches!(parse("s", &sc, &j), Err(Ok(_)));
        assert!(refused(serde_json::json!({ "from_page": "x" })));
        assert!(!refused(serde_json::json!({ "from_script": "tests/scripts/duel-touch.json", "from_looks": "mobile" })));
        let step = serde_json::json!([{ "at": 6.8, "eval": "globalThis.gamePage.testInsets = [47, 34]" }]);
        assert!(refused(serde_json::json!({ "devices": { "dropped_steps": step } })));
        assert!(!refused(serde_json::json!({ "devices": { "dropped_steps": step }, "page": { "3": 47, "4": 34 } })));
        assert!(refused(serde_json::json!({ "devices": { "dropped_steps": [{ "at": 1.0, "eval": "x()" }] } })));
        assert!(!refused(serde_json::json!({ "devices": { "pad": [], "env": { "DRAW_PAD": "" } } })), "the pad is driven since Task 8");
        assert!(!refused(serde_json::json!({ "page": { "20004": 11, "20154": 3 } })), "a binding code is a saved binding since Task 8");
        assert!(refused(serde_json::json!({ "page": { "40000": 1 } })), "an fq table's code: no scene serves one");
    }
}
