//! The thumb deck as the game sees it: onehand.lisp's `*touch*` and `*deck*` read from outside the device. The touch device (duel-look's
//! `TouchDeck`) writes it once a frame in ONEHAND-FRAME's slot (`PilotInput::poll`) and again after each of P1's reads (a Burst spends
//! the contact); the sim reads `sp` (CORE-TOUCH-SP-P), the look the rest (WEBHUD-DECK's model, HUD-STICK, the menus' tap). Plain data:
//! all off without a touch device (the tools, a desktop window). gid, ox and oy move only in the poll, so `sp` is the frame's value in
//! every step, rollouts included, as the Lisp's live recogniser is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thumb {
    /// CORE-TOUCH-SP-P: a gesture contact is down and went down in the pad's SP zone.
    pub sp: bool,
    /// A finger is down (pending or resting, not dragging) and went down in the pad's attack zone: a J hold (Rukia's, DUEL_RUKIA_CORE §18).
    pub atk: bool,
    /// TOUCH-ACTIVE-P, TOUCH-RESTING-P, the stick's origin (window px), TOUCH-DPX.
    pub active: bool,
    pub resting: bool,
    pub ox: f32,
    pub oy: f32,
    pub dpx: f32,
    /// TOUCH-TAPPED-P this frame, at TOUCH-TAP-X / -Y (the menus' tap).
    pub tap: Option<[f32; 2]>,
    /// The finger held, how far across from where it went down (window px): SELECT's paper follows it.
    pub drag: Option<f32>,
    /// The last recognised gesture (TOUCH-GLYPH), its time (ms) and place, the last flick's stroke (px).
    pub glyph: i64,
    pub glyph_t: f32,
    pub glyph_x: f32,
    pub glyph_y: f32,
    pub fx: f32,
    pub fy: f32,
    /// Chip 7 (爆): a finger on it, its hold (ms) > 0, down (its hold done): WEBHUD-DECK's V4 bits and RV-HOLDING-P.
    pub rv_slot: bool,
    pub rv_hold: bool,
    pub rv_down: bool,
    /// `*deck*` (the pad x0 y0 x1 y1, then cx cy r per chip), `*deck-rect*`, `*deck-split-at*` (window px; fractions).
    pub deck: [f32; 28],
    pub rect: [f32; 4],
    pub split_at: [f32; 2],
}

impl Default for Thumb {
    fn default() -> Thumb {
        Thumb {
            sp: false,
            atk: false,
            active: false,
            resting: false,
            ox: 0.0,
            oy: 0.0,
            dpx: 1.0,
            tap: None,
            drag: None,
            glyph: 0,
            glyph_t: -1e4,
            glyph_x: 0.0,
            glyph_y: 0.0,
            fx: 0.0,
            fy: 0.0,
            rv_slot: false,
            rv_hold: false,
            rv_down: false,
            deck: [0.0; 28],
            rect: [0.0; 4],
            split_at: [0.0; 2],
        }
    }
}
