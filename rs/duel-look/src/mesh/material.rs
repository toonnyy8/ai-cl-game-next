//! What a surface is made of (docs/style/STYLE_MIX.md): the material shading (duel-app mix.wgsl) lights each as its real counterpart.
//! Packed into the vertex colour's red as r + 2 x material (frame.wgsl `unpack`), so a vertex stays 9 floats.
use super::meshgen::V3;

pub const CLOTH: u8 = 0;
pub const SKIN: u8 = 1;
pub const HAIR: u8 = 2;
pub const METAL: u8 = 3;
pub const LEATHER: u8 = 4;
/// Drawn: eyes, brows, ink, markings: palette colours, no light of their own.
pub const DRAWN: u8 = 5;
pub const ICE: u8 = 6;
pub const BONE: u8 = 7;
/// PAINT FLAKES: paint, lit as the plain cel look lights it.
pub const PAINT: u8 = 8;

/// A body shape's material, by its palette key.
pub fn of_key(key: &str) -> u8 {
    match key {
        "skin" | "skin-d" | "fold-s" | "crease" | "scar" | "wound" | "nose" => SKIN,
        "hair" | "hair-k" | "beard" => HAIR,
        "stud" | "blade" | "edge" | "link" | "chain" | "button" => METAL,
        "band" | "scab" | "sole" | "badge" | "plaque" => LEATHER,
        "eye" | "pupil" | "core" | "shine" | "lid" | "iris-h" | "brow" | "mouth" | "clench" | "teeth" | "mark" | "stripe" | "mask" | "blood" | "scar-glow" | "ember" | "split" => DRAWN,
        "ice" => ICE,
        "horn" | "horn-d" | "beak" | "bone" | "cream" | "cream-d" | "band-c" => BONE,
        _ => CLOTH,
    }
}

/// A weapon vertex's, by its colour (weapons.json has no keys): bandage and wrap whites are cloth, Sode no Shirayuki's ice white ice, a
/// saturated colour (a hilt's binding, a scabbard) leather and lacquer, every grey and near-black steel.
pub fn of_weapon(c: V3) -> u8 {
    let hex = c.iter().fold(0u32, |h, x| h << 8 | (x * 255.0).round() as u32);
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    match hex {
        0xd8d6cc | 0xecece8 | 0xececea | 0xe4e2da | 0xe6e4dc => CLOTH,
        0xe6ecf4 | 0xdbe6f2 | 0xf4f6f8 | 0xeceef2 | 0xf0f2f7 | 0xffffff => ICE,
        0x151a28 => METAL, // (Zangetsu's blue-black blade)
        _ if hi > 0.2 && (hi - lo) / hi > 0.25 => LEATHER,
        _ => METAL,
    }
}

/// Mark the vertices DATA (rows of 9) as material M.
pub fn mark(data: &mut [f32], m: u8) {
    for v in data.as_chunks_mut::<9>().0 {
        v[6] += 2.0 * m as f32;
    }
}

/// A vertex colour's red without its material.
pub fn red(r: f32) -> f32 {
    r - 2.0 * (r * 0.5).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_carries_its_material() {
        for m in 0..=PAINT {
            for c in [0.0f32, 0.05, 0.5, 1.0] {
                let mut v = [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, c, 0.3, 0.2];
                mark(&mut v, m);
                assert!((red(v[6]) - c).abs() < 1e-6 && (v[6] * 0.5).floor() == m as f32, "{m} {c}");
            }
        }
        assert_eq!((of_key("skin"), of_key("haori"), of_weapon([1.0; 3]), of_weapon([0.8, 0.82, 0.85])), (SKIN, CLOTH, ICE, METAL));
    }
}
