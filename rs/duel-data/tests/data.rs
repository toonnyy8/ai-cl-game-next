//! The loader's exactness proof against the extractor (Tasks 4-5): counts, the float checksum, the serde float path.
use duel_data::checksum::{self, Float};
use duel_data::{Data, Datum};
use std::path::Path;

fn dir() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/data"))
}

fn data() -> Data {
    Data::load(dir()).expect("load")
}

#[test]
fn loads_every_file() {
    let d = data();
    let counts = d.counts();
    assert_eq!(counts, d.manifest.counts);
    assert_eq!(counts.len(), 14);
    assert_eq!(d.moves.len(), 680);
    assert_eq!(d.manifest.skipped_tuning, 3);
}

#[test]
fn embedded_equals_load() {
    let (a, b) = (Data::embedded(), data());
    assert_eq!(a.counts(), b.counts());
    assert_eq!(checksum::floats(&a), checksum::floats(&b));
}

/// The embedded atlas is the file, whole (hud-font/ is outside the checksum).
#[test]
fn hud_atlas_equals_the_file() {
    assert!(duel_data::hud_atlas() == std::fs::read(dir().join("hud-font/atlas.r8")).unwrap());
}

#[test]
fn float_checksum_matches_manifest() {
    let d = data();
    assert_eq!(format!("{:016x}", checksum::floats(&d)), d.manifest.float_checksum);
    assert_eq!(d.manifest.float_checksum, "01b92bce4396b8e5"); // (2026-12-25 DEVLOG 966: the two awakening cinematics (cines.json, fx.json), the clip ru-zero-circle, the glyph 裁, was a8f95a644d6d6df5; 2026-12-25 DEVLOG 965: the five other generated heads, the opened eye of Lille moved with his, was 8785b285a1ac5bdf; 2026-12-25 DEVLOG 965: Ichigo's generated head and folded horn (`mesh` shapes), Lille's h-shaped legs, was 524e3426179238c3; 2026-12-25 Lille batches 2-3: the jilliel and shin kits, 36 moves (644 -> 680), was e1cea5deba8e05fc; 2026-12-25 R6: Lille's weapons / poses / clips and his bodies' specs moved from their files into the art pack art-barro.json (checked first), the same rows, the float order changed, was 3afd4f88ce777f00 (44697855de3c95f8 before the specs moved); 2026-12-25: Lille's art rows merged from retired-kits (tools/port/lille-extract: 4 bodies, 31 weapons, 183 poses, 126 clips, br-f2 in grip_clips; nothing reads them yet), was d7f574ce1b7be7fe; 2026-12-20: Rukia awakened clips: ru-z-j5, 凍觸 ru-z-n1a/b/c + as1, 氷震 ru-z-n2a/b/c + as2, the Bankai stances ru-b-stance-1/2/3, ru-hakka-in, ru-hakka-slide installed, the nine zero moves switched to their clips, RU-HAKKA-CINE on ru-hakka-in / ru-hakka-slide (DUEL_RUKIA_CORE §18, DEVLOG §938), was f8f6840708e73901; 2026-12-20: Rukia absolute zero ru-z-j4 + ru-z-sa installed (DUEL_RUKIA_CORE §18, R26 / R29), was 8e33ee4c585fd01d; merge hakka-detail: the closed-eyes face meshes 871-874 + the cine details, 2026-12-20, was 26450465a5c3e7f2; 2026-12-20: Rukia absolute zero J1-J3 re-cut installed (ru-z-j1..j3, DUEL_RUKIA_CORE §18), was 21faf8365878920c; R27: ru-b-j1..j5 slide 0.3, reach -0.3, 2026-12-20, was d326126f5dd3c376; 2026-12-20: Rukia's zero and Bankai bodies and the ice blade restored (DUEL_RUKIA_CORE §18), was e760576946f65137; + fx.json / cines.json, the data-driven effects and cinematics (docs/style/FX_JSON.md), was e449e99b38623e8d; R20 + R19: ru-z-j1..j5 slide 0.3, reach -0.3, tick RU-TELL (DUEL_RUKIA_CORE §18), 2026-12-19, was 51a7686612937fe5; Rukia zero group 1: ru-z-j1/j2/j3 + ru-z-stance-2/3 installed (clips 451 -> 456; DUEL_RUKIA_CORE §18), 2026-12-19, was 625468be97827ee1; Rukia's awakened NA 5 links: zero and bankai ru-z-j4/j5, ru-b-j4/j5, moves 621 -> 625, was 42722bf35b0a6b31; 2026-12-18: Rukia's NA string 3 -> 5 links (ru-j4, ru-j5, ru-j3 rebalanced; moves 584 -> 586), DEVLOG §913, was ea9085646d78cd1c; 2026-12-17: Rukia's three Shikai stance clips ru-s-stance-1/2/3, DEVLOG §908: was 59d1faa369f28917; 2026-12-17: STYLE_INKWASH §8: + *INK-SWING-LIGHT* (the light swings), was 498217f3c1767a3c; 2026-12-17: Rukia batch 2: 6 Shikai switch routes (+18 moves -> 584), Shikai hazards & hooks, CPU dswitch strategy, debug 85000-85099; was b1b04f306d95643c; + Rukia's Shikai kit (rukia/base, 17 moves, kits.json 13; DUEL_RUKIA_CORE batch 1), was 2ea2dc5365025151; Rukia's art pruned to the Shikai (the ru-0- / ru-18- / ru-50- clips and poses, the frost and ice weapons, rukia-zero and -bankai dropped, DUEL_RUKIA_CORE §8; was d05deff7c82e6545 before the pruning); + Rukia's art rows merged from rukia-art (DUEL_RUKIA_CORE §3.1: 4 bodies, 24 weapons, 81 poses, 95 clips, 22 grip_clips), was 9508f88482cdede8; 2026-12-17: the faces' rebuild (FACES.md): the Ichigo / Hisagi / Kenpachi jaws, the ten head mesh counts, was 33495d3f146d8d25; 2026-12-14: STYLE_INKWASH §7: + *INK-SLASH-N*, -LEN, -SPEED, -CONE, -LIFE (the slash marks), was 96910dd0e0682d4b; 2026-12-14: STYLE_INKWASH step 2 merged on ink-batch: the six lanes' *INK-…* knobs (*INK-TRAIL-SMEAR*, *INK-AURA-MARK*, *INK-KEN-WAVE*, *INK-STAMP-STAIN-R*), was 99b9edc692c36d5c; 2026-12-14: STYLE_INKWASH step 2 ink-stamp lane: *INK-BACKING* [0.9, 1.0, 0.2], *INK-STAIN-SHAPE* [0.8, 0.8, 0.25, 0.75, 0.15, 0.6], + *INK-STAMP-STAIN-R* 1.8, was e51a72e7a5668aa6; 2026-12-14: + STYLE_INKWASH prototype's *INK-…* knobs and the ink preset's "wash", was b9b989b00702285b; 2026-12-14: + DUEL_HITFEEL batch 2's *HF-DMG-* knobs, was c0adccee3598972a; 2026-12-03: + *HF-DUCK-DMG*, was 12354ef6a34c2111; + DUEL_HITFEEL's *HF-…* knobs, batch 1; was 3ddcd77c9a34edf5, before that 6640f0fd66ac0848)
}

/// The typed structs read numbers through serde_json (f64, then `as f32`); the checksum parses each token exactly
/// (`str::parse::<f32>`). Equal bits on every float token of every file = the typed fields hold the extractor's bits.
#[test]
fn serde_float_path_is_exact() {
    let d = data();
    let mut n = 0usize;
    for (name, text) in d.files() {
        checksum::for_each_float_token(&text, |tok, f| {
            if let Float::F32(x) = f {
                let s: f32 = serde_json::from_str(tok).unwrap();
                assert_eq!(s.to_bits(), x.to_bits(), "{name}: token {tok}");
                n += 1;
            }
        });
    }
    assert!(n > 500_000, "{n}"); // 526441 f32 tokens in the 2026-11-26 extract
}

#[test]
fn edge_floats() {
    let text = br#"[1.4,-0.0,1.4012985e-45,{"f64":"3.141592653589793"},7,"1.5"]"#;
    let mut got = vec![];
    checksum::for_each_float_token(text, |_, f| got.push(f));
    assert_eq!(got.len(), 4);
    let typed: Vec<Datum> = serde_json::from_slice(text).unwrap();
    for (g, t) in got.iter().zip(&typed) {
        match (g, t) {
            (Float::F32(a), Datum::F32(b)) => assert_eq!(a.to_bits(), b.to_bits()),
            (Float::F64(a), Datum::F64(b)) => assert_eq!(a.to_bits(), b.to_bits()),
            _ => panic!("{g:?} vs {t:?}"),
        }
    }
    let bits: Vec<u64> = got
        .iter()
        .map(|f| match f {
            Float::F32(x) => x.to_bits() as u64,
            Float::F64(x) => x.to_bits(),
        })
        .collect();
    assert_eq!(bits, [0x3fb33333, 0x80000000, 0x00000001, 0x400921fb54442d18]);
    assert!(matches!(typed[4], Datum::Int(7)));
}

/// ECL's (integer-decode-float x) triples from docs/bevy/M0_NOTES.md §3 (tools/port/extract/json.lisp) and its two 13-byte vectors.
#[test]
fn decode_matches_ecl() {
    let f32s: [(u32, u64, i32, i8); 8] = [
        (0x00000000, 0, 0, 1),
        (0x80000000, 0, 0, -1),
        (0x00000001, 8388608, -172, 1),
        (0x007fffff, 16777214, -150, 1),
        (0x00800000, 8388608, -149, 1),
        (1.0f32.to_bits(), 8388608, -23, 1),
        (1.4f32.to_bits(), 11744051, -23, 1),
        (f32::MAX.to_bits(), 16777215, 104, 1),
    ];
    for (b, m, e, s) in f32s {
        assert_eq!(checksum::integer_decode(Float::F32(f32::from_bits(b))), (m, e, s), "{b:#x}");
    }
    let f64s: [(f64, u64, i32, i8); 4] = [
        (0.0, 0, 0, 1),
        (-0.0, 0, 0, -1),
        (std::f64::consts::PI, 7074237752028440, -51, 1),
        (f64::from_bits(1), 4503599627370496, -1126, 1),
    ];
    for (x, m, e, s) in f64s {
        assert_eq!(checksum::integer_decode(Float::F64(x)), (m, e, s), "{x}");
    }
    assert_eq!(
        checksum::bytes(Float::F32(1.0)),
        [0x00, 0xe9, 0xff, 0xff, 0xff, 0x00, 0x00, 0x80, 0, 0, 0, 0, 0]
    );
    assert_eq!(checksum::bytes(Float::F32(-0.0)), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}

/// Yamamoto's NS1c and its two garb copies (yama.lisp *YA-GARB-COPIES*): CAP volumes of length 4.5, 4.5 x 1.2, 4.5 x 1.4.
/// The last is 6.2999997 in f32 (the game's product), not 6.3f32.
#[test]
fn garb_copy_present() {
    let d = data();
    let mut lens: Vec<f32> = d
        .moves
        .iter()
        .filter(|m| m.name == "ya-e-n1c")
        .map(|m| {
            let v = m.hits[0].vols[0];
            assert_eq!(v[0], 1.0, "{}: not a CAP", m.id);
            v[2]
        })
        .collect();
    lens.sort_by(f32::total_cmp);
    assert_eq!(lens, [4.5, 4.5f32 * 1.2, 4.5f32 * 1.4]);
    assert_eq!(lens[2], 6.2999997);
    assert!(d.moves.iter().any(|m| m.id == "yamamoto/bankai/ya-e-n1c"));
}

/// Typed hit volumes carry the same bits as a serde_json::Value walk of the same move (arrays: no key-order question).
#[test]
fn typed_vols_match_walk() {
    let d = data();
    let raw: Vec<serde_json::Value> = serde_json::from_slice(&d.file("moves.json")).unwrap();
    let mut n = 0;
    for (m, v) in d.moves.iter().zip(&raw) {
        assert_eq!(v["id"], m.id.as_str());
        for (h, hv) in m.hits.iter().zip(v["hits"].as_array().unwrap()) {
            let walk: Vec<u32> = hv["vols"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|vol| vol.as_array().unwrap().iter().map(|x| (x.as_f64().unwrap() as f32).to_bits()))
                .collect();
            let typed: Vec<u32> = h.vols.iter().flatten().map(|x| x.to_bits()).collect();
            assert_eq!(typed, walk, "{}", m.id);
            n += typed.len();
        }
    }
    assert!(n > 2000, "{n}");
}

/// Move.params and Kit.core typed (Task 3, M1): every move and form loads, spot values per key kind.
#[test]
fn params_typed_for_every_move() {
    let d = data();
    assert_eq!(d.moves.len(), 680);
    let m = |id: &str| &d.moves.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("{id}")).params;
    assert_eq!(m("kenpachi/nozarashi/ke-s-n1a").ns_next.as_deref(), Some("ke-s-n1b"));
    assert!(d.moves.iter().any(|x| x.params.burst == Some([100, 150, 200, 260])));
    assert!(d.moves.iter().any(|x| x.params.chain == Some([-70.0, 70.0, 3.0, 0.8, 1.4])));
    assert!(d.moves.iter().any(|x| x.params.window == Some([2, 25])));
    assert_eq!(d.moves.iter().filter(|x| x.params.lv_up).count(), 16);
    assert_eq!(d.moves.iter().filter(|x| x.params.melee_range.is_some()).count(), 111);
    let k = &d.kits.kits["kenpachi"]["nozarashi"].core;
    assert_eq!(k.ns, ["ke-s-n1a", "ke-s-n2a"]);
    assert!(k.sp_cost_mult.is_some() && !k.sp_free);
    assert_eq!(d.kits.kits["hisagi"]["bankai"].core.range, Some([3.0, 4.5]));
    assert!(d.kits.kits.values().flat_map(|f| f.values()).all(|k| !k.core.as_segs.is_empty() && k.core.mult > 0.0));
}

/// The page's file path (docs/bevy/BEVY_PORT.md §7.3): the repo's files handed in as bytes (index.html's `devData`) load to the same Data
/// as the embedded copy, and a malformed file is an Err naming the file, not a stop at a checksum.
#[test]
fn files_as_bytes_equal_the_embedded_copy() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let rd = |f: &str| std::fs::read(dir.join(f)).map_err(|e| format!("{f}: {e}"));
    let a = duel_data::Data::load_with(rd).unwrap();
    assert_eq!(checksum::floats(&a), checksum::floats(&duel_data::Data::embedded()));
    assert!(a.dev_line("data/").contains(&format!("(manifest {})", a.manifest.float_checksum)));
    let bad = duel_data::Data::load_with(|f| if f == "fx.json" { Ok(b"{".to_vec()) } else { rd(f) });
    assert!(bad.err().unwrap().contains("fx.json"));
}
