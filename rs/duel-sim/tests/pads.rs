//! M3b Task 8, ruling M3b-R3: the page reads pads through `navigator.getGamepads()` and maps them as the frozen page's SDL3 does, so a
//! pad binding saved as an SDL gamepad button (20000 + 100 side + i + 50) means the same button on both pages. `pad_map_is_sdls` pins
//! the map against the frozen page's SDL3 (vendor/sdl3-webgpu): the gamepad mapping its emscripten build carries (the `default,*,...`
//! string of lib/libSDL3.a) and the button / axis enums of its SDL_gamepad.h, both copied into tests/fixtures/sdl-gamepad.txt (M6-R4).
use duel_sim::pads::{button, sdl_of_w3c, Pads, W3cPad, PF_NBTN, W3C_NPAD};

/// vendor/sdl3-webgpu's SDL_gamepad.h enum constants and libSDL3.a's emscripten mapping (the fixture's header: how it was read).
const SDL: &str = include_str!("fixtures/sdl-gamepad.txt");

/// The enum constants of NAME (`SDL_GamepadButton` / `SDL_GamepadAxis`) in vendor's SDL_gamepad.h, in order from 0.
fn header_enum(prefix: &str) -> Vec<String> {
    SDL.lines()
        .map(str::trim)
        .filter_map(|l| l.strip_prefix(prefix))
        .map(|l| l.split([',', ' ', '=']).next().unwrap().to_string())
        .filter(|n| n != "INVALID" && n != "COUNT" && !n.starts_with("LABEL"))
        .collect()
}

/// vendor's SDL emscripten build's gamepad mapping (SDL_gamepad_db.h's `#ifdef SDL_JOYSTICK_EMSCRIPTEN` entry): element name -> the
/// joystick element it reads (`b6`, `h0.4`, `a4`).
fn vendor_mapping() -> Vec<(String, String)> {
    let s = SDL.lines().find(|l| l.starts_with("default,*,")).expect("libSDL3.a carries the emscripten default mapping");
    s.split(',').skip(2).filter(|e| !e.is_empty()).map(|e| e.split_once(':').map(|(a, b)| (a.into(), b.into())).unwrap()).collect()
}

/// SDL_gamepad.c's map_StringForGamepadButton (SDL-webgpu@971edb04, the commit tools/vendor-sdl3-webgpu.sh builds vendor/ from): the
/// mapping names in SDL_GamepadButton's order (a compile-time assert there ties its length to the enum's).
const BUTTON_NAMES: [&str; 15] =
    ["a", "b", "x", "y", "back", "guide", "start", "leftstick", "rightstick", "leftshoulder", "rightshoulder", "dpup", "dpdown", "dpleft", "dpright"];
const AXIS_NAMES: [&str; 6] = ["leftx", "lefty", "rightx", "righty", "lefttrigger", "righttrigger"];

/// The joystick element SDL3's emscripten backend (src/joystick/emscripten/SDL_sysjoystick.c, Emscripten_JoyStickConnected /
/// EMSCRIPTEN_JoystickUpdate) makes of W3C "standard" button W (Chrome: 17 buttons, 4 axes): the d-pad (12-15) a hat (up 1, down 4,
/// left 8, right 2), the triggers (6, 7) axes 4 / 5 from their analog values, the rest buttons in order with those six skipped.
fn joystick_element(w: usize) -> String {
    match w {
        6 => "a4".into(),
        7 => "a5".into(),
        12..=15 => format!("h0.{}", [1, 4, 8, 2][w - 12]),
        _ => format!("b{}", [0, 1, 2, 3, 4, 5, 0, 0, 6, 7, 8, 9, 0, 0, 0, 0, 10][w]),
    }
}

/// Each W3C standard button, pressed alone, downs exactly the platform.c button (pf_pad_down's index: SDL's gamepad buttons, 16 / 17
/// the triggers past 0.5) that vendor's SDL maps it to; the names CONTROLS saves (`*bind-pads*`, PAD-BUTTON) are the header's buttons.
#[test]
fn pad_map_is_sdls() {
    let (buttons, axes) = (header_enum("SDL_GAMEPAD_BUTTON_"), header_enum("SDL_GAMEPAD_AXIS_"));
    assert_eq!(&buttons[..15], ["SOUTH", "EAST", "WEST", "NORTH", "BACK", "GUIDE", "START", "LEFT_STICK", "RIGHT_STICK", "LEFT_SHOULDER",
        "RIGHT_SHOULDER", "DPAD_UP", "DPAD_DOWN", "DPAD_LEFT", "DPAD_RIGHT"]);
    assert_eq!(axes, ["LEFTX", "LEFTY", "RIGHTX", "RIGHTY", "LEFT_TRIGGER", "RIGHT_TRIGGER"]);
    let map = vendor_mapping();
    let mut seen = Vec::new();
    for w in 0..17 {
        let el = joystick_element(w);
        let name = &map.iter().find(|(_, e)| *e == el).unwrap_or_else(|| panic!("W3C {w} ({el}): no mapping element")).0;
        let want = match BUTTON_NAMES.iter().position(|n| n == name) {
            Some(b) => b as u8,
            None => 16 + (AXIS_NAMES.iter().position(|n| n == name).expect("a trigger") as u8 - 4), // (platform.c: a[4] / a[5] > 0.5)
        };
        let mut g = W3cPad::standard();
        (g.pressed[w], g.value[w]) = (true, 1.0);
        let mut p = Pads::default();
        p.begin();
        p.update(0, Some(&sdl_of_w3c(&g)));
        let down: Vec<u8> = (0..PF_NBTN as u8).filter(|&b| p.down(b, 0)).collect();
        assert_eq!(down, [want], "W3C button {w} ({el} = {name})");
        seen.push(want);
    }
    assert_eq!(seen, [0, 1, 2, 3, 9, 10, 16, 17, 4, 6, 7, 8, 11, 12, 13, 14, 5]);
    // PAD-BUTTON (platform.lisp): every name CONTROLS binds and the menus read, by the header's enum
    for (n, h) in [("a", "SOUTH"), ("b", "EAST"), ("x", "WEST"), ("y", "NORTH"), ("back", "BACK"), ("start", "START"), ("ls", "LEFT_STICK"),
        ("rs", "RIGHT_STICK"), ("lb", "LEFT_SHOULDER"), ("rb", "RIGHT_SHOULDER"), ("dpad-up", "DPAD_UP"), ("dpad-down", "DPAD_DOWN"),
        ("dpad-left", "DPAD_LEFT"), ("dpad-right", "DPAD_RIGHT")]
    {
        assert_eq!(button(n) as usize, buttons.iter().position(|b| b == h).unwrap(), "{n}");
    }
    assert_eq!((button("lt"), button("rt")), (16, 17));
    for (k, n) in [(duel_sim::screens::pad::A, "a"), (duel_sim::screens::pad::B, "b"), (duel_sim::screens::pad::START, "start"),
        (duel_sim::screens::pad::DPAD_UP, "dpad-up"), (duel_sim::screens::pad::DPAD_DOWN, "dpad-down"),
        (duel_sim::screens::pad::DPAD_LEFT, "dpad-left"), (duel_sim::screens::pad::DPAD_RIGHT, "dpad-right")]
    {
        assert_eq!(k, button(n), "screens::pad {n}");
    }
}

/// The analog path: a stick through SDL's `(Sint16)(32767.0f * axis)` and platform.c's 0.2 radial dead zone (+Y up), a trigger's
/// analog value through SDL's half-range map and the 0.05 dead zone; the hat's precedence (up over down, left over right:
/// EMSCRIPTEN_JoystickUpdate); PAD-PRESSED is a press since the last pump; slots as pf_pad_added (the lowest free, kept until unplugged).
#[test]
fn pad_axes_hat_and_slots() {
    let mut g = W3cPad::standard();
    g.axes[0] = 0.5;
    g.axes[1] = -0.1; // (inside the dead zone with x: the radius counts)
    (g.pressed[6], g.value[6]) = (false, 0.3);
    (g.pressed[12], g.pressed[13], g.pressed[14], g.pressed[15]) = (true, true, true, true);
    let s = sdl_of_w3c(&g);
    assert_eq!((s.axes[0], s.axes[1], s.axes[4]), (16383, -3276, 9830)); // (32767 x 0.5 truncated; trigger -0.4 -> -13106 -> 9830)
    assert_eq!(&s.b[11..15], [true, false, true, false], "up over down, left over right");
    let mut p = Pads::default();
    p.begin();
    p.update(1, Some(&s));
    let (x, y) = (16383.0f32 / 32767.0, -3276.0f32 / 32767.0);
    let m = libm::sqrtf(x * x + y * y);
    let k = (m - 0.2) / (1.0 - 0.2) / m;
    assert_eq!((p.axis(1, 0), p.axis(1, 1)), (x * k, -y * k));
    assert_eq!(p.axis(1, 4), (9830.0f32 / 32767.0 - 0.05) / (1.0 - 0.05));
    assert!(!p.down(16, 1) && p.down(11, 1) && p.pressed(11, 1) && p.connected(1) && !p.connected(0));
    p.begin();
    p.update(1, Some(&s));
    assert!(p.down(11, 1) && !p.pressed(11, 1), "held: no second press");
    // the page's slots: W3C pads 2 then 0 connect; 2 takes slot 0, 0 slot 1; 2 unplugged frees slot 0, which 3 then takes
    let mut q = Pads::default();
    let pads = |on: &[usize]| std::array::from_fn::<_, W3C_NPAD, _>(|i| on.contains(&i).then(W3cPad::standard));
    q.pump(&pads(&[2]));
    q.pump(&pads(&[0, 2]));
    assert_eq!(q.slots(), [Some(2), Some(0), None, None]);
    q.pump(&pads(&[0]));
    q.pump(&pads(&[0, 3]));
    assert_eq!(q.slots(), [Some(3), Some(0), None, None]);
}

/// M6 Task 7, the fifth pad (DIVERGENCES §2's pads row): platform.c's pf_pad_added runs once per SDL GAMEPAD_ADDED, on the pump the pad
/// appears in, and gives it the lowest free slot; with none free the pad is never opened, not even once a slot frees later. So a pad at
/// W3C index 4 that appears after a lower one is unplugged takes the freed slot, and a fifth pad present beside four never plays.
#[test]
fn fifth_pad_after_unplug() {
    let pads = |on: &[usize]| std::array::from_fn::<_, W3C_NPAD, _>(|i| on.contains(&i).then(W3cPad::standard));
    let mut q = Pads::default();
    q.pump(&pads(&[0, 1, 2, 3]));
    q.pump(&pads(&[0, 2, 3]));
    q.pump(&pads(&[0, 2, 3, 4]));
    assert_eq!(q.slots(), [Some(0), Some(4), Some(2), Some(3)], "index 4 after an unplug: the freed slot");
    assert!(q.connected(1));
    let mut r = Pads::default();
    r.pump(&pads(&[0, 1, 2, 3, 4]));
    assert_eq!(r.slots(), [Some(0), Some(1), Some(2), Some(3)]);
    r.pump(&pads(&[0, 2, 3, 4]));
    assert_eq!(r.slots(), [Some(0), None, Some(2), Some(3)], "the fifth's GAMEPAD_ADDED found no slot: never opened");
    assert!(!r.connected(1));
}
