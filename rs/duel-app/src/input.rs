//! The page's devices: Bevy's key state turned into SDL scancodes (`scancode`: the physical keys, as SDL3's emscripten backend reads
//! `KeyboardEvent.code`) and its touches turned into SDL's finger events (`touch`), both into `duel_look::touch::TouchDeck` (the keyboard
//! `Keys` plus the one-hand thumb deck), which the screens (`ScreenInput`) and the human pilots' vpads (`PilotInput`, CONTROLS' live
//! bindings and the deck's buttons) read; and HASH-LOG's console line at the step's end. The pads (`TouchDeck.pads`) and the page's
//! values (coarse pointer, back gesture, insets, reduced motion: `TouchDeck.page`) come through the bridge (bridge.rs, `Game::frame`).
//!
//! The page hands Bevy's key presses and releases in as events (`Game::key`), applied before the frame; the sim reads it from inside its steps (PILOT-SYSTEM's reader),
//! so every step of one update sees the same keys, as every step of one frame does in the Lisp (SDL's state is pumped once a frame).
//! A rollout reads them again (`rollout_read`): the human's keys are still down while the CPU searches (DIVERGENCES §1's leak, kept).
use bevy::input::keyboard::KeyCode;
use duel_data::Data;
use duel_look::touch::{normalized, Phase, TouchDeck};
use duel_sim::cpu::Search;
use duel_sim::flow::PilotInput;
use duel_sim::screens::ScreenInput;
use duel_sim::state::Match;

pub struct Keyboard {
    /// The keys and the thumb deck.
    pub deck: TouchDeck,
    /// HASH-LOG's 600-tick state hash line into `Match.log` (the page's `?log`: the line allocates).
    pub hash_log: bool,
}

impl Keyboard {
    pub fn new(d: &'static Data) -> Keyboard {
        Keyboard { deck: TouchDeck::new(d), hash_log: false }
    }

    /// A touch pointer event of finger ID at CSS (X Y) in a CSS_W x CSS_H window, stamped NS on the page clock (`Game::touch`: since
    /// its origin, as platform.c's `ts - pf_t0`): SDL's finger events (normalized over the client size) into the deck's queue for the
    /// next frame.
    pub fn touch(&mut self, id: u64, ph: Phase, x: f32, y: f32, css: (f64, f64), ns: u64) {
        self.deck.fingers.pointer(id, ph, normalized(x, css.0), normalized(y, css.1), ns);
    }
}

/// Did the window lose the player this update? Bevy's `WindowFocused` (FOCUSED: each message's `focused`) and `WindowOccluded`
/// (OCCLUDED: each message's `occluded`): platform.c treats FOCUS_LOST, WINDOW_HIDDEN and WINDOW_MINIMIZED alike (platform.c:117-118).
/// - WENT_HIDDEN: the page went hidden since the last update (`bridge::take_went_hidden`, index.html's `visibilitychange` latch): a
///   loss whatever the messages say, since a hidden tab runs no update and its `Occluded(true)` arrives after the page is visible.
/// - winit's web `Occluded(true)` also comes from its IntersectionObserver, when the canvas is scrolled out of view in a visible page;
///   ruling M4a-R11: an occlusion counts only when PAGE_HIDDEN (`bridge::page_hidden`, `document.visibilityState` "hidden": what
///   emscripten's WINDOW_HIDDEN means), asked only when an occlusion came.
pub fn window_lost(focused: impl IntoIterator<Item = bool>, occluded: impl IntoIterator<Item = bool>, went_hidden: bool, page_hidden: impl FnOnce() -> bool) -> bool {
    let occ = occluded.into_iter().fold(false, |a, o| a | o); // (every message read)
    focused.into_iter().fold(false, |a, f| a | !f) | went_hidden | (occ && page_hidden())
}

/// platform.c pf_pump's key half: an update's key events in the order they came (Bevy's `KeyboardInput` messages: KEY, DOWN, REPEAT)
/// into KEY (`Game::key`, the SDL scancode and down): SDL_EVENT_KEY_DOWN when not a repeat, SDL_EVENT_KEY_UP. In order, a key released
/// and pressed again in one update ends down with its press (M4A_NOTES §12.4's carry; `ButtonInput`'s just_pressed / just_released
/// sets lose the order: it ended up).
pub fn key_events(ev: impl IntoIterator<Item = (KeyCode, bool, bool)>, mut key: impl FnMut(u16, bool)) {
    for (k, down, repeat) in ev {
        if let Some(sc) = scancode(k)
            && !(down && repeat)
        {
            key(sc, down);
        }
    }
}

/// A Bevy `KeyboardInput` message as `key_events` takes it: (the physical key, down, a repeat).
pub fn key_event(k: &bevy::input::keyboard::KeyboardInput) -> (KeyCode, bool, bool) {
    (k.key_code, k.state.is_pressed(), k.repeat)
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
    fn poll(&mut self, m: &mut Match) {
        self.deck.poll(m);
    }
    fn read(&mut self, m: &mut Match, side: usize) {
        self.deck.read(m, side);
    }

    /// port: HASH-LOG's state hash line (gate.lisp: every 600 battle ticks, a LOG-MSG), when the page asks for it.
    fn step_end(&mut self, m: &mut Match, _s: &mut Search) {
        if self.hash_log && m.flow == duel_sim::components::Flow::Battle && m.match_tick > 0 && m.match_tick % 600 == 0 {
            let l = duel_sim::hashline::state_hash_line(m);
            m.log.push(l);
        }
    }

    fn rollout_read(&mut self, m: &mut Match, side: usize) {
        self.deck.rollout_read(m, side);
    }
}

impl ScreenInput for Keyboard {
    fn key_pressed(&self, sc: u16) -> bool {
        self.deck.key_pressed(sc)
    }
    fn pad_pressed(&self, b: u8, i: usize) -> bool {
        self.deck.pad_pressed(b, i)
    }
    fn back_press(&self) -> bool {
        self.deck.back_press()
    }
    fn tap(&self) -> bool {
        self.deck.tap()
    }
    fn focus_lost(&self) -> bool {
        self.deck.focus_lost()
    }
    fn touch_pause(&self) -> bool {
        self.deck.touch_pause()
    }
    fn portrait(&self) -> bool {
        self.deck.portrait()
    }
    fn now_ms(&self) -> f64 {
        self.deck.now_ms()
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

    /// `drive`'s message mapping: a press, a release, a repeat as (key, down, repeat).
    #[test]
    fn key_event_maps_state_and_repeat() {
        use bevy::input::keyboard::{Key, KeyboardInput};
        use bevy::input::ButtonState;
        let m = |state, repeat| KeyboardInput { key_code: KeyCode::KeyJ, logical_key: Key::Character("j".into()), state, text: None, repeat, window: bevy::ecs::entity::Entity::PLACEHOLDER };
        assert_eq!(key_event(&m(ButtonState::Pressed, false)), (KeyCode::KeyJ, true, false));
        assert_eq!(key_event(&m(ButtonState::Released, false)), (KeyCode::KeyJ, false, false));
        assert_eq!(key_event(&m(ButtonState::Pressed, true)), (KeyCode::KeyJ, true, true));
    }

    /// M4A_NOTES §12.4's carry: a held key released and pressed again within one update ends down and pressed (platform.c reads SDL's
    /// queue in order); pressed and released within one update it is pressed for the frame but not down; a repeat is no press.
    #[test]
    fn release_then_press_in_one_update_ends_down() {
        let j = scancode(KeyCode::KeyJ).unwrap();
        let mut k = duel_sim::keys::Keys::default();
        key_events([(KeyCode::KeyJ, true, false)], |s, d| k.key(s, d));
        k.end_frame();
        assert!(k.is_down(j) && !k.key_pressed(j), "held from the last frame");
        key_events([(KeyCode::KeyJ, false, false), (KeyCode::KeyJ, true, false)], |s, d| k.key(s, d));
        assert!(k.is_down(j) && k.key_pressed(j), "released then pressed: down, and a press this frame");
        let mut k = duel_sim::keys::Keys::default();
        key_events([(KeyCode::KeyJ, true, false), (KeyCode::KeyJ, false, false)], |s, d| k.key(s, d));
        assert!(!k.is_down(j) && k.key_pressed(j), "pressed then released: a press, not down");
        let mut k = duel_sim::keys::Keys::default();
        key_events([(KeyCode::KeyJ, true, false)], |s, d| k.key(s, d));
        k.end_frame();
        k.lose_focus(); // (every key released: a key still held sends repeats)
        key_events([(KeyCode::KeyJ, true, true)], |s, d| k.key(s, d));
        assert!(!k.is_down(j) && !k.key_pressed(j), "a repeat is no press (platform.c `!e.key.repeat`)");
    }
}
