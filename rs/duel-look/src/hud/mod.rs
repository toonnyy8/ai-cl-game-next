//! The paint stream's engine layer (docs/duel/DUEL_LISP_HUD.md §4): what the Lisp HUD draws through, ported from engine/lisp/
//! paint.lisp, paint-shapes.lisp, text.lisp, layout.lisp, tween.lisp and hot.lisp. `Paint` writes `FrameOut.hb` (or `hk` under
//! `Paint::back`); `FrameOut::begin` empties both each frame (BEGIN-FRAME), `Paint::reset` is PAINT-RESET. Pure data, no clock: the
//! UI clock, the density and reduced motion are the caller's inputs.
pub mod hot;
pub mod layout;
pub mod paint;
pub mod shapes;
pub mod text;
pub mod tween;

pub use hot::Hot;
pub use layout::Lay;
pub use paint::{rgba, Font, Paint, Pen};
pub use shapes::{path_points, Ell, Xf};
pub use text::Align;
