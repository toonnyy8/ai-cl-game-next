//! Rukia's cinematic's look: RU-HAKKA-CINE, the Bankai's release (docs/research/rukia-awaken-anim/hakka-cine.md, DUEL_RUKIA_CORE §18 R21).
//! It is data now (cines.json `ru-hakka-cine`, effects in fx.json `ru-hakka-*`; docs/style/FX_JSON.md) played by `fxjson`: the sim side
//! only stages the pair (`duel_sim::rukia::cine`, ran first). Deferred, not built yet (each is the storyboard's own): RU-HAKKA-BREATH's
//! mouth mist, RU-HAKKA-RIME up the blade, the closed-eyes `Face::Closed`, RU-HAKKA-GATHER's crystals as shards (stars stand in), the
//! rime on him, the Bankai body `rukia-bankai` and the long ice blade W1 `ru-hakka-blade` (the white-out will swap them: one `swap`
//! event), the ribbons' updraft, the clip `ru-hakka-slide` (`ru-hakka` stands in) and the entry clip `ru-hakka-in`'s f0-11
//! (`ru-s-stance-3` stands in).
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
        }
    }

    /// Her scripts' draw-mode look forms at frame CF.
    pub(crate) fn rukia_during(&mut self, m: &Match, k: RuCine, cf: i64, a: Entity, v: Entity, out: &mut FrameOut) {
        match k {
            RuCine::Hakka => self.json_cine_during(m, "ru-hakka-cine", cf, a, v, out),
        }
    }
}
