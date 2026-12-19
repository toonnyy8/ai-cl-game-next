//! Look data and pure presentation math (no Bevy).
#![forbid(unsafe_code)]

/// `mark!(i)`: the time since the last mark (or `timing::start`) added to `draw_frame`'s part I. Dev-only (feature `frame-timing`, M5
/// Task 8, `duel-tools draw` with `DRAW_TIME`): without the feature it expands to nothing, so every shipped and gated build is unchanged.
#[cfg(feature = "frame-timing")]
macro_rules! mark {
    ($i:expr) => {
        crate::timing::mark($i)
    };
}
#[cfg(not(feature = "frame-timing"))]
macro_rules! mark {
    ($i:expr) => {};
}
pub mod anim;
pub mod audio;
pub mod canvas;
pub mod cine;
pub mod draw;
pub mod fx;
pub mod fxjson;
pub mod hud;
pub mod kits;
pub mod mesh;
pub mod rig;
pub mod rng;
pub mod scene;
pub mod touch;
pub mod view;
#[cfg(feature = "frame-timing")]
pub mod timing;

pub use draw::{draw_frame, FrameOut};
pub use rng::CosRng;
pub use scene::{Scene, SceneInputs, SoundReq};
