//! Rukia's HUD label (DUEL_RUKIA_CORE §15 / §18): the meter's label is the kit strip's kind (data.rs `kit_kind`, plate.rs `cold`).
/// COLD in the zero form, HAKKA in the Bankai.
pub fn hud_label(kit: &duel_data::Kit) -> &str {
    if kit.form == "bankai" { "HAKKA" } else { "COLD" }
}

/// The Shikai's strip: the frost layers he carries (DUEL_RUKIA_CORE §19; data.rs `kit_kind` 8-11, plate.rs `frost`).
pub fn frost_tag(m: &duel_sim::state::Match, e: duel_sim::ecs::Entity) -> &'static str {
    ["FROST0", "FROST1", "FROST2", "FROST3"][duel_sim::rukia::state::ru_ref(m, e).map_or(0, |r| r.frost.clamp(0, 3)) as usize]
}
