# Lisp host-test checks ported to Rust

Per Lisp test file: its checks (as its own runner counts them), ported, deferred (with the milestone). Each task adds its rows.

| Lisp test | Checks | Ported | Where | Deferred |
|---|---|---|---|---|
| `tests/input-test.lisp` | 33 | 33 | `rs/duel-sim/src/vpad.rs` tests (7 fns); M3b Task 7: the 7 device checks (the device read through bindings, `vpad-read!`, `inputs-down-p`: 5 per-frame checks + the chord + the diagonal stick) in `vpad::tests::device_read_is_injection` (M3B_NOTES §7; this row was left at 26 until M4b's close) | 0 |
| `tests/ecs-test.lisp` | 12 | 12 | `rs/duel-sim/src/ecs.rs` `ecs_test_lisp` (spawn / getters / slot order / remove / destroy / slot reuse with a new generation / NIL handle / clear → top 0); `rs/duel-sim/src/look.rs` `ecs_test_lisp_events` (M3a Task 4: lines 27, 28, 36, 37, the event queue `emit` / `take-events` / `do-events` on `LookQueue`) | 0 |
| `tests/duel-rules/sp.lisp` | 75 | 74 | `rs/duel-sim/tests/sp.rs` (`sp_spending` lines 4-75: 56; `hit_px_sp_scale` lines 81-82: 2; `kit_sp_costs` lines 125, 133, 139-149: 12, the line-125 loop over the Kenpachi / Ichigo / Hisagi kits; M4a Task 3: 114, 116, 119, 122 `sp_table`, the Kenpachi / Ichigo / Hisagi rows of `*sp-table*`) | 1: line 78 not ported (its 0.6d0 row makes HIT-PX a double; the sim's one caller, combat.lisp, passes singles); lines 114, 116, 119, 122's Yamamoto rows and 125 over his kits since M4b Task 2 |
| `tests/duel-rules/triangle.lisp` | 142 | 141 | `rs/duel-sim/tests/triangle.rs` (lines 8-104 but 36: the verdicts, cancels, exchanges, pointers, first-land-p, 71; line 36 `first_window_first`; 107, 108, 109 (its other clauses), 113, 118, 148, 149, 151, 152, 169 `ichigo_core_moves`; 171 `five_j_pointer`; 268, 270-276, 278 `steal`; 282, 283 `ichigo_steal_values`; 137, 138, 140, 142, 144 `charged_sa_string`, Task 8), `rs/duel-sim/tests/kit.rs` (109, 127, 128, 147 `core_segments_routes`; 163, 164, 175, 176 `strings_and_links`; 129, 183 (its list: Ichigo's two forms), 194 (its list: Ichigo's two forms, Kenpachi's base, Hisagi's three), 196 `ichigo_segment_rules`; Task 12: 255 `as_writes_and_no_kikon`, the Kenpachi, Ichigo and Hisagi forms (M4a final review), Yamamoto's since M4b Task 2), `rs/duel-look/tests/art.rs` (M3a Task 2: 120, 121, 122, 124 `triangle_lisp_stance_clips`; 155, 156, 167 `triangle_lisp_mirror_and_kessa_clips`), `rs/duel-sim/tests/hisagi.rs` (M4a Task 3: 202-252 (22), 281 `triangle_core_shikai`) | 1: 269 not ported (`(not (boundp '*steal-fs-max*))`: Knobs has no such field) |
| `tests/duel-rules/core.lisp` | 309 | 303 | `rs/duel-sim/tests/ken.rs` (Task 11: 745 in `ken_lisp_kikon_bankai_forms`), `rs/duel-sim/tests/combat.rs` (Task 10: 293, 295-298 `broken_souls_core_lisp`), `rs/duel-sim/tests/core.rs` (`frames`, `damage`, `kikon_and_time_up`: part 1's 40; `triangle_clash_matrix` 23-34, 39, 50, 55-57, 59-69, 79; `block_whiff_advantage` 106-111, 115, 116, 188, 189; `kikon_konpaku_soul_break` 221, 230-235, 240, 245, 250, 251, 262, 265-271, 275, 278, 281, 290, 319; `gauges` 324-396 (35); `gauges_2` 402-431, 443-460, 464, 469, 473-476 (32); `combo_limits` 479-510, 519 (29); `perfect_hoho_facing` 532-568 (25); `hit_volumes` 584-608 (23); `iframes` 118), `rs/duel-sim/tests/kit.rs` (215 `atk_def_mods`; 53, 71, 86, 137, 179, 183, 187, 259, 260, 435, 440-442, 463, 623, 625, 658 `kenpachi_ichigo_data_rules` (86, 137, 259, 260, 658 over *FORMS*: the Kenpachi, Ichigo and Hisagi forms; Yamamoto's Shikai and 爆炎 since M4b Task 2); 199 `ichigo_segment_rules`; 203 `unscaled_only_hisagi_bankai` (M4a final review); 569, 571 `kit_run`; 631, 634, 651, 665, 666, 668, 743, 749 `kit_sanity`), `rs/duel-look/tests/art.rs` (M3a Task 2: 185, 186, 738 (`*clips-5*` read off core.lisp's own text), 740, 746, 747 `core_lisp_clip_reads`) | 6 (M2 Task 4 ported 307-317, 468, 471, 576 in `rs/duel-sim/tests/cpu.rs` `cpu_helpers_core_lisp`): CPU M2: 466 (AI-GUARD-MULT); not ported: 216, 219 (`*chip-fire*`, `*hellfire-burn*`: retired kits' knobs, not in the data), 648 (every move's well-formedness in the Lisp kit files: the data's shape, owned by duel-data's loader and M0's bit-exact proof), 663 (`*kit-commands*`, a parse-time list: Kit.commands carries it), 751 (MAKE-HITWIN's defaults: a HitWin only comes from the data). Partial: 340's NIL state (a port fighter's state is never NIL) |
| `tests/duel-rules/sim.lisp` | 70 | 69 | `rs/duel-sim/tests/combat.rs` (Task 10: 43, 44, 45, 47 `deal_damage_queues_the_soul_break`: DEAL-DAMAGE's Soul Break queue, DEALT-REAL, SETTLE-KONPAKU's K.O.), `rs/duel-sim/tests/fighter.rs` (28 `no_bind_hooks_outside_hisagi_bankai`; Task 9: 37, 40, 41, 51 `heal_and_no_bind` (BIND-OF, HEAL!, BIND-SNAPSHOT-OF / -GREY-FRAC / -GREY-SOULS, BIND-STEP! / BIND-RESOLVE! unbound); 33 `run_commands_p`; 49, 136 `awaken_command_without_p`; 101, 105, 108, 110, 114, 116 `spend_and_refund_fs` (101-108 since Task 8 ported PAY-GAUGES); 176, 178, 180 `kikon_lock_holds`; 222, 223, 224, 226 `hoho_refused_in_an_exchange` (the exchange set directly: its opening, CORE-NOHIT!'s cancel, is check 221's, Task 10); 276, 293, 295, 297 `act_start_of_states`; Task 8: 182, 184, 186 `kikon_reel_cancel` (CORE-KIKON-CANCEL! runs, sim.lisp stubs it: its log line and the bounce are the check); 210, 211, 212, 221, 230, 234 `cancel_lands_for_both` (CORE-CLASH! / CORE-BOUNCE! run: Hisagi's :clash hook turns his unlock on, nothing unported since M4a Task 3; the bounce shows as both idle); 255-259 `pre_roll_out_of_a_cancel` (a first-frame hook run = `unported` names it); 279, 285, 286, 287, 291 `act_start_of_moves`) ; M4a Task 4: 88-96 (6), 122, 123, 126, 127, 130, 132, 134, 140, 144, 145, 147, 149, 153, 155 `test_binder_kit` (the dummy binder's hooks on a stand-in kit row of the match's table, its state thread-local) | 1: 84 not ported (REGISTER-KIT's roster check: no test kit in the data). No check here walks, steps, runs or Hohos: neutral movement is proved by the trace gate (Task 7's report) |
| `tests/duel-rules/hisagi.lisp` | 214 | 213 | `rs/duel-sim/tests/hisagi.rs` (M4a Task 3, the Shikai's part: 29-211 (60: `shikai_data`, `shikai_routes`, `sickle_state_machine_pure`, `sickle_timer_on_fighters`, `anchor_and_chain`, `windmill_ok_command`, `ender_push`); 229-358 (26, S1 / S2: `s1_bridge_and_charge`, `s1_charge_on_fighters`, `s2_leaps`); 944-963 (6, §24.4: `link_ok_one_leap`); 1035-1089 (18, §29: `kin_unlock`; 1049 and 1051 their HS-CORE-DMG-MULT halves only, the HS-DMG-MULT halves Task 4)) ; M4a Task 4, the Bankai: 384-423 but 400 (10: `bankai_kits`), 430, 434, 442, 450, 468, 781, 805, 859, 860, 906 (10: `bankai_moves`), 485 `bind_even_pure`, 502-559 (20: `bankai_switch_on_stand_ins`), 565-579 (5: `bankai_pointer_and_as`), 588-620 (6: `bankai_dead_zones_and_annulus`), 629-686, 977, 989-997, 1004 (19: `bankai_tip`), 691 (its `fboundp` half aside), 704, 708, 717, 732, 735 (6: `bankai_links_and_volumes`), 968 `bankai_r_cancel`, 1012 `bankai_step_length`, 1099-1107 (4) and 1049 / 1051's HS-DMG-MULT halves `bankai_kin`) ; M4a Task 12b, the looks and the HUD: `rs/duel-look/tests/art.rs` (786, 795, 809, 817, 830 `hisagi_lisp_drawn_reach`; 836, 839, 846, 851, 866, 875, 888, 899, 903, 907, 909 `hisagi_lisp_bind_clips`; 923, 930 `hisagi_lisp_k_string_clips`: hisagi-art.lisp's raw tables off tuning.json, the test's LASH-END ported, the moves FIND-MOVE's), `rs/duel-look/src/hud/hisagi.rs` tests (1007 `hisagi_lisp_bunshin_labels`, 1110 `hisagi_lisp_lhud_tag_kin`) | 1, not ported: 400 (`fboundp` of functions the Lisp removed: nothing to port) |
| `tests/duel-rules/yamamoto.lisp` | 241 | 241 | `rs/duel-sim/tests/yamamoto.rs` (M4b Task 2, the Shikai and 爆炎: 11-103 (43: `shikai_data` 11-70, `shikai_fire` 73-103), 110-289 but 144 (74: `heat_pure` 110-138, `blaze_data` 140-187, `heat_on_fighters` 199-251, `heat_hazards_and_burst` 257-288)) ; M4b Task 3, the Bankai: 299-404 (42: `bankai_data`), 412-466 (22: `bankai_reach_and_garb`), 468-533 (24: `bankai_marks_and_as4`), 554-598 (12: `bankai_tower`), 612-641 and 648-651 (14: `bankai_looks_data`: data only)) ; M4b Task 5, the HUD (`rs/duel-look/src/hud/yama.rs` tests): 144 `label_and_bk_tag_follow_his_state` (YAMA-HUD-LABEL), 536, 538, 540 `yamamoto_lisp_bk_tag_on_yss` (YAMA-BK-TAG's values on his YSS), 604-610 (6: `yamamoto_lisp_lhud_marks`, the Lisp HUD's seals, marks, kinds, tag line) | 0 |
| `tests/duel-rules/sublimation.lisp` | 32 | 31 | `rs/duel-sim/tests/sublimation.rs` (Task 9: 4, 7-14, 17, 18 `sublimation_knobs_and_fill`; 25-30 `aw_full` (AWAKEN-FILL!, AW-FULL-P); 32, 35, 36, 39, 42 `attacking_fraction_boosts`; 45-53 `ichigo_pointers` (45, `:locks` null: structural, duel_data's Core denies unknown keys)) | 1: line 5 not ported (`*DRIVE-SWITCH*` unbound: Knobs has no such field, as triangle 269) |
| `tests/duel-rules/systems.lisp` | 13 | 13 | `rs/duel-sim/tests/core.rs` `systems_lisp` (lines 4-9, 11, 13, 16: the guard lock and BLUE; 53: no live move has :x-axis / :reflectable); `rs/duel-sim/tests/kit.rs` (33 in `kenpachi_ichigo_data_rules`, the Kenpachi, Ichigo and Hisagi forms; 47, 48 `move_active_end_fake_moves`) | 0 |
| `tests/duel-rules/ken.lisp` | 76 | 75 | `rs/duel-sim/tests/ken.rs` (Task 11: 5-36 `ken_lisp_kikon_bankai_forms` (30, 32 over core.lisp's `*forms*`: the Kenpachi, Ichigo and Hisagi kits); 42-86 but 52 `ken_lisp_sealed_form` (81's `:clash-count` half structural: duel_data's Params denies unknown keys); 97-119 `ken_lisp_bankai_kits`; 125, 126, 130, 137-168 `ken_lisp_cadence_and_shikai`), `rs/duel-look/tests/art.rs` (M3a Task 2: 52 `ken_lisp_clip_speeds`) | 1: 122 not ported (HS-BY-DAMAGE with `*ken-hs-dmg*`: a load-time reader already baked into each window's `hs`, which 130 checks) |
| `tests/duel-rules/art.lisp` | 46 | 45 | `rs/duel-look/tests/art.rs` (M3a Task 2, key ease 0 as the host load: 59, 99, 100 `art_lisp_reach_matches_the_art` over *FORMS* (the Kenpachi, Ichigo and Hisagi forms), 84 links (the Kenpachi / Ichigo links' drawn reach, edge and delta equal to a native-image run under *KEY-EASE* 0 at 4 decimals); 413 `art_lisp_j_short_k_long` (Ichigo's two forms and Hisagi's base: Kenpachi's base / Shikai exempt, the four Bankai forms computed, never checked, as the Lisp)); M4b Tasks 5 / 6, Yamamoto's own block (its FK at the key ease 0, each reach row also held to the frozen run's printed art and edge): 144, 145 `art_lisp_yamamoto_bankai_reach` (144 is KNOWN-OFF's branch: the list is empty, as the Lisp's, so it never fires); 164 `_flame_edge`; 187 `_bankai_casts`; 198, 201, 210 `_nsc_cut`; 217 `_head_top`; 225, 232 `_as4_frames_and_links`; 243 `_plants`; 264, 265 `_shikai_blaze_reach` (264 KNOWN-OFF's, empty); 288, 293, 301, 309, 318, 328, 336 `_shikai_casts_and_clips`; 342 `_root_turns` (21); 381-402 (20) `art_lisp_yamamoto_look_constants` (the look constants read from the data against the sim's, the cone's x0.75, the heat tiers, YAMA-SK-MOVES' reaches) | 1: 375 not ported (scans yama-*.lisp's source text for writes of heat, YSS or a hazard's data: no Rust twin, a look takes `&Match` and cannot write them) |
| `tests/duel-rules/fuzzy.lisp` | 18 | 18 | `rs/duel-sim/tests/fuzzy.rs` (M2 Task 4: `memberships_are_trapezoids` 4-7, `inference_averages_by_strength` 9, 10, 24, 25, `difficulty_scales_skill_and_choice` 12-14, `rule_bases_read_as_intended` 16-22) | 0 |
| `tests/duel-rules/xch-ai.lisp` | 58 | 58 | `rs/duel-sim/tests/xch_ai.rs` (M2 Task 4: `which_side_of_a_cancel`, `j_side_answer_and_its_knobs`, `ns_side_sees_his_turn`, `clash_opener_and_window`, `knobs_keep_their_order` (the four units' mix keys read from tables.json `strat_data`: STRAT-UNIT-FIND is Task 5's), `kessa_summons_hit_at`, `ns_side_sa_timing`, `xch_j_weights_scale_the_share`) | 0 |
| `tests/duel-rules/strategy.lisp` | 233 | 229 | `rs/duel-sim/tests/strategy.rs` (M2 Task 5: 7-17 `strat_value_and_out`; 26-36, 257 `layer_arms_seeds_puct_final_prior`; 40-76, 93-98, 105-136, 312-323 `library_tables_as_the_lisp_checks`; 80, 82, 87-90 `library_units_and_tables_well_formed`; 313, 328-334 `compose_reproduces_the_expanded_units`; 140-148 `composite_judgement`; 152-162, 169 `q_selector_judgement`; 263-283 `additive_q_selector`; 177-241 `online_fq_td_and_page`; 246-256 `drive_switch_target_and_dir`; 302-311 `event_arm_window`; 338-368 `sp_cues_and_rb_sp`; 438-475 `sp2_cues_and_rb_sp2`; 400-431 `t0_lookup_rows`; 482-494 `with_units_under_arms`) | 4, not ported: 22, 23 (STRAT-FINGERPRINT / -SIMILARITY: tools only); 290, 291 (read the style files' Lisp text). (297, the chance plists rising EASY <= NORMAL <= HARD, M4a Task 5 over the knobs: `hk_and_own_style_chances_rise`). (91, `*strat-picks*`' size: M2 Task 8, `tests/mcts.rs` `strat_full_step_picks_after_its_rolls`) |
| `tests/duel-rules/mcts.lisp` | 16 | 16 | `rs/duel-sim/tests/mcts.rs` (M2 Task 8: 8-10, 28-51 `light_model_mcts_lisp`; 67, 68, 77 `light_model_duct_and_guard`); M5 Task 3: 11 `cpu::mcts_lite::tests::mc_recs_first_call_wins` (`*mc-recs*` ported as the Lisp's first-call cache, `McRecs`: the record is not a pure function of the move, its class code is the first call's kit's; masher-p1-yk's live row needs it) | 0 (until M5 Task 3: 11, "a pure function of the move", which it is not) |
| `tests/duel-rules/style-knob.lisp` | 38 | 19 | `rs/duel-sim/tests/strategy.rs` (M2 Task 5: 44 over seven style keys, 78-91 `style_knobs_and_exchange_keys`; 96, 111 in `library_units_and_tables_well_formed`; M4a Task 5: 144, 147, 149, 150 `ichigo_rows_against_hisagi`, over the knobs and Hisagi's kit) | 19, not ported: 32-37, 39, 53, 55, 61, 64, 75, 112-115, 124, 127 (scan the style sources, the research arm files or KNOBS.md as text) |
| `tests/cine-test.lisp` | 18 | 18 | `rs/duel-sim/src/cine.rs` `cine_test_lisp` on the INTRO script (lines 37, 40, 45, 48, 49, 65, 67, 71, 74: frame 0 at the start, the begin hook, one step per frame to LEN, end then AFTER, skip on the next step, abort drops AFTER, `skip_cines` ends at once); `rs/duel-sim/tests/ken.rs` `kikon_cines_move_the_actors` (Task 11: 41, 42, an AT fires once on its frame, on KEN-Z-KIKON2-CINE's KE-KK-AT); M3a Task 8: `rs/duel-sim/src/cine.rs` `cine_test_lisp_hold` (47 the actor hook: two actor steps a step, none while held; 56 / 59 the debug hold stops at its frame until released; 76 CINE-HOLD-FRAME is the script's `:hold`), `rs/duel-look/src/cine/mod.rs` `cine_test_lisp_looks` (43, 44 DURING's U in draw mode; 50 CINE-CAM's eye and target) | none |
| `tests/duel-rules/practice.lisp` | 18 | 18 | `rs/duel-sim/tests/practice.rs` (M5 Task 2: 14-16, 20, 21, 23, 27, 28, 33, 35, 36, 39, 40, 44-46, 48 `practice_lisp_refill`; 50 `practice_lisp_labels_and_defaults`, the labels read off tuning.json as the menu shows them) | 0 |
| `tests/duel-rules/masher.lisp` | 19 | 19 | `rs/duel-sim/tests/masher.rs` (M5 Task 3: 5, 7, 9, 10, 12, 15 `masher_lisp_tables`, the tables read off tuning.json; 22, 24, 28-30 `masher_lisp_pick_distribution`; 32-34, 36 `masher_lisp_pick_ends`; 52-55 `masher_lisp_event_clock`, the Lisp test's own LCG) | 0 |
| `tests/duel-control-test.lisp` | 116 | 41 | `rs/duel-sim/tests/practice.rs` (M5 Task 2, lines 267-343: 267, 268, 270, 272-281, 336 `control_lisp_dummy_guard_and_counter`; 290, 292, 310, 311, 314, 317, 319, 321, 323, 325, 326, 328, 329, 331, 332, 334 `control_lisp_dummy_cancel_press`; 300, 301, 304-308 `control_lisp_wave_arrival`; 339, 341-343 `control_lisp_hp_konpaku_rows`) | 75: the rest of the file (the touch deck, the one-hand rules, the bindings, the Konpaku at stake: Task 10's PORTED audit) |

Counting: `grep -c '(check ' tests/duel-rules/<file>.lisp` (a `dolist` / `loop` / multi-line check counts once).
Task 9 (gauges): the gauge checks of sp.lisp (SP-START-P / SP-PAY / SP-SCALE in a burst, SP-SWITCH-OK-P's "was full") and systems.lisp
(BURST-MODE's BLUE out of blockstun, line 16) were already ported (rows above); `tests/sublimation.rs` also holds four checks of
gauges.lisp's writers no trace reaches yet (`white_burst_runs_out`, `blue_and_orange`, `awaken_into_nozarashi`,
`gauge_system_guard_back_evolution`), not Lisp checks.
Task 10 (combat, round, hazards): `tests/combat.rs` also holds checks of writers no trace finishes yet (every kit's hit calls a
kit hook, Tasks 11-12): `sp_atk_hit_pays_a_j`, `gain_gauges_split` (the siphoned split on HIT-GAINS itself: SIPHON-OF is NIL until M4),
`delay_hit_hazard_as_traced` (the DELAY-HIT hazard's B text against cvc-kk-s1 line 45523), `hit_system_lands_a_j1` (HIT-SYSTEM end to
end, Kenpachi's hooks taken out of a data copy); not Lisp checks.
Task 11 (Kenpachi): `tests/ken.rs` also holds checks of his hooks and cinematics on paths the four KK traces do not reach (BANKAI! with
its restore and KEN-BANKAI-CINE, the timed-form burn and end on a data copy with a :duration, KEN-DMG-MULT's clamp, KEN-LV's banker's
rounding, KEN-LINK-OK, KEN-HIT's once-a-combo rule, KEN-AS-PICK's four branches, KEN-BK-COST / -SPECIAL / -TICK, TATE-GOTO's three look
hazards, the cracks, the stance cut, the charge and the flurry, the 狂嵐 / 斬壞 / 鈴 / 斬ってみろよ Kikon cinematics' moves); expected
values read off ken.lisp / gauges.lisp, not Lisp checks.
Task 12 (Ichigo): no core / sim / sp check was left to Task 12 (their rows above are final for M1: what stays deferred is CPU M2, looks
M3, Hisagi / Yamamoto M4, or not ported with its reason). `tests/ichigo.rs` holds checks of his hooks, hazards and cinematics on paths
the eleven Ichigo traces do not reach (JUJISHO's cut, ZANZO's echo, O's charge and burst, KESSA's catch and :ok, 血鎖's reel-in, the
stance's J branch, NUKI-GIRI's dash, KAGE-RENZAN's cut), each expected value taken from the native sim (host ECL on
build/simgate/duel.fas, the same setup, bits printed), and his pure rules (ichigo.lisp 389-405); not Lisp checks. `tests/ken.rs`'s
`apply_hit_armored_and_blocked_as_ecl` pins APPLY-HIT's :armored (KEN-ARMOR) and :blocked results, ECL-verified.
Task 13 (trials, the E actions): no Lisp test covers the debug helpers or the replay's event layer. `debug.rs`'s `lisp_value_parses`,
`set_unknown_field_is_error`, `duel-tools replay.rs`'s `event_log_compared` (a trial's start: an E action's printed lines against its
e lines), and `cl.rs`'s `num_contagion_as_ecl` (Reishi as an integer or a float: DEAL-DAMAGE, HEAL!, BURN, the printed `300.0`, each
value taken from the native image) are not Lisp checks; the three trial traces replay whole.
M2 Task 3 (perception, presses, the brain branches): no Lisp test covers cpu-perceive.lisp. `tests/cpu.rs` (the SNAP ring and its delay,
SNAP-TAKE!'s stale S / ACTIVE-END, the presses, DROP-OLD-JSTARTS, the `P move` / `step` why suffix, %EXPT2 as musl's powf (pinned, and an
`#[ignore]` run over all 2^32 inputs against build/simgate/muslm.so's hash), the CPU read inside BRAIN-SYSTEM, the first perceive, TIME-UP's
tie-only Reishi bail) and `duel-tools replay.rs`'s `c_split_starts_at_the_cpu_read` and `live_first_perceive_matches_the_key` (P1's
ring / head / fresh / jkey / jstarts after step 301 against the key, on the 15 live gate traces) are not Lisp checks.
M2 Task 4 (fuzzy, the core CPU, the exchange CPU): `tests/cpu.rs` also holds checks that are not Lisp checks: `cpu_floor_round_edges`,
`reishi_readers_take_a_float_reishi`, `finish_role_cases`, `mc_plan_apply_picks_and_clears`, `generic_cpu_runs_the_mcts` (Task 8's name),
`expf_equals_musl_on_every_input` (`#[ignore]`); `tests/fuzzy.rs` `rule_bases_match_the_native_image` and `tests/xch_ai.rs`
`weighted_pick_edges` take their values from the native image.
M2 Task 5 (the strategies and their glue): `tests/strategy.rs` also holds checks that are not Lisp checks: `strat_value_first_match_and_nil`
(Review Focus 4), `library_loads_and_lookup_rows`, `fq_checksum_matches_the_key` (the vs-learn trace's logged checksum),
`judgements_match_the_native_dump` (155 judgements of the T0 tables: Q per arm and the pick bit for bit against
`tests/fixtures/strat-judgements.txt`, written by `tests/fixtures/strat-judge-dump.lisp` over the frozen native image); `duel-tools
replay.rs`'s `live_first_step_matches_the_key` (was `live_first_perceive_matches_the_key`: both sides' perception and first judgement
after step 301 against the key's A fields, and the judgement's 28 cues against the dump, on the 15 live gate traces).
M2 Task 8 (the light model, the full-sim MCTS, the strategy rollouts): `tests/mcts.rs` also holds checks that are not Lisp checks:
`cls_codes_and_outcome_rows`, `rollout_leaves_live_state_and_keeps_search` (fulltest.lisp's idea, Review Focus 1),
`jobs_dropped_when_snapshot_not_ok`, `rollout_never_ends_the_match` (Review Focus 2), `stand_in_brain_for_human` (3), `plan_score_rounding`
(5), `crn_seed_values`, `strat_full_step_picks_after_its_rolls`, `duct_search_matches_the_lisp` (HARD's search against the native
image), `hard_defers_on_a_thin_margin` (`*mc-sure*`); `src/ichigo/hooks.rs` `tsuki_dash_brain_aims_at_him`; `duel-tools
replay.rs` `live_ki_s1_replays_whole` (was `live_ki_s1_reaches_the_mcts`), `cut_rollout_fails_the_run`, `live_allocs`.
M2 Task 9 (the online learner, the human side): no Lisp test covers fq-online.lisp's glue (strategy.lisp's fq checks, its pure part, were
all ported by Task 5). `tests/fq.rs` `page_roundtrip`, `cvc_never_learns`, `a_line_prints_the_copy_and_the_record`; `tests/mcts.rs`
`vs_device_writes_in_rollouts` (ledger T8), `brain_reset_is_make_brain`; `duel-tools replay.rs` `vs_traces_replay_whole` (vs-cpu and
vs-learn whole, the page against the trace's `R page-set` lines) are not Lisp checks.
M2 Task 10 (closing): `src/components.rs` `few_list_ops` (the fixed-capacity list behind HitWin / Icc), `duel-tools cvc.rs`
`cvc_equals_the_tag` (G2's three matches against `build/oracle/cvc-tag.txt`), `replay.rs` `live_allocs` (now all 15 cvc traces, 0 each),
`live_flags_parse`'s strict-argument cases are not Lisp checks.

M4a Task 3 (Hisagi's Shikai): hisagi.lisp's row is new (+214 checks, 110 ported); triangle +23, sp +4. `tests/hisagi.rs` also holds
`zanden_on_fighters` (HS-ZAN-TICK / HS-CORE-DMG-BASE's log lines on fighters), `hss_survives_a_rollout` (Review Focus 2),
`reset_and_hash`, `core_start_keys`, and `tests/fighter.rs` `cancel_lands_for_both` asserts his :clash's unlock: not Lisp checks.

M4a Task 4 (Hisagi's Bankai): hisagi.lisp 110 → 193 ported, sim.lisp 48 → 69 (the binder kit). Not Lisp checks: `tests/hisagi.rs`
`form_change_clears_the_chain` (Review Focus 1: every HSS slot and HS-HASH's string after six form changes, against the frozen image's
lines, `tests/fixtures/hisagi-oracle.lisp`), `kubikake_cine_step_events` (the one unplayed cinematic's step events against the same fixture),
`bankai_cinematics`, `bankai_debug_scenes`; `duel-tools replay.rs` `hisagi_bench_allocs`.

M4b Task 2 (Yamamoto's Shikai, heat and 爆炎): yamamoto.lisp's row is new (+241 checks, 117 ported). Also over his forms, data only:
sp.lisp 114 / 116 / 119 / 122's Yamamoto rows of `*sp-table*` (his Shikai and Bankai) and line 125's loop over those two kits
(`tests/sp.rs`); core.lisp 86 / 137 (and 259 / 260 / 658, his kit exempt from the :kikon move as Kenpachi's: he has no O rush) over his
Shikai and 爆炎 in `kenpachi_ichigo_data_rules`' `live` (the frozen `*FORMS*` never listed him: these checks never ran on him in the
Lisp); triangle.lisp 255 over his kits (his Bankai exempt, as the Lisp) in `as_writes_and_no_kikon`. Not Lisp checks: `tests/yamamoto.rs`
`yss_survives_a_rollout` (Review Focus 2) and `find_move_his_names` (FIND-MOVE of the 7 names with a `var/` copy, against the frozen
image's answer; YA-REACH-COPY's levels).

M4b Task 3 (Yamamoto's Bankai): yamamoto.lisp 117 → 231 ported (114 of 290-652; the other 9 and 144 Task 5's). Not Lisp checks:
`tests/yamamoto.rs` `form_change_keeps_the_lisp_state` (Review Focus 1: five of Task 1's draw scenes, forms-yamamoto, quiet-87600, hud-ya,
segs-ya-bankai and cine-ya-tenchi, stepped headless with the same commands, their probe lines and combat log equal to the key's `.log`,
153 lines); `duel-tools replay.rs` `yamamoto_bench_allocs` over the whole match (it stopped at the awakening before).

M4b Task 4 (the CPU on Yamamoto): no Lisp check was deferred to it. strategy.lisp, style-knob.lisp, mcts.lisp, xch-ai.lisp and
fuzzy.lisp name no Yamamoto row (no strategy table, style or style knob names him: `strat_lookup` has no row with him on either side), so
their rows above are unchanged. Not Lisp checks: `duel-tools replay.rs` `live_first_step_matches_the_key` gains cvc-yk-s1, cvc-ky-s1 and
cvc-yy-s1 (every `p*.brain-*` field of step 301), `live_allocs_yamamoto` (the 28 cvc rows, both CPUs on), `live_hard_paths_yamamoto`
(the 11 HARD / EASY / vs rows' plans, deferrals and jobs counted in the live Rust run, equal to M4B_NOTES §1.5).

M4b Task 11 (the close): no "owed by" entry is left. yamamoto.lisp 231 → 241 (Task 5's ten HUD checks were ported in its lane and
are now in the row); art.lisp 4 → 45 (Yamamoto's block, ported by Task 5 (the reach and planted rows) and Task 6 (the flame edge, casts,
NSc's cut, head top, clip frames, links, root turns, constants)), 375 the one left with its reason. The doc comments of three art.rs tests
quote stale art.lisp line ranges (122-145, 270-292, 255-266 for the frozen file's 108-145, 244-265, 233-243): the lines above are the
frozen file's. input-test.lisp's row said 26 of 33 (its 7 device checks "M3"): M3b Task 7 ported them (`device_read_is_injection`), now
33 of 33.

M4a Task 12b (Hisagi's looks and HUD): hisagi.lisp 193 → 213 ported (the 18 look checks 786-930 and the HUD's 1007, 1110), 400 the one
left. The look checks read his tables as the Lisp does, with no FK (the drawn end is the let-outs', chain strikes' and lashes' farthest;
the FK reach is art.lisp's). The only non-test change: draw/ichigo.rs `BUNSHIN` made `pub(crate)` for line 1007.

M3a Task 2 (clip sampling, rig FK): `rs/duel-look/tests/fk.rs` `fk_matches_key` (every clip of `$ORACLE/fk` against the port, no
Lisp check), `sample_key_ease_modes`, `anim_crossfade_blends` are not Lisp checks; art.lisp's row is new (+46 checks, 4 ported).

M3a Task 4 (the look queue): ecs-test's 4 event-queue checks ported (`look.rs` `ecs_test_lisp_events`; the row 8 → 12 of 12), so +4 ported
on the totals below. The other new tests are not Lisp checks: `look.rs` `take_events_keeps_calls`; `tests/look.rs`
`queue_order_matches_sites`, `rollout_pushes_nothing`; `rs/duel-look/tests/scene.rs` `rollout_leaves_scene_and_cosrng`,
`frame_rate_120_and_30`; `duel-look` `rng::tests::rng_float_from_boot`; `duel-tools` `look_queue_no_alloc`.

**Totals at M2's end** (15 Lisp test files): **1,143 checks, 1,022 ported, 121 deferred or not ported**, each with its reason in its row.
M1's ten files are 780 / 688 (674 at M1's end, plus core.lisp's CPU checks M2 Task 4 ported: 307-317, 468, 471, 576); M2's five add 363 /
334 (fuzzy 18 / 18, xch-ai 58 / 58, strategy 233 / 228, mcts 16 / 15, style-knob 38 / 15). Deferred by milestone: M3 (input-test's 7 device checks, the looks' clip / pose /
DURING checks, the event queue), M4 (Hisagi / Yamamoto: triangle 202-252 / 281, sim.lisp's binder kit, sp.lisp's `*sp-table*` rows, core
203, style-knob 144-150); the rest not ported, each with its reason (tools-only or source-text checks, retired kits' knobs).

**Totals at M4b's end** (18 Lisp test files): **1,644 checks, 1,607 ported, 37 deferred or not ported**, each with its reason in its row.

M5 Task 2 (PRACTICE's sim) adds two files' rows: practice.lisp 18 / 18 and duel-control-test.lisp 116 / 41 (its dummy part, lines 267-343;
the survey's "266-342" was off by one: 267-343 holds the 41 checks). The other new tests in `tests/practice.rs` are not Lisp checks:
`debug_scene_2803`, `debug_scene_on_the_title`, `practice_opts_outlive_a_rollout`, `practice_ko_resets`, `option_labels`,
`practice_step_allocates_nothing`.

M5 Task 3 (the masher) adds masher.lisp 19 / 19 and ports mcts.lisp's line 11 (16 / 16). The other new tests in `tests/masher.rs` are not Lisp checks: `masher_seats`
(81030-81033 and START-MATCH's MASHER-APPLY!), `masher_plays`, `masher_step_allocates_nothing`.
