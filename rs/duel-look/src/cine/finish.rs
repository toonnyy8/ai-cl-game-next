//! Each Kikon cinematic's finishing strike, by cinematic frame: a table beside the scripts that play it, and HF7's pre-duck that
//! reads it (`Scene::pre_duck`; the envelope and the mixer are `audio::duck`). `tests/duck.rs` plays every cinematic and checks the
//! table against the scripts.
//! ponytail: HF4's finishing negatives stay in the kits' scripts, inside the frame arms that also play the shatter and the sounds
//! (two in shared helpers, `ichigo.rs` / `yama.rs` `impact` beats); Hisagi's Kosa, Kari and Kagi-gari put theirs 2 / 2 / 8 frames
//! before these strikes (104 / 88 / 96). Reading this table there would move those three; add per-cinematic offsets if it must.
use crate::scene::{push_sound, Scene, SoundReq};
use duel_sim::cine::CineName;

/// Each Kikon cinematic's finishing strike: the first frame whose look forms play `konpaku-shatter` (the Konpaku shattering), for
/// the cinematics whose silence beat does not already cover the pre-duck's window. `tests/duck.rs` plays every cinematic and checks
/// this table against the scripts.
pub fn finish_frame(c: CineName) -> Option<i64> {
    use duel_sim::hisagi::cine::HsCine as H;
    use duel_sim::ichigo::cine::IcCine as I;
    use duel_sim::ken::cine::KenCine as K;
    use duel_sim::yama::cine::YaCine as Y;
    Some(match c {
        CineName::SoulBreak => 40,
        CineName::Ken(K::KrKikon) => 100,
        CineName::Ken(K::ZhKikon) => 96,
        CineName::Ken(K::ZKikon1) => 144,
        CineName::Ken(K::ZKikon2) => 156,
        CineName::Ken(K::ZKikon3) => 122,
        CineName::Ken(K::SKikon1) => 112,
        CineName::Ken(K::SKikon2) => 228,
        CineName::Ichigo(I::Kikon) => 262,
        CineName::Ichigo(I::KessaKikon | I::HeavyKikon | I::RushKikon | I::ChainKikon) => 124,
        CineName::Ichigo(I::KessaGetsuga) => 222,
        CineName::Ichigo(I::Haste) => 110,
        CineName::Hisagi(H::Kare) => 142,
        CineName::Hisagi(H::Kosa) => 106,
        CineName::Hisagi(H::Koshu) => 150,
        CineName::Hisagi(H::Kubikake) => 81,
        CineName::Hisagi(H::Raiden) => 100,
        CineName::Hisagi(H::Kari) => 90,
        CineName::Hisagi(H::KagiGari) => 104,
        CineName::Hisagi(H::KusariAme) => 110,
        CineName::Yama(Y::Shiranui) => 122,
        CineName::Yama(Y::Ennetsu) => 132,
        CineName::Yama(Y::Nadegiri | Y::Tenchi) => 86,
        CineName::Yama(Y::Higashi) => 104,
        CineName::Yama(Y::Nishi) => 226,
        CineName::Yama(Y::Minami) => 260,
        _ => return None,
    })
}

impl Scene<'_> {
    /// HF7 (b): the music ducks for the pre-duck's window before cinematic C's finishing strike (no filter), at frame CF.
    pub(crate) fn pre_duck(&mut self, c: CineName, cf: i64) {
        let k = self.duck_kn;
        if finish_frame(c).is_some_and(|f| cf == f - k.pre_frames()) {
            push_sound(&mut self.sounds, SoundReq::Duck { gain: k.pre_gain, lp_hz: 0.0, hold: k.pre_secs, rel: k.rel });
        }
    }
}
