//! Rukia's HUD label (DUEL_RUKIA_CORE §15 / §18): the meter's label is the kit strip's kind (data.rs `kit_kind`, plate.rs `cold`).
/// COLD in the zero form, HAKKA in the Bankai.
pub fn hud_label(kit: &duel_data::Kit) -> &str {
    if kit.form == "bankai" { "HAKKA" } else { "COLD" }
}
