//! The picture against the draw key (docs/bevy/M3A_NOTES.md §5-§8): `duel-tools draw --check` on the quiet, slowmo, forms, portrait
//! cinematic and battle scenes, every array (`hb` / `hk`, the battle HUD, since M3b Task 3), the cosmetic RNG's state on every keyed
//! frame. Each fails when the key is missing (`$ORACLE`, else `build/oracle`); each skips only under `ORACLE=none` (M6-R7).
use std::process::Command;

fn oracle() -> String {
    // (duel_sim::oracle_dir: `ORACLE`, else build/oracle; no key there panics with how to get it, M6-R7)
    duel_sim::oracle_dir().expect("ORACLE=none: the test returned before this").to_str().unwrap().to_string()
}

/// The arrays every scene here compares (R11's `cosrng_draw_order`: `rng`; `ui`, the canvas words, since Task 8; `hb` / `hk`, the
/// battle HUD, since M3b Task 3).
const ARRAYS: &str = "fu,p,dq,fxa,fxb,ui,ft,hb,hk,rng,sound";

/// `draw OK SCENE`, or `draw RETIRED SCENE` for a scene whose comparison a requested change retired (duel-tools draw.rs RETIRED,
/// docs/bevy/PARITY_RETIRED.md): replayed whole, its vpad reads and inputs compared, its allocations counted, its arrays not.
fn ok(out: &str, scene: &str) -> bool {
    out.starts_with(&format!("draw OK {scene} ")) || out.starts_with(&format!("draw RETIRED {scene} "))
}

/// Runs `draw --check` on SCENE (bit for bit but one scene: below); asserts `draw OK` (or RETIRED) and 0 allocations a frame after frame 0.
fn check(scene: &str) {
    let file = format!("{}/draw/{scene}.bin", oracle());
    assert!(std::path::Path::new(&file).exists(), "{file}: missing (set ORACLE)");
    // bit for bit (`--exact`) but cine-ic-kessa-getsuga: its black C (VFX-IC-C-CUT) goes through the native image's 80-bit long-float
    // `pi` (sinl / powl), computed here in doubles: within 2.05e-7 of the key (fxa, frame 110 on), held by the 1e-5 tolerance (BEVY_PORT
    // §5.3; M3A_NOTES §8)
    let exact = if scene == "cine-ic-kessa-getsuga" { None } else { Some("--exact") };
    let o = Command::new(env!("CARGO_BIN_EXE_duel-tools")).env_remove("DUEL_DATA_DIR").args(["draw", "--check", &file, "--arrays", ARRAYS]).args(exact).output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    println!("{out}");
    assert!(o.status.success() && ok(&out, scene), "{scene}: {out}{}", String::from_utf8_lossy(&o.stderr));
    assert!(out.contains("; allocs 0 in ") && out.contains("draw_frame allocs 0 in "), "{scene}: allocations in steady state: {out}");
}

const QUIET: [&str; 12] = [
    "quiet-2500", "quiet-2501", "quiet-2502", "quiet-2503", "quiet-2394", "quiet-2395", "quiet-2396", "quiet-2397", "quiet-84000",
    "quiet-84001", "quiet-84004", "quiet-84005",
];

/// The 12 quiet scenes whole (121 keyed frames each): the camera, the stage, the FX and the fighters (bodies, weapons, shadows, the
/// kits' :pose / :draw hooks, KESSA's aura and wisps in 2395, the mirror P2's tint and rim in 2502 / 2503).
#[test]
fn quiet_full_matches() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for s in QUIET {
        check(s);
    }
}

/// Review Focus 2: the slow motion's frames (2513 at frame 30: 0.2 for 3 s, easing back) drawn between sim frames (SLOW-DRAW), every
/// frame 0-239: the fighters' clips one sim frame's share back, the camera on the drawn places.
#[test]
fn slowmo_frames_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    check("slowmo-2513");
}

/// The draw-level FK (M0_NOTES §6): every Kenpachi / Ichigo form on screen, three frames each (the hooks, the grip, the beat, the
/// lift): P2 Kenpachi sealed -> Shikai L2 -> KYORAN -> ZANKAI against Ichigo's Shikai (2505, 2508), P1 Kenpachi's Shikai and
/// Bankai forms (84001, 84004, 84005), Ichigo's Shikai and KESSA (2394, 2395).
#[test]
fn forms_draw_matches() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for s in ["forms-ken-p2", "forms-ken-p1", "forms-ichigo"] {
        check(s);
    }
}

/// Review Focus 4: the 2501 and 2005 battle scenes at 390x844 (a narrow desktop window): the portrait camera and lens, the intro's
/// portrait dolly, the words' portrait lanes.
#[test]
fn portrait_scene_matches() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    check("portrait-2501");
    check("portrait-2005");
}

/// The cinematics, held at their last frames by CINE-AT / ICHIGO-CINE-AT or played through by KEN-CORE-DEBUG (draw-scenes.json): the
/// shots and the cinematic camera, the cards, lenses and dutch rolls, clips, holds, freezes, impact frames and grades, the scripts'
/// VFX, the forms that move the actors (inline, ruling R9).
const CINES: [&str; 20] = [
    "cine-ken-nozarashi", "cine-soul-break", "cine-intro", "cine-ko", "cine-ken-bankai", "cine-84094", "cine-84095", "cine-84096",
    "cine-84097", "cine-84006", "cine-84007", "cine-84008", "cine-ic-kikon", "cine-ic-kessa-kikon", "cine-ic-kessa",
    "cine-ic-kessa-getsuga", "cine-ic-heavy-kikon", "cine-ic-rush-kikon", "cine-ic-chain-kikon", "cine-ic-haste-kikon",
];

/// Every cinematic scene.
#[test]
fn cines_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for s in CINES {
        check(s);
    }
}

/// M4a Task 8: Hisagi's nine cinematics played through by HISAGI-CINE-DEBUG (debug 83965-83998) and 30 frames after each, every 5th
/// frame, every array bit for bit, their sound calls and PCM, 0 allocations: the awakening's coils, gather and body swaps, 刈れ's card
/// and silhouette and its ghosts before HS-ROUND, the core Kikons' coils, lightning and slashes, 降鎖's rope and crack, 鎖雨's sky (and
/// 83995 / 83996's 120 replayed calls filling frame 0's alpha stream), 鉤刈 and 絞首 from the bind; 刈れ again at 390x844 (the portrait
/// framing, the letterbox).
#[test]
fn hisagi_cines_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for s in [
        "cine-hs-awaken", "cine-hs-kare", "cine-hs-kosa", "cine-hs-koshu", "cine-hs-kubikake", "cine-hs-raiden", "cine-hs-kari",
        "cine-hs-kagi-gari", "cine-hs-kusari-ame", "cine-hs-kare-portrait",
    ] {
        check(s);
    }
}

/// M4b Task 7: Yamamoto's eight cinematics whole (cine-ya-*: the awakening, 天地灰尽 from a held AS4, 東 西 南, 不知火 in the Shikai
/// and in 爆炎, 焱熱地獄, 撫斬), the two held (87650 / 87930: 西 at f100, 南 at f240) and probe-ya (87448 / 87449's rows, each look 20
/// times, the cosmetic stream, particles and lights they leave): every keyed frame, every array bit for bit, sound, 0 allocations.
#[test]
fn yamamoto_cines_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for s in [
        "cine-ya-awaken", "cine-ya-tenchi", "cine-ya-higashi", "cine-ya-nishi", "cine-ya-minami", "cine-ya-shiranui", "cine-ya-blaze-shiranui",
        "cine-ya-ennetsu", "cine-ya-nadegiri", "hold-ya-87650", "hold-ya-87930", "probe-ya",
    ] {
        check(s);
    }
}

/// Review Focus 4: a cinematic at 390x844 (84094, the Shikai's pointer-1 Kikon): %PORTRAIT-DOLLY, the close-up rule, %KEEP-SUBJECT.
#[test]
fn cine_portrait_matches() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    check("cine-84094-portrait");
}

/// The two full battles (debug 2005 / 2006, seeded CPU vs CPU drawn from the roster: Ichigo vs Kenpachi, Ichigo vs Ichigo): the intro,
/// every 10th frame of the first 60 s, the looks windows, the hitstop window (2005 frames 422-434, every frame: ruling R2), the slow
/// motions drawn between sim frames (SLOW-DRAW's places feed the camera: M3A_NOTES §8), the mid-match Kikons and the awakening, the
/// feedback, stamps, line cuts, hazard looks, words and world overlays: every look at once.
#[test]
fn battles_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    check("battle-2005");
    check("battle-2006");
}

/// M4b Task 7: Yamamoto's battles whole (YK, KY, HY, YY, YH: his Shikai, 爆炎's heat, the awakening, his Kikon cinematics, the Bankai's
/// looks, Hisagi's awakening on him in 2016 whose frame-0 shot reads the places of START-CINE: `LookEvent::CineAt`), every array bit for
/// bit, 0 allocations. (battle-2001 / -2025, YI / IY, held Ichigo's KESSA C within the tolerance until §886 retired that array: not here.)
#[test]
fn yamamoto_battles_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for s in ["battle-2028", "battle-2047", "battle-2003", "battle-2011", "battle-2016"] {
        check(s);
    }
}

/// The page clock (M3A_NOTES §9, Task 9 fix round 2): the looks gate's cine-ken, cine-ko and cvc-ik scripts as the page runs them (their
/// title frames, the commands' frames), the native image fed the frozen page's whole-ms dt (stubs-draw.c DRAW_DT=page) and the port
/// `flow::PageClock`: ken-nozarashi through its hold, the K.O. stills, a turbo window's impact frame. Every array (the title's frames'
/// menus in hb since M3b Task 5), bit for bit.
#[test]
fn page_dt_scenes_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for s in ["page-nozarashi", "page-ko", "page-turbo-ik"] {
        check(s);
    }
}

/// M3b Task 5: the shell scenes driven by keys (M3B_NOTES §5): the menus (TITLE, MODE, SETTINGS stepped, CONTROLS, SELECT cycling
/// all four cards, VS PLAYER and CPU VS CPU through the pause's TITLE), the pause rows, RESULTS' three outcomes and rows, CONTROLS'
/// rebinding and the fight with K, the saved SETTINGS (both since Task 8: `saved_and_pad_scenes_match`), the focus loss's pause, the sound scene's draw frames: every array, bit for
/// bit, 0 allocations in steady state. Every frame whole: Hisagi's since M4a Task 10, Yamamoto's on the plaza since M4b Task 8 (ruling
/// M3b-R1's mask gone).
#[test]
fn shell_keys_scenes_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for s in ["menus", "pause", "results-0", "results-1", "results-2", "focus", "sound"] {
        check(s);
    }
}

/// M3b Task 9: the portrait probes' lines (debug 2700: FRAME-PROBE-LINE and the boxes line; 2704: the consing line) through insets'
/// whole script equal to the key's insets.log, line for line: the probe's counts every 30th battle frame, the band, the boxes on the
/// camera as it stood, and 2704's 100 portrait-camera / dolly calls moving `*cam-eye*` / `*cam-at*` (its next boxes line). The
/// consing line's bytes are ECL's boxing (312 / 808 B) and the port's 0 (DIVERGENCES §2).
#[test]
fn portrait_probe_lines_match_key() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let out = check_with("insets", &["--log"]);
    let ours: Vec<&str> = out.lines().filter_map(|l| l.split_once(": ").map(|x| x.1).filter(|_| l.starts_with("log "))).collect();
    let probe = |l: &&str| l.starts_with("duel frame") || l.starts_with("portrait consing");
    let key = std::fs::read_to_string(format!("{}/draw/insets.log", oracle())).unwrap();
    let mut want: Vec<String> = key.lines().filter(probe).map(String::from).collect();
    for l in want.iter_mut().filter(|l| l.starts_with("portrait consing")) {
        *l = "portrait consing: 100 x camera 0 B, 100 x dolly 0 B".into();
    }
    let ours: Vec<&str> = ours.into_iter().filter(probe).collect();
    assert_eq!(want.len(), 14, "the key's probe lines");
    assert_eq!(ours, want);
}

/// Runs `draw --check --exact` on SCENE with EXTRA arguments; asserts `draw OK`, 0 allocations a frame, and returns the output.
fn check_with(scene: &str, extra: &[&str]) -> String {
    let file = format!("{}/draw/{scene}.bin", oracle());
    assert!(std::path::Path::new(&file).exists(), "{file}: missing (set ORACLE)");
    let o = Command::new(env!("CARGO_BIN_EXE_duel-tools")).env_remove("DUEL_DATA_DIR").args(["draw", "--check", &file, "--exact"]).args(extra).output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    println!("{out}");
    assert!(o.status.success() && ok(&out, scene), "{scene} {extra:?}: {out}{}", String::from_utf8_lossy(&o.stderr));
    assert!(out.contains("; allocs 0 in ") && out.contains("draw_frame allocs 0 in "), "{scene}: allocations in steady state: {out}");
    out
}

/// The key's human vpad reads of SCENE (`<scene>.vpad`: 24-byte records after the 8-byte header).
fn vpad_key(scene: &str) -> Vec<[u8; 24]> {
    let b = std::fs::read(format!("{}/draw/{scene}.vpad", oracle())).expect("the scene's .vpad");
    b[8..].as_chunks::<24>().0.to_vec()
}

/// Asserts OUT reports every one of SCENE's key vpad reads equal (draw compares each record byte for byte as it is made).
fn all_vpad_equal(scene: &str, out: &str) {
    let n = vpad_key(scene).len();
    assert!(n > 0 && out.contains(&format!("; vpad: {n} reads equal (byte for byte)")), "{scene}: not all {n} vpad reads compared: {out}");
}

/// M3b Task 7: the human vpad per step against the key, byte for byte (frame, `*match-tick*`, side, every button, the stick's bits),
/// rollouts' reads included, through the whole of each touch scene that reaches its fight: touch-hold, rotate, touch-fight (DPR 1 and
/// 2.625: menus by taps, taps, flicks, rests, drags, Hoho, 爆, the pause chip), and the keyboard's reduced; every array, every frame.
/// (insets and touch-menus: `phone_values_scenes_match`.)
#[test]
fn touch_vpad_matches_key() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for scene in ["touch-hold", "rotate", "reduced"] {
        let out = check_with(scene, &[]);
        all_vpad_equal(scene, &out);
    }
    for scene in ["touch-fight", "touch-fight-dpr"] {
        check_with(scene, &[]); // (their taps confirm on SELECT's paper: the fight begins earlier than the key's, DEVLOG §958)
    }
}

/// Review Focus 2: a finger held on the pad (a drag: the stick and Step) through Esc's pause and RESUME, a second finger, a lift, a
/// finger down again and dragged through the K.O. cinematic and the match's end, moved out of the deck and lifted there (touch-hold):
/// every array and every vpad read equal to the key, and the key's (so ours) reads after each lift hold nothing (no stuck direction,
/// Step or SP).
#[test]
fn touch_released_across_pause_and_cine() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let out = check_with("touch-hold", &[]);
    all_vpad_equal("touch-hold", &out);
    let w = |r: &[u8; 24], i: usize| u32::from_le_bytes(r[4 * i..4 * i + 4].try_into().unwrap());
    let recs = vpad_key("touch-hold");
    let held = |r: &[u8; 24]| w(r, 3) != 0 || f32::from_bits(w(r, 4)) != 0.0 || f32::from_bits(w(r, 5)) != 0.0;
    // the drag before the pause holds Step and the stick (the vpad was live), as does the second drag
    assert!(recs.iter().any(|r| (73..90).contains(&w(r, 0)) && held(r)) && recs.iter().any(|r| (223..240).contains(&w(r, 0)) && held(r)));
    // finger 0 lifted at 190: nothing held until it is down again at 210
    let free = |a: u32, b: u32| recs.iter().filter(|r| (a..b).contains(&w(r, 0))).all(|r| !held(r));
    assert!(recs.iter().any(|r| (191..210).contains(&w(r, 0))) && free(191, 210), "a stuck input after the lift at 190");
    // lifted outside the deck at 303 after a flick out of it at 300: no button from the lift on; the flick's direction stays the stick
    // for its FLICK-READS (10) reads, as a buffered Step's (touch.lisp TOUCH-SX), then neutral to the end
    let after = |a: u32| recs.iter().filter(move |r| w(r, 0) >= a);
    assert!(after(303).all(|r| w(r, 3) == 0), "a button held after the lift at 303");
    assert!(after(310).all(|r| !held(r)) && after(310).count() > 50, "a stuck stick after the flick's reads");
}

/// Review Focus 5: one-hand portrait, the view turned to 844x390 at 400 (ROTATE TO PORTRAIT pauses: the deck and its pad gone, the HUD
/// laid out for landscape) and back at 700 (the deck laid out again), Esc resumes: every array and vpad read equal to the key.
#[test]
fn rotate_mid_match_relayouts() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let out = check_with("rotate", &[]);
    all_vpad_equal("rotate", &out);
}

/// The phone's values: reduced motion (code 7) through the title, the intro and a Kikon; the safe-area insets (codes 3-6) through
/// duel-mobile-insets' whole script (the portrait probes 2700-2704, the string test, the cinematics released by 2100 x 2, the K.O.);
/// touch-menus (a coarse pointer) through the looks gate's whole `mobile` scenario (2100, the HUD's states 2440+k, KESSA's clones 74007,
/// the K.O. into RESULTS). Every array, every frame, every vpad read (M3b Task 9).
#[test]
fn phone_values_scenes_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    check_with("reduced", &[]);
    all_vpad_equal("insets", &check_with("insets", &[]));
    check_with("touch-menus", &[]); // (DEVLOG §958, as `touch_vpad_matches_key`'s)
}

/// M4a Task 10 (M3b-R1 lifted for Hisagi; R8): SELECT with P1 Hisagi (debug 2404) confirmed and started into his match, and the touch
/// scripts' own taps on his card (touch-menus-h, touch-fight-h): every array, every frame, every vpad read, his SELECT body unmasked.
#[test]
fn hisagi_select_scenes_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for scene in ["select-2404", "touch-menus-h", "touch-fight-h"] {
        let out = check_with(scene, &[]);
        if scene == "select-2404" {
            all_vpad_equal(scene, &out); // (the touch scripts' taps: DEVLOG §958)
        }
        assert!(!out.contains("masked"), "{scene}: nothing masked: {out}");
    }
}

/// M4b Task 8 (M4b-R1, Review Focus 5): SELECT with P1 Yamamoto (select-ya: 2404, ArrowRight from Hisagi, the Enters: Yamamoto vs
/// Ichigo starts) and `menus` (SELECT cycling past his card, the plaza keeping him after an Esc): every array, every frame, every vpad
/// read, nothing masked (before: select-ya refused at frame 60, `:back` against the key's `:confirm`; `menus` masked 552 records).
#[test]
fn yamamoto_select_scenes_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for scene in ["select-ya", "menus"] {
        let out = check_with(scene, &[]);
        all_vpad_equal(scene, &out);
    }
}

/// M3b Task 8: the saved data and the pad, whole, every array and every human vpad read: `controls` (CONTROLS rebinds P1's ATTACK to K,
/// saved, the fight played with K: the binding in force through the page codes the screens wrote), `settings-saved` (HAND, CAMERA,
/// PERFECT HINT and VOLUME as pwa.js serves them, loaded by ONEHAND-INIT), `pad` (one pad from the start: the menus by its buttons,
/// LM-INPUT-STEP's pad input, the fight by X / A / Y / LT + X and the d-pad, Start's pause). No scene is refused since this task.
#[test]
fn saved_and_pad_scenes_match() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    for scene in ["controls", "settings-saved", "pad"] {
        let out = check_with(scene, &[]);
        all_vpad_equal(scene, &out);
    }
}

/// M4b Task 10: `hint-on` (PERFECT HINT ON from the page, 16=2; VS CPU from the menus, the human P1 standing while the CPU attacks):
/// hud.lisp HUD-HINT's HOHO! at his head whenever a Hoho now would be perfect, whole, every array and every human vpad read (the key
/// draws it from frame 345 on: with the brush text left out the ui array differs there).
#[test]
fn hint_scene_matches() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let out = check_with("hint-on", &[]);
    all_vpad_equal("hint-on", &out);
}

/// M6 final review I1: a RETIRED scene gives up only the arrays its change moved (draw.rs RETIRED, measured one array at a time):
/// battle-2005 still compares the battle HUD (hb, hk) bit for bit, and a cinematic's impact frame (`p`) really moved (`--unretire`).
#[test]
fn retired_scenes_compare_what_still_matches() {
    let Some(_) = duel_sim::oracle_dir() else { return }; // (ORACLE=none: skipped, saying so; no key panics with how to get it: M6-R7)
    let out = check_with("battle-2005", &[]);
    assert!(out.starts_with("draw RETIRED battle-2005 (DEVLOG §886: fu,p,dq,fxa,fxb,ui,ft,rng,sound not compared) "), "{out}");
    assert!(out.contains(" [hb,hk]\n") && out.contains("largest error: hb 0.00e0 ("), "battle-2005: hb / hk not compared: {out}"); // (hk: empty there)
    let file = format!("{}/draw/cine-84006.bin", oracle());
    let o = Command::new(env!("CARGO_BIN_EXE_duel-tools")).env_remove("DUEL_DATA_DIR").args(["draw", "--check", &file, "--exact", "--unretire", "--arrays", "p"]).output().unwrap();
    let un = String::from_utf8_lossy(&o.stdout);
    assert!(!o.status.success() && un.starts_with("draw MISMATCH cine-84006 "), "cine-84006 --unretire p: {un}");
}
