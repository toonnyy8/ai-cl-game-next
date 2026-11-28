//! The keyboard as the page's device: Bevy's key state turned into SDL scancodes (`scancode`: the physical keys, as SDL3's emscripten
//! backend reads `KeyboardEvent.code`) in `duel_sim::keys::Keys`, which the screens (`ScreenInput`) and the human pilots' vpads
//! (`PilotInput`, CONTROLS' live bindings) both read; and HASH-LOG's console line at the step's end. The pads and touch are M3b's
//! Tasks 7 / 8.
//!
//! The page copies Bevy's key state in once per update (`Game::keys`); the sim reads it from inside its steps (PILOT-SYSTEM's reader),
//! so every step of one update sees the same keys, as every step of one frame does in the Lisp (SDL's state is pumped once a frame).
//! A rollout reads them again (`rollout_read`): the human's keys are still down while the CPU searches (DIVERGENCES §1's leak, kept).
use bevy::input::keyboard::KeyCode;
use duel_sim::cpu::Search;
use duel_sim::flow::PilotInput;
use duel_sim::keys::Keys;
use duel_sim::screens::ScreenInput;
use duel_sim::state::Match;

#[derive(Default)]
pub struct Keyboard {
    pub keys: Keys,
    /// HASH-LOG's 600-tick state hash line into `Match.log` (the page's `?log`: the line allocates).
    pub hash_log: bool,
}

/// The SDL scancode of a physical key (SDL_scancode.h: the USB HID usage ids, what the draw key's `key_map` lists); None for a key the
/// game never names.
pub fn scancode(k: KeyCode) -> Option<u16> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR,
        KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ];
    const DIGITS: [KeyCode; 10] = [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Digit0];
    const FKEYS: [KeyCode; 12] = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    const PAD: [KeyCode; 10] = [Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9, Numpad0];
    if let Some(i) = LETTERS.iter().position(|&x| x == k) {
        return Some(4 + i as u16);
    }
    if let Some(i) = DIGITS.iter().position(|&x| x == k) {
        return Some(30 + i as u16);
    }
    if let Some(i) = FKEYS.iter().position(|&x| x == k) {
        return Some(58 + i as u16);
    }
    if let Some(i) = PAD.iter().position(|&x| x == k) {
        return Some(89 + i as u16);
    }
    Some(match k {
        Enter => 40,
        Escape => 41,
        Backspace => 42,
        Tab => 43,
        Space => 44,
        Minus => 45,
        Equal => 46,
        BracketLeft => 47,
        BracketRight => 48,
        Backslash => 49,
        Semicolon => 51,
        Quote => 52,
        Backquote => 53,
        Comma => 54,
        Period => 55,
        Slash => 56,
        CapsLock => 57,
        Insert => 73,
        Home => 74,
        PageUp => 75,
        Delete => 76,
        End => 77,
        PageDown => 78,
        ArrowRight => 79,
        ArrowLeft => 80,
        ArrowDown => 81,
        ArrowUp => 82,
        NumpadDivide => 84,
        NumpadMultiply => 85,
        NumpadSubtract => 86,
        NumpadAdd => 87,
        NumpadEnter => 88,
        NumpadDecimal => 99,
        ControlLeft => 224,
        ShiftLeft => 225,
        AltLeft => 226,
        ControlRight => 228,
        ShiftRight => 229,
        AltRight => 230,
        _ => return None,
    })
}

impl PilotInput for Keyboard {
    fn read(&mut self, m: &mut Match, side: usize) {
        self.keys.read(m, side);
    }

    /// port: HASH-LOG's state hash line (gate.lisp: every 600 battle ticks, a LOG-MSG), when the page asks for it.
    fn step_end(&mut self, m: &mut Match, _s: &mut Search) {
        if self.hash_log && m.flow == duel_sim::components::Flow::Battle && m.match_tick > 0 && m.match_tick % 600 == 0 {
            let l = duel_sim::hashline::state_hash_line(m);
            m.log.push(l);
        }
    }

    fn rollout_read(&mut self, m: &mut Match, side: usize) {
        self.keys.rollout_read(m, side);
    }
}

impl ScreenInput for Keyboard {
    fn key_pressed(&self, sc: u16) -> bool {
        self.keys.key_pressed(sc)
    }
    fn focus_lost(&self) -> bool {
        self.keys.focus_lost()
    }
    fn portrait(&self) -> bool {
        self.keys.portrait()
    }
    fn now_ms(&self) -> f64 {
        self.keys.now_ms()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scancodes_are_the_draw_keys() {
        for (k, sc) in [(KeyCode::KeyA, 4), (KeyCode::KeyK, 14), (KeyCode::Digit0, 39), (KeyCode::Enter, 40), (KeyCode::Space, 44),
            (KeyCode::ArrowUp, 82), (KeyCode::Numpad1, 89), (KeyCode::Numpad0, 98), (KeyCode::NumpadEnter, 88), (KeyCode::ShiftLeft, 225),
            (KeyCode::F12, 69)]
        {
            assert_eq!(scancode(k), Some(sc), "{k:?}");
        }
    }
}
