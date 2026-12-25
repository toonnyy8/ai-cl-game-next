//! Rukia's cinematic's look: RU-HAKKA-CINE, the Bankai's release (docs/research/rukia-awaken-anim/hakka-cine.md, DUEL_RUKIA_CORE §18 R21).
//! It is data now (cines.json `ru-hakka-cine`, effects in fx.json `ru-hakka-*`; docs/style/FX_JSON.md) played by `fxjson`: the sim side
//! only stages the pair (`duel_sim::rukia::cine`, ran first). The storyboard's details are data too (DEVLOG §925): the closed eyes
//! (`face` op, `Face::Closed`), BREATH, RIME, GATHER, LAKE, SNOW, FROST-V, the ribbon's updraft (`ribbon_lift`) and the blade forming
//! (`ru-hakka-forge`; the Shikai blade stays through the pillar, `ru-ice` swaps in at f126). The clips are the pipeline's (DEVLOG §938):
//! `ru-hakka-in` f0-9 at 0.375 (24 f) then held, its f9-11 snap under the white-out (f46-48) then held, `ru-hakka-slide` from f126.
use crate::draw::FrameOut;
use crate::scene::Scene;
use duel_sim::ecs::Entity;
use duel_sim::rukia::cine::RuCine;
use duel_sim::state::Match;

impl Scene<'_> {
    /// Her scripts' step-mode look forms at frame CF.
    pub(crate) fn rukia_at(&mut self, m: &Match, k: RuCine, cf: i64, a: Entity, v: Entity) {
        match k {
            RuCine::Hakka => self.json_cine_at(m, "ru-hakka-cine", cf, a, v),
            RuCine::Zero => self.json_cine_at(m, "ru-zero-cine", cf, a, v),
        }
    }

    /// Her scripts' draw-mode look forms at frame CF.
    pub(crate) fn rukia_during(&mut self, m: &Match, k: RuCine, cf: i64, a: Entity, v: Entity, out: &mut FrameOut) {
        match k {
            RuCine::Hakka => self.json_cine_during(m, "ru-hakka-cine", cf, a, v, out),
            RuCine::Zero => self.json_cine_during(m, "ru-zero-cine", cf, a, v, out),
        }
    }
}
