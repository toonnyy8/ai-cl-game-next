//! Look data and pure presentation math (no Bevy).
#![forbid(unsafe_code)]
pub mod anim;
pub mod audio;
pub mod canvas;
pub mod cine;
pub mod draw;
pub mod fx;
pub mod hud;
pub mod kits;
pub mod mesh;
pub mod rig;
pub mod rng;
pub mod scene;
pub mod touch;

pub use draw::{draw_frame, FrameOut};
pub use rng::CosRng;
pub use scene::{Scene, SceneInputs, SoundReq};
