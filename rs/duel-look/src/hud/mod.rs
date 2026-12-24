//! The paint stream's engine layer (docs/duel/DUEL_LISP_HUD.md §4): what the Lisp HUD draws through, ported from engine/lisp/
//! paint.lisp, paint-shapes.lisp, text.lisp, layout.lisp, tween.lisp and hot.lisp. `Paint` writes `FrameOut.hb` (or `hk` under
//! `Paint::back`); `FrameOut::begin` empties both each frame (BEGIN-FRAME), `Paint::reset` is PAINT-RESET. Pure data, no clock: the
//! UI clock, the density and reduced motion are the caller's inputs. On it, the battle HUD (lhud-*.lisp, webhud.lisp: `Hud`,
//! battle.rs) and its model (`webhud::Web::sync`, called at FLOW-UPDATE's end); the menus (lhud-menu*.lisp: menu*.rs, drawn by
//! `Hud::menu_draw`) and theirs (`webui::Ui`).
pub mod barro;
pub mod battle;
pub mod cards;
pub mod clock;
pub mod data;
pub mod deck;
pub mod fx;
pub mod geom;
pub mod hisagi;
pub mod hot;
pub mod layout;
pub mod menu;
pub mod menu_data;
pub mod menu_front;
pub mod menu_geom;
pub mod menu_parts;
pub mod menu_select;
pub mod menu_set;
pub mod model;
pub mod overlay;
pub mod plate;
pub mod rukia;
pub mod paint;
pub mod shapes;
pub mod text;
pub mod tween;
pub mod webhud;
pub mod webui;
pub mod yama;

pub use battle::Hud;
pub use hot::Hot;
pub use layout::Lay;
pub use paint::{rgba, Font, Paint, Pen};
pub use shapes::{path_points, Ell, Xf};
pub use text::Align;
