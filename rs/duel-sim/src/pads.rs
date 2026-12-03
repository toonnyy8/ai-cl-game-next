//! The gamepads as the game reads them (engine/c/platform.c's pad state: pf_pad_update, pf_pad_down / pf_pad_pressed / pf_pad_axis,
//! pf_pad_added's slots; engine/lisp/platform.lisp PAD-BUTTON), and the browser's pads as the frozen page's SDL3 sees them (ruling
//! M3b-R3): a `navigator.getGamepads()` entry (`W3cPad`) through SDL3's emscripten joystick (src/joystick/emscripten/
//! SDL_sysjoystick.c) and its default gamepad mapping (SDL_gamepad_db.h's emscripten entry, read by SDL_GetGamepadButton /
//! SDL_GetGamepadAxis) into SDL gamepad buttons and axes (`SdlPad`), so a pad binding saved on one page means the same button on the
//! other (tests/pads.rs `pad_map_is_sdls` pins it against vendor/'s SDL3). Plain data: the page fills it from its bridge, `duel-tools
//! draw` from the key's scripted buttons; the screens (`ScreenInput::pad_pressed`) and the human vpads read it.
//!
//! ponytail: SDL's joystick-level filters are not ported (SDL_SendJoystickAxis's first-value / jitter hold, the events dropped while
//! the window has no keyboard focus, the Windows axis-9 hat of an unmapped pad): they act inside the dead zones below or on a page
//! that is paused anyway (FOCUS-LOST-P); DIVERGENCES §2.

/// platform.c PF_NPAD / PF_NBTN: 4 slots; SDL's buttons 0..14, 15 unused, 16 / 17 the triggers as buttons.
pub const PF_NPAD: usize = 4;
pub const PF_NBTN: usize = 18;
/// The W3C buttons / axes a `W3cPad` carries (Chrome's standard pad: 17 and 4; emscripten keeps 64 of each).
pub const W3C_NB: usize = 24;
pub const W3C_NA: usize = 10;
/// The `navigator.getGamepads()` indices the page copies (index.html's tick, `bridge::PADS_IN`). ponytail: 8; SDL's emscripten
/// joystick opens a pad at any index while a slot is free, so a pad past index 7 is the one not read (DIVERGENCES §2's pads row).
pub const W3C_NPAD: usize = 8;

/// port: platform.lisp PAD-BUTTON — the platform.c button index of a pad button NAME (`*bind-pads*`' and the menus' names); 255 for
/// none.
pub fn button(name: &str) -> u8 {
    match name {
        "a" => 0,
        "b" => 1,
        "x" => 2,
        "y" => 3,
        "back" => 4,
        "start" => 6,
        "ls" => 7,
        "rs" => 8,
        "lb" => 9,
        "rb" => 10,
        "dpad-up" => 11,
        "dpad-down" => 12,
        "dpad-left" => 13,
        "dpad-right" => 14,
        "lt" => 16,
        "rt" => 17,
        _ => 255,
    }
}

/// One `navigator.getGamepads()` entry: its `mapping` is "standard", its buttons' `pressed` / `value` and its `axes` (numbers, as
/// emscripten's EmscriptenGamepadEvent copies them: doubles), NB / NA of each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct W3cPad {
    pub standard: bool,
    pub nb: usize,
    pub pressed: [bool; W3C_NB],
    pub value: [f64; W3C_NB],
    pub na: usize,
    pub axes: [f64; W3C_NA],
}

impl W3cPad {
    /// A standard pad as Chrome reports one (17 buttons, 4 axes), at rest.
    pub fn standard() -> W3cPad {
        W3cPad { standard: true, nb: 17, pressed: [false; W3C_NB], value: [0.0; W3C_NB], na: 4, axes: [0.0; W3C_NA] }
    }
}

/// A pad as SDL_GetGamepadButton / SDL_GetGamepadAxis answer: buttons 0..14 (SDL_GamepadButton), axes (SDL_GamepadAxis: lx ly rx ry
/// lt rt) as Sint16.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SdlPad {
    pub b: [bool; 15],
    pub axes: [i16; 6],
}

/// SDL's `(Sint16)(32767.0f * v)` of a double V (truncated; JS keeps axes in -1..1).
fn s16(v: f64) -> i16 {
    (32767.0f64 * v) as i16
}

/// port: SDL3 emscripten's joystick of W (Emscripten_JoyStickConnected / EMSCRIPTEN_JoystickUpdate) read through the default mapping
/// (`a:b0 b:b1 back:b6 dpdown:h0.4 dpleft:h0.8 dpright:h0.2 dpup:h0.1 guide:b10 leftshoulder:b4 leftstick:b8 lefttrigger:a4 leftx:a0
/// lefty:a1 rightshoulder:b5 rightstick:b9 righttrigger:a5 rightx:a2 righty:a3 start:b7 x:b2 y:b3`) by SDL_GetGamepadButton / -Axis.
/// A standard pad of 16+ buttons: the d-pad (W3C 12-15) is a hat (up over down, left over right), the triggers (6, 7) axes 4 / 5
/// (from their analog values when the browser gives 4 axes, Chrome; else its axes 4 / 5, Firefox), the other buttons in order with
/// those six skipped. Any other pad: its buttons and axes as they are.
pub fn sdl_of_w3c(w: &W3cPad) -> SdlPad {
    let std = w.standard && w.nb >= 16;
    let (mut jb, mut ja, mut hat) = ([false; W3C_NB], [0i16; W3C_NA], 0u8);
    let (nb, na);
    if std {
        let mut k = 0;
        for (i, &p) in w.pressed[..w.nb].iter().enumerate() {
            if !(6..=7).contains(&i) && !(12..=15).contains(&i) && k < W3C_NB {
                jb[k] = p;
                k += 1;
            }
        }
        nb = w.nb - 6;
        for (j, &v) in ja.iter_mut().zip(&w.axes[..w.na.min(W3C_NA)]) {
            *j = s16(v);
        }
        na = if w.na == 4 {
            ja[4] = s16(w.value[6] * 2.0 - 1.0);
            ja[5] = s16(w.value[7] * 2.0 - 1.0);
            6
        } else {
            w.na
        };
        let p = &w.pressed;
        hat = (if p[12] { 1 } else if p[13] { 4 } else { 0 }) | (if p[14] { 8 } else if p[15] { 2 } else { 0 });
    } else {
        jb[..w.nb.min(W3C_NB)].copy_from_slice(&w.pressed[..w.nb.min(W3C_NB)]);
        nb = w.nb;
        for (j, &v) in ja.iter_mut().zip(&w.axes[..w.na.min(W3C_NA)]) {
            *j = s16(v);
        }
        na = w.na;
    }
    // SDL_GetJoystickButton / -Axis: 0 past the joystick's own count
    let b = |i: usize| i < nb && jb[i];
    let a = |i: usize| if i < na.min(W3C_NA) { ja[i] } else { 0 };
    let mut o = SdlPad::default();
    for (sdl, j) in [(0, 0), (1, 1), (2, 2), (3, 3), (4, 6), (5, 10), (6, 7), (7, 8), (8, 9), (9, 4), (10, 5)] {
        o.b[sdl] = b(j);
    }
    for (sdl, mask) in [(11, 1), (12, 4), (13, 8), (14, 2)] {
        o.b[sdl] = hat & mask != 0;
    }
    for (sdl, j) in [(0, 0), (1, 1), (2, 2), (3, 3)] {
        o.axes[sdl] = a(j); // (input range = output range: the value as it is)
    }
    for (sdl, j) in [(4, 4), (5, 5)] {
        // a trigger: the joystick's -32768..32767 onto 0..32767, in floats
        let n = (a(j) as i32 + 32768) as f32 / 65535.0f32;
        o.axes[sdl] = (n * 32767.0f32) as i32 as i16;
    }
    o
}

/// port: platform.c pf_dz.
fn dz(v: f32, z: f32) -> f32 {
    let mut a = if v < 0.0 { -v } else { v };
    if a < z {
        return 0.0;
    }
    a = (a - z) / (1.0 - z);
    if a > 1.0 {
        a = 1.0;
    }
    if v < 0.0 { -a } else { a }
}

/// port: platform.c pf_stick — X Y (SDL's axis values) through a radial dead zone Z, +Y = stick up.
fn stick(x: i16, y: i16, z: f32) -> (f32, f32) {
    let (x, y) = (x as f32 / 32767.0f32, y as f32 / 32767.0f32);
    let m = libm::sqrtf(x * x + y * y);
    if m < z {
        return (0.0, 0.0);
    }
    let s = (if m > 1.0 { 1.0 } else { (m - z) / (1.0 - z) }) / m;
    (x * s, -y * s)
}

/// platform.c's pad state: per slot its buttons now and at the last pump, its axes (lx ly rx ry lt rt, dead-zoned) and whether a pad
/// is open there; the page's W3C index of each slot's pad (pf_pad_added: a new pad takes the lowest free slot and keeps it until it is
/// unplugged), and which W3C indices held a pad at the last pump (SDL's GAMEPAD_ADDED is sent once, when a pad appears).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pads {
    pub on: [bool; PF_NPAD],
    pub b: [[bool; PF_NBTN]; PF_NPAD],
    prev: [[bool; PF_NBTN]; PF_NPAD],
    pub axes: [[f32; 6]; PF_NPAD],
    slot: [Option<u8>; PF_NPAD],
    seen: [bool; W3C_NPAD],
}

impl Pads {
    /// The pump's start: this frame's presses are against the buttons now (pf_pad_update's memcpy).
    pub fn begin(&mut self) {
        self.prev = self.b;
    }

    /// port: pf_pad_update of slot K: P's sticks and triggers dead-zoned, its buttons, the triggers past 0.5 as buttons 16 / 17; no pad:
    /// zeros.
    pub fn update(&mut self, k: usize, p: Option<&SdlPad>) {
        self.on[k] = p.is_some();
        let Some(p) = p else {
            (self.b[k], self.axes[k]) = ([false; PF_NBTN], [0.0; 6]);
            return;
        };
        let a = &mut self.axes[k];
        (a[0], a[1]) = stick(p.axes[0], p.axes[1], 0.2);
        (a[2], a[3]) = stick(p.axes[2], p.axes[3], 0.2);
        a[4] = dz(p.axes[4] as f32 / 32767.0f32, 0.05);
        a[5] = dz(p.axes[5] as f32 / 32767.0f32, 0.05);
        self.b[k][..15].copy_from_slice(&p.b);
        (self.b[k][16], self.b[k][17]) = (a[4] > 0.5, a[5] > 0.5);
    }

    /// The page's pump: the browser's pads W (`navigator.getGamepads()` by index; None where it holds none or a disconnected one) into
    /// the slots (GAMEPAD_REMOVED frees a slot; pf_pad_added runs once, on the pump a pad appears in: the lowest free slot, or never
    /// opened when none is free; pads that appear in one pump take slots in their W3C order), then every slot updated.
    pub fn pump(&mut self, w: &[Option<W3cPad>; W3C_NPAD]) {
        for s in self.slot.iter_mut() {
            if s.is_some_and(|i| w[i as usize].is_none()) {
                *s = None;
            }
        }
        for (i, p) in w.iter().enumerate() {
            let added = p.is_some() && !self.seen[i]; // (GAMEPAD_ADDED)
            self.seen[i] = p.is_some();
            if added
                && !self.slot.contains(&Some(i as u8))
                && let Some(s) = self.slot.iter_mut().find(|s| s.is_none())
            {
                *s = Some(i as u8);
            }
        }
        self.begin();
        for k in 0..PF_NPAD {
            let p = self.slot[k].and_then(|i| w[i as usize].as_ref()).map(sdl_of_w3c);
            self.update(k, p.as_ref());
        }
    }

    /// Each slot's W3C index (the page's slots).
    pub fn slots(&self) -> [Option<usize>; PF_NPAD] {
        self.slot.map(|s| s.map(usize::from))
    }

    /// port: pf_pad_connected.
    pub fn connected(&self, p: usize) -> bool {
        p < PF_NPAD && self.on[p]
    }
    /// port: pf_pad_down of button B (PAD-BUTTON's index) on pad P.
    pub fn down(&self, b: u8, p: usize) -> bool {
        p < PF_NPAD && (b as usize) < PF_NBTN && self.b[p][b as usize]
    }
    /// port: pf_pad_pressed: down now, not at the last pump.
    pub fn pressed(&self, b: u8, p: usize) -> bool {
        self.down(b, p) && !self.prev[p][b as usize]
    }
    /// port: pf_pad_axis (PAD-LX 0, PAD-LY 1, ...).
    pub fn axis(&self, p: usize, a: usize) -> f32 {
        if p < PF_NPAD && a < 6 { self.axes[p][a] } else { 0.0 }
    }
    /// The open pads as a mask (bit P: pad P), what WEBHUD-PROMPT's PAD-CONNECTED-P reads.
    pub fn mask(&self) -> u8 {
        (0..PF_NPAD).fold(0, |m, p| m | ((self.on[p] as u8) << p))
    }
}
