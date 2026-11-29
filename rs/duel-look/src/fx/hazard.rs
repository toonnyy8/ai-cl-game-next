//! port: duel/lisp/hazards.lisp HAZARD-DRAW — every hazard's look this frame, at its drawn place (SLOW-DRAW's overlay): a :line's
//! ground cut (vfx.lisp VFX-LINE-CUT, %CRACK), Yamamoto's fire (draw/yama/), Kenpachi's look hazards (ken-art.lisp KEN-CHIGIRI-LOOK,
//! KEN-TATEGOTO-LOOK, KEN-TATEGOTO-WAVE), Ichigo's (ichigo-look.lisp VFX-IC-CRESCENT, the Getsuga / JUJI waves, the form / KX / burst /
//! zanzo / RENZAN looks). The clones' and echoes' posed bodies (ICHIGO-CLONE-LOOK, -ECHO-LOOK: IC-GHOST) and the parry's chains
//! (ICHIGO-FLARE-LOOK: IC-JOINT) are draw/ichigo.rs's (they draw bodies and read the fighters' posed joints).
use super::shapes::*;
use super::vfx::{n_of, t_blob};
use super::{Ctx, Mode, P_T_SHARD};
use duel_sim::components::{Hazard, HazardKind, HzData};
use duel_sim::math::{f_abs, f_cos, f_hypot, f_sin, fwd_x, fwd_z};
use duel_sim::state::Match;

/// Kenpachi's look knobs (ken-art.lisp, from tuning.json).
#[derive(Clone, Copy, Debug)]
pub struct KenKnobs {
    pub chigiri_cuts: i64,
    pub chigiri_burst: i64,
    pub chigiri_quake: i64,
    pub tategoto_cut: i64,
    pub tategoto_wave_len: f32,
}

impl KenKnobs {
    pub fn new(d: &duel_data::Data) -> KenKnobs {
        let i = |k: &str| d.tuning[k].as_i64().unwrap_or_else(|| panic!("tuning {k}"));
        KenKnobs {
            chigiri_cuts: i("*CHIGIRI-CUTS*"),
            chigiri_burst: i("*CHIGIRI-BURST*"),
            chigiri_quake: i("*CHIGIRI-QUAKE*"),
            tategoto_cut: i("*TATEGOTO-CUT*"),
            tategoto_wave_len: d.tuning["*TATEGOTO-WAVE-LEN*"].as_f64().expect("tuning *TATEGOTO-WAVE-LEN*") as f32,
        }
    }
}

/// port: hazards.lisp HAZARD-DRAW (RDT the frame's effect seconds); AT the drawn place of a hazard (SLOW-DRAW's, else its own).
pub fn hazard_draw(c: &mut Ctx, m: &Match, kn: &KenKnobs, at: impl Fn(duel_sim::ecs::Entity) -> Option<[f32; 4]>, bodies: &mut crate::draw::ichigo::HzBodies,
                   rdt: f32) -> Option<&'static str> {
    let mut un = None;
    for s in 0..m.ents.top {
        let Some(e) = m.ents.at(s) else { continue };
        let Some(h) = m.hazard.get(e) else { continue };
        let mut hz: Hazard = *h;
        if let Some(a) = at(e) {
            (hz.x, hz.y, hz.z, hz.yaw) = (a[0], a[1], a[2], a[3]);
        }
        // (a keyword look is ":METEOR"-like, a draw function its name)
        let look = hz.look.map(|l| l.0);
        let kw = look.and_then(|l| l.strip_prefix(':'));
        match look {
            Some(l) if kw.is_none() && l.eq_ignore_ascii_case("KEN-CHIGIRI-LOOK") => chigiri_look(c, kn, &hz),
            Some(l) if kw.is_none() && l.eq_ignore_ascii_case("KEN-TATEGOTO-LOOK") => tategoto_look(c, kn, &hz),
            Some(l) if kw.is_none() && l.eq_ignore_ascii_case("KEN-TATEGOTO-WAVE") => tategoto_wave_at(c, hz.x, hz.z, hz.yaw, hz.age, kn.tategoto_wave_len),
            Some(l) if kw.is_none() => {
                let pos = |e: duel_sim::ecs::Entity| at(e).map_or_else(|| duel_sim::fighter::pos_of(m, e), |a| [a[0], a[1], a[2]]);
                let owner = (m.ents.alive(hz.owner) && m.fighter.get(hz.owner).is_some()).then_some(hz.owner);
                let kessa = owner.is_some_and(|o| duel_sim::fighter::kit_of(m, o).form == "kessa");
                // (the name's case as the data spells it, compared without allocating)
                const LOOKS: [&str; 10] = [
                    "ICHIGO-GETSUGA-LOOK", "ICHIGO-JUJI-LOOK", "ICHIGO-FORM-LOOK", "ICHIGO-KX-LOOK", "ICHIGO-BURST-LOOK", "ICHIGO-ZANZO-LOOK", "ICHIGO-RENZAN-LOOK",
                    "ICHIGO-CLONE-LOOK", "ICHIGO-ECHO-LOOK", "ICHIGO-FLARE-LOOK",
                ];
                match LOOKS.iter().copied().find(|n| n.eq_ignore_ascii_case(l)).unwrap_or("") {
                    "ICHIGO-GETSUGA-LOOK" => {
                        if hz.delay <= 0 {
                            vfx_ic_crescent(c, hz.x, 1.2, hz.z, hz.yaw, 2.0 * hz.size, ic_wave_k(&hz), 0.9, 3);
                        }
                    }
                    "ICHIGO-JUJI-LOOK" => {
                        if hz.delay <= 0 {
                            let (k, w) = (ic_wave_k(&hz), 2.0 * hz.size);
                            if kessa {
                                vfx_ic_crescent(c, hz.x, 1.4, hz.z, hz.yaw, 0.9 * w, k, 1.0, 4);
                            } else {
                                vfx_ic_crescent(c, hz.x, 1.1, hz.z, hz.yaw, w, k, 0.8, 3);
                                vfx_ic_crescent(c, hz.x, 1.1, hz.z, hz.yaw, w, k, -0.8, 3);
                            }
                        }
                    }
                    "ICHIGO-FORM-LOOK" => {
                        let w = hz.size * duel_sim::cl::min_f32(1.0, hz.age as f32 / 4.0);
                        vfx_ic_crescent(c, hz.x, 1.2, hz.z, hz.yaw, w, 0.9, 0.8, if kessa { 4 } else { 3 });
                    }
                    "ICHIGO-KX-LOOK" => {
                        let (k, w) = (duel_sim::cl::max_f32(0.02, 0.95 - 0.05 * hz.age as f32), 2.0 * hz.size);
                        vfx_ic_crescent(c, hz.x, 1.3, hz.z, hz.yaw, w, k, 0.9, 4);
                        vfx_ic_crescent(c, hz.x, 1.3, hz.z, hz.yaw, w, k, -0.9, 4);
                    }
                    "ICHIGO-BURST-LOOK" => burst_look(c, &hz),
                    "ICHIGO-ZANZO-LOOK" => {
                        if let Some(o) = owner {
                            zanzo_look(c, &hz, pos(o), rdt);
                        }
                    }
                    "ICHIGO-RENZAN-LOOK" => renzan_look(c, &hz, owner.map(pos)),
                    "ICHIGO-CLONE-LOOK" => match hz.data {
                        HzData::Icc(i) => crate::draw::ichigo::clone_look(c, bodies, m, &hz, i),
                        _ => un = un.or(Some("a clone look without its clone")),
                    },
                    "ICHIGO-ECHO-LOOK" => match hz.data {
                        HzData::Ice { mv, sf, end } => crate::draw::ichigo::echo_look(c, bodies, m, &hz, mv, sf, end),
                        _ => un = un.or(Some("an echo look without its echo")),
                    },
                    "ICHIGO-FLARE-LOOK" => crate::draw::ichigo::flare_look(c, bodies, m, &hz, pos(hz.owner)),
                    _ => {
                        if !crate::draw::yama::hz_look(c, bodies.fl, m, &hz, l, &pos, rdt) {
                            un = un.or(Some("an unknown hazard look"));
                        }
                    }
                }
            }
            _ => {
                if hz.delay <= 0 && hz.kind == Some(HazardKind::Line) {
                    let (x, z, age, life) = (hz.x, hz.z, hz.age as f32 / 60.0, hz.life as f32 / 60.0);
                    let (l, yaw) = (hz.size, hz.yaw);
                    const KINDS: [&str; 6] = ["meteor", "enjo", "kyoku", "south", "kyokko", "crack"];
                    let kind = KINDS.iter().copied().find(|n| kw.is_some_and(|k| k.eq_ignore_ascii_case(n))).unwrap_or("crack");
                    un = un.or(vfx_line_cut(c, x, z, x + l * fwd_x(yaw), z + l * fwd_z(yaw), age, life, kind, rdt));
                }
            }
        }
    }
    un
}

/// port: vfx.lisp %CRACK — a jagged ground cut of toon strips: a DUST gash of half-width W and a REIATSU core (presences KG / KC).
#[allow(clippy::too_many_arguments)]
fn crack(c: &mut Ctx, x0: f32, z0: f32, x1: f32, z1: f32, w: f32, kg: f32, kc: f32, seed: f32) {
    let (dx, dz) = (x1 - x0, z1 - z0);
    let l = f_hypot(dx, dz);
    let n = (duel_sim::cl::floor_f32(1.5 * l) as i32).max(2);
    let (px, pz) = (-dz / duel_sim::math::f_max(l, 1e-4), dx / duel_sim::math::f_max(l, 1e-4));
    let (mut ox, mut oz, mut oh) = (x0, z0, 1.0f32);
    let (pg, pc) = (toon_a(PAL_DUST, kg), toon_a(PAL_REIATSU, kc));
    if kg <= 0.02 {
        return;
    }
    for i in 0..n {
        let u = (i + 1) as f32 / n as f32;
        let jag = if i == n - 1 { 0.0 } else { 0.35 * (hash01(i as f32, seed) - 0.5) };
        let (nx, nz, nh) = (x0 + u * dx + jag * px, z0 + u * dz + jag * pz, 1.0 - 0.8 * u);
        let ww = w * (0.35 + 0.65 * (1.0 - f_abs(2.0 * u - 1.0)));
        ground_seg(c, ox, oz, nx, nz, 0.03, ww, oh, nh, seed, 0.3, pg);
        if kc > 0.02 {
            ground_seg(c, ox, oz, nx, nz, 0.037, 0.28 * ww, oh, nh, seed + 3.0, 0.15, pc);
        }
        (ox, oz, oh) = (nx, nz, nh);
    }
}

/// port: vfx.lisp VFX-LINE-CUT (:meteor: the split, the heave, the light sheet, rocks and dust; :enjo / :kyoku / :south / :kyokko:
/// Yamamoto's old lane of fire walls, heat sheet, ring crack and ray (only debug 2328's consing rows draw them: unkeyed); :crack /
/// anything else: Buttagiru's crack). DT feeds the particles.
#[allow(clippy::too_many_arguments, clippy::approx_constant)]
pub fn vfx_line_cut(c: &mut Ctx, x0: f32, z0: f32, x1: f32, z1: f32, age: f32, life: f32, kind: &str, dt: f32) -> Option<&'static str> {
    let (dx, dz) = (x1 - x0, z1 - z0);
    let l = duel_sim::math::f_max(1e-3, f_hypot(dx, dz));
    let (px, pz) = (-dz / l, dx / l);
    let v = f_clamp(age / duel_sim::math::f_max(life, 0.01), 0.0, 1.0);
    let (fade, seed) = (1.0 - v * v, x0 + 3.0 * z0);
    match kind {
        "meteor" => {
            let open = f_clamp(age / 0.12, 0.0, 1.0);
            let glow = f_clamp(1.0 - age / (0.6 * life), 0.0, 1.0);
            let inn = f_clamp(age / 0.03, 0.0, 1.0);
            let (sa, dr) = (sage(c.clock, age, 2.0), drawing_no(c.clock, 12.0));
            let wave = inn * f_clamp(1.0 - age / 0.6, 0.0, 1.0);
            let off = 0.4 + 9.0 * duel_sim::math::f_sqrt(sage(c.clock, age, 3.0));
            crack(c, x0, z0, x0 + open * dx, z0 + open * dz, 0.42, inn * 0.98 * fade, inn * glow, seed);
            if wave > 0.05 {
                let pk = toon_a(PAL_DUST, wave);
                ground_seg(c, x0 + off * px, z0 + off * pz, x1 + off * px, z1 + off * pz, 0.04, 0.22, 1.0, 0.2, seed + 7.0, 0.35, pk);
                ground_seg(c, x0 - off * px, z0 - off * pz, x1 - off * px, z1 - off * pz, 0.04, 0.22, 1.0, 0.2, seed + 8.0, 0.35, pk);
            }
            if inn > 0.0 && sa < 0.25 {
                for k in 0..5 {
                    let u = 0.25 * k as f32;
                    let sd = -2.0 - k as f32 - 5.0 * dr;
                    let pk = toon_a(PAL_HIT, 0.98 - 3.0 * sa);
                    let w0 = duel_sim::cl::min_f32(0.35, 0.05 * l);
                    toon_ribbon(c, [x0 + u * dx, 0.0, z0 + u * dz], [0.0, 5.0, 0.0], w0, 0.03, &Toon { wob: 0.15, ph: dr, segs: 2, ..Toon::new(sd, pk) });
                }
            }
            if age < 0.2 {
                let n = n_of(&mut c.em(), 40.0, dt);
                for _ in 0..n {
                    let (u, sd, sp) = (c.rnd(), if c.rnd() < 0.5 { -1.0 } else { 1.0 }, c.rr(3.0, 6.0));
                    let vy = c.rr(2.0, 5.0);
                    let lf = c.rr(0.6, 0.9);
                    let s = c.rr(0.1, 0.2);
                    c.fx.emit_a(P_T_SHARD, x0 + u * dx, 0.2, z0 + u * dz, sd * sp * px, vy, sd * sp * pz, lf, s, 9.0, 0.05, 0.0, 0.0, PAL_DUST);
                }
                let n = n_of(&mut c.em(), 50.0, dt);
                for _ in 0..n {
                    let (u, sd, sp) = (c.rnd(), if c.rnd() < 0.5 { -1.0 } else { 1.0 }, c.rr(1.5, 3.0));
                    let vy = c.rr(0.3, 1.0);
                    let lf = c.rr(0.6, 1.0);
                    let s = c.rr(0.25, 0.4);
                    t_blob(&mut c.em(), x0 + u * dx, 0.2, z0 + u * dz, sd * sp * px, vy, sd * sp * pz, lf, s, -0.2, 0.25, PAL_DUST);
                }
            }
            None
        }
        "enjo" => {
            let (sa, sd) = (sage(c.clock, age, 2.0), 0.0);
            let (ux, uz) = (dx / l, dz / l);
            let k = if sa < life - 0.25 { 0.98 } else { duel_sim::math::f_max(0.0, 0.98 * ((life - sa) / 0.25)) };
            let e = c.cam.eye;
            let (vx, vz) = (0.5 * (x0 + x1) - e[0], 0.5 * (z0 + z1) - e[2]);
            let vl = duel_sim::math::f_max(0.01, f_hypot(vx, vz));
            let (ox, oz) = (0.3 * (vx / vl), 0.3 * (vz / vl));
            ground_seg(c, x0 + ux, z0 + uz, x1, z1, 0.03, 0.12, 1.0, 0.3, 40.0 + sd, 0.3, toon_a(PAL_FIRE, k * f_clamp(8.0 * sa, 0.0, 0.98)));
            let (mut xs, mut zs) = ([0.0f32; 9], [0.0f32; 9]);
            for i in 0..4 {
                let fi = i as f32;
                let rise = f_clamp((sa - 0.0667 * fi) / 0.07, 0.0, 1.0);
                let hgt = 2.4 * rise;
                let a0 = 1.0 + 2.0 * fi;
                if rise > 0.0 {
                    for j in 0..5 {
                        let u = a0 + 0.5 * j as f32;
                        (xs[j], zs[j]) = (x0 + u * ux + ox, z0 + u * uz + oz);
                    }
                    fx_wall(c, &xs, &zs, 5, 1.2 * hgt, 5, 0.25, 20.0 + sd + fi, PAL_EMBER, k);
                    for j in 0..5 {
                        (xs[j], zs[j]) = (xs[j] - ox, zs[j] - oz);
                    }
                    fx_wall(c, &xs, &zs, 5, hgt, 5, 0.2, 3.0 + sd + fi, PAL_FIRE, k);
                }
            }
            if k > 0.3 {
                let c = &mut c.em();
                let n = n_of(c, 16.0, dt);
                for _ in 0..n {
                    let u = c.rr(1.0, 9.0);
                    let py = c.rr(1.0, 2.0);
                    let (vx, vy, vz) = (c.rr(-1.0, 1.0), c.rr(0.5, 1.5), c.rr(-1.0, 1.0));
                    let lf = c.rr(0.25, 0.4);
                    let s = c.rr(0.08, 0.14);
                    t_blob(c, x0 + u * ux, py, z0 + u * uz, vx, vy, vz, lf, s, -1.0, 0.3, PAL_FIRE);
                }
            }
            c.light(0.5 * (x0 + x1), 1.2, 0.5 * (z0 + z1), 1.0, 0.45, 0.12, 7.0, 2.5 * k, 7);
            None
        }
        "kyoku" => {
            let sa = sage(c.clock, age, 2.0);
            let run = f_clamp(sa / 0.25, 0.0, 1.0);
            let yaw = crate::fx::stamps::f_atan2(-dx, -dz);
            let k = f_clamp(0.98 - 2.8 * duel_sim::math::f_max(0.0, sa - 0.25), 0.0, 0.98);
            let (sd, r1, half) = (0.0, 9.0 * run, 0.2182);
            if k > 0.02 {
                ground_seg(c, x0 + 0.5 * px, z0 + 0.5 * pz, x0 + 0.5 * px + 2.4 * (dx / l), z0 + 0.5 * pz + 2.4 * (dz / l), 0.03, 0.16, 1.0, 0.3, seed + 2.0, 0.25, toon_a(PAL_INK, k));
                if r1 > 0.6 {
                    sector_verts(c, Mode::Toon, 8, x0, 0.01, z0, 0.5, r1, yaw, half, [0.8, 61.0 + sd, 0.25, toon_a(PAL_EMBER, 0.9 * k)]);
                    sector_verts(c, Mode::Toon, 6, x0, 0.03, z0, 0.55, 0.95 * r1, yaw, 0.7 * half, [1.0, 62.0 + sd, 0.1, toon_a(PAL_HIT, k)]);
                }
            }
            if sa > 0.25 && k > 0.3 {
                let c = &mut c.em();
                let n = n_of(c, 18.0, dt);
                for _ in 0..n {
                    let u = c.rr(0.1, 1.0);
                    let w = 2.0 * u * c.rr(-1.0, 1.0);
                    let vy = c.rr(0.5, 1.1);
                    let lf = c.rr(0.8, 1.3);
                    let s = c.rr(0.05, 0.1);
                    t_blob(c, x0 + 9.0 * u * (dx / l) + w * px, 0.1, z0 + 9.0 * u * (dz / l) + w * pz, 0.0, vy, 0.0, lf, s, -0.2, 0.25, PAL_ASH);
                }
            }
            c.light(x0 + 0.5 * r1 * (dx / l), 0.6, z0 + 0.5 * r1 * (dz / l), 1.0, 0.5, 0.2, 6.0, 2.0 * k, 7);
            None
        }
        "south" => {
            let (sa, dr, tell, sd) = (sage(c.clock, age, 2.0), drawing_no(c.clock, 12.0), age < 0.28, 0.0);
            let k = f_clamp(0.98 * fade, 0.0, 0.98);
            let pulse = if (duel_sim::cl::floor_f32(dr) as i32) % 2 == 0 { 0.98 } else { 0.55 };
            tring(c, x0, 0.0, z0, l, 0.11, PAL_INK, k, seed + 1.0, 32);
            tring(c, x0, 0.005, z0, 0.93 * l, 0.04, PAL_EMBER, k * if tell { pulse } else { 0.4 }, seed + sd, 32);
            for i in 0..5 {
                let fi = i as f32;
                let a = 1.2566 * fi + hash01(fi, seed);
                let (cs, sn) = (f_cos(a), f_sin(a));
                let r2 = l * (1.3 + 0.6 * hash01(fi, 3.1));
                ground_seg(c, x0 + 0.4 * l * cs, z0 + 0.4 * l * sn, x0 + 0.4 * l * cs + r2 * cs, z0 + 0.4 * l * sn + r2 * sn, 0.03, 0.05, 1.0, 0.3, seed + fi, 0.2, toon_a(PAL_INK, k));
            }
            if tell && sa < 0.2 {
                let c = &mut c.em();
                let n = n_of(c, 30.0, dt);
                for _ in 0..n {
                    let a = c.rr(0.0, 6.2832);
                    let vy = c.rr(0.5, 1.5);
                    let lf = c.rr(0.5, 0.8);
                    let s = c.rr(0.15, 0.25);
                    t_blob(c, x0 + l * f_cos(a), 0.1, z0 + l * f_sin(a), 0.8 * f_cos(a), vy, 0.8 * f_sin(a), lf, s, -0.2, 0.25, PAL_DUST);
                }
            }
            c.light(x0, 0.3, z0, 1.0, 0.4, 0.12, 4.0, 1.5 * k * if tell { pulse } else { 0.3 }, 6);
            None
        }
        "kyokko" => {
            let k = f_clamp(0.98 * (1.0 - v * v * v), 0.0, 0.98);
            let (sd, y, mx, mz) = (0.0, 1.1, 0.5 * (x0 + x1), 0.5 * (z0 + z1));
            if k > 0.02 {
                fx_crescent(c, [x0, y, z0], [x1, y, z1], [mx, y + 0.02, mz], 0.1, false, 0.06, 30.0 + sd, PAL_EMBER, k, 0.2);
                fx_crescent(c, [x0, y, z0], [x1, y, z1], [mx, y + 0.02, mz], 0.035, false, 0.03, 35.0 + sd, PAL_HIT, k, 0.24);
                fx_disc(c, x1, y, z1, 0.3, 0.1, 40.0 + sd, PAL_INK, k, 0.1);
                fx_disc(c, x1, y, z1, 0.22, 0.1, 41.0 + sd, PAL_EMBER, k, 0.14);
                c.light(x1, y, z1, 1.0, 0.6, 0.3, 4.0, 2.0 * k, 7);
            }
            None
        }
        _ => {
            let open = f_clamp(age / 0.08, 0.0, 1.0);
            let glow = f_clamp(1.0 - age / (0.5 * life), 0.0, 1.0);
            crack(c, x0, z0, x0 + open * dx, z0 + open * dz, 0.2, 0.98 * fade, glow, seed);
            if age < 0.2 {
                let n = n_of(&mut c.em(), 20.0, dt);
                for _ in 0..n {
                    let (u, sd) = (c.rnd(), if c.rnd() < 0.5 { -1.0 } else { 1.0 });
                    let vy = c.rr(2.0, 4.0);
                    let lf = c.rr(0.5, 0.8);
                    let s = c.rr(0.08, 0.14);
                    c.fx.emit_a(P_T_SHARD, x0 + u * dx, 0.15, z0 + u * dz, sd * 2.5 * px, vy, sd * 2.5 * pz, lf, s, 9.0, 0.05, 0.0, 0.0, PAL_DUST);
                }
                let n = n_of(&mut c.em(), 35.0, dt);
                for _ in 0..n {
                    let (u, sd) = (c.rnd(), if c.rnd() < 0.5 { -1.0 } else { 1.0 });
                    let vy = c.rr(0.5, 1.2);
                    let lf = c.rr(0.5, 0.8);
                    let s = c.rr(0.18, 0.3);
                    t_blob(&mut c.em(), x0 + u * dx, 0.15, z0 + u * dz, sd * 2.0 * px, vy, sd * 2.0 * pz, lf, s, -0.2, 0.25, PAL_DUST);
                }
            }
            None
        }
    }
}

/// port: ken-art.lisp KEN-CHIGIRI-LOOK — the draw's white ring for 3 frames, then the slits (KEN-CHIGIRI-CUTS).
#[allow(clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
fn chigiri_look(c: &mut Ctx, kn: &KenKnobs, hz: &Hazard) {
    let (age, x, z) = (hz.age, hz.x, hz.z);
    if age < 3 {
        for i in 0..4 {
            let a0 = i as f32 * 1.5708;
            let (a1, am, r) = (a0 + 1.5708, a0 + 0.785, 2.0f32);
            let p0 = [x + r * f_cos(a0), 1.35, z + r * f_sin(a0)];
            let p1 = [x + r * f_cos(a1), 1.35, z + r * f_sin(a1)];
            let bc = [x + 1.45 * r * f_cos(am), 1.35, z + 1.45 * r * f_sin(am)];
            fx_crescent(c, p0, p1, bc, 0.16 - 0.05 * age as f32, false, 0.06, (40 + i) as f32, PAL_HIT, 0.95, 0.2);
        }
    }
    chigiri_cuts(c, x, z, age, kn.chigiri_cuts, 1.0, 0.0, kn.chigiri_burst, kn.chigiri_quake, 3);
}

/// port: ken-art.lisp KEN-CHIGIRI-CUTS — N slits round (x z) at AGE frames.
#[allow(clippy::too_many_arguments, clippy::approx_constant)] // the Lisp's literals as written (6.2832, 3.1416, ...), not the f32 consts: CL float rules
pub fn chigiri_cuts(c: &mut Ctx, x: f32, z: f32, age: i64, n: i64, spread: f32, stagger: f32, burst: i64, quake: i64, flare: i64) {
    if age >= burst + flare {
        return;
    }
    let dr = drawing_no(c.clock, 12.0);
    for i in 0..n {
        let fi = i as f32;
        if (age as f32) < 2.0 + fi * stagger {
            continue;
        }
        let a = 6.2832 * hash01(fi, 1.7);
        let d = spread * (0.7 + 1.7 * hash01(fi, 2.9));
        let y = 0.5 + spread * 1.8 * hash01(fi, 4.3);
        let b = 6.2832 * hash01(fi, 5.1);
        let tilt = 1.6 * hash01(fi, 6.7) - 0.8;
        let l = spread * (0.55 + 0.5 * hash01(fi, 8.3));
        let (cx, cz) = (x + d * f_cos(a), z + d * f_sin(a));
        let (dx, dz, dy) = (l * f_cos(b) * f_cos(tilt), l * f_sin(b) * f_cos(tilt), l * f_sin(tilt));
        let g = duel_sim::cl::min_f32(1.0, (age - (burst - quake)).max(0) as f32 / quake as f32);
        let tr = spread * (0.008 + 0.09 * g) * (hash01(dr, fi) - 0.5);
        let burst_p = age >= burst;
        let p0 = [cx - dx, tr + (y - dy), cz - dz];
        let p1 = [cx + dx, tr + y + dy, cz + dz];
        let bc = [cx, tr + y, cz];
        fx_crescent(c, p0, p1, bc, if burst_p { 0.3 } else { 0.06 + 0.06 * g }, false, 0.06, (20 + i) as f32, PAL_BLOOD, 0.95, 0.2);
        fx_crescent(c, p0, p1, bc, if burst_p { 0.18 } else { 0.015 + 0.035 * g }, false, 0.04, (30 + i) as f32, PAL_HIT, 0.98, 0.24);
    }
}

/// port: ken-art.lisp KEN-TATEGOTO-LOOK — the chop's chord, the rift trembling, the cut.
fn tategoto_look(c: &mut Ctx, kn: &KenKnobs, hz: &Hazard) {
    let (age, x, z, dr) = (hz.age, hz.x, hz.z, drawing_no(c.clock, 12.0));
    let tr = 0.03 * (hash01(dr, 3.0) - 0.5);
    let xx = x + tr;
    let (p0, p1, bc) = ([xx, 7.0, z], [xx, 0.0, z], [xx, 3.5, z]);
    if age < 2 {
        fx_crescent(c, p0, p1, bc, 0.12, false, 0.04, 61.0, PAL_HIT, 0.98, 0.3);
    } else if age < kn.tategoto_cut {
        fx_crescent(c, p0, p1, bc, 0.07, false, 0.08, 61.0 + ((duel_sim::cl::floor_f32(dr) as i32) % 5) as f32, PAL_BLOOD, 0.95, 0.3);
        fx_crescent(c, p0, p1, bc, 0.018, false, 0.04, 66.0, PAL_HIT, 0.98, 0.34);
    } else if age < kn.tategoto_cut + 2 {
        fx_crescent(c, p0, p1, bc, 0.55, false, 0.06, 67.0, PAL_BLOOD, 0.95, 0.3);
        fx_crescent(c, p0, p1, bc, 0.32, false, 0.05, 68.0, PAL_HIT, 0.98, 0.34);
    }
}

/// port: ken-art.lisp KEN-TATEGOTO-WAVE-AT — three upright BLOOD crescents racing LEN m along YAW from (x0 z0) over 10 frames.
pub fn tategoto_wave_at(c: &mut Ctx, x0: f32, z0: f32, yaw: f32, age: i64, len: f32) {
    let u = duel_sim::cl::min_f32(1.0, age as f32 / 10.0);
    let (fx, fz) = (fwd_x(yaw), fwd_z(yaw));
    let (d, w) = (0.8 + len * u, 0.4 * (1.0 - 0.6 * u));
    let (cx, cz) = (x0 + d * fx, z0 + d * fz);
    if age >= 13 {
        return;
    }
    for (k, (off, h)) in [(-1.3f32, 3.0f32), (0.0, 4.6), (1.3, 3.0)].into_iter().enumerate() {
        let sd = (71 + k) as f32;
        let (x, z) = (cx + off * fz, cz - off * fx);
        let (p0, p1, bc) = ([x, 0.0, z], [x, h, z], [x + 0.9 * fx, 0.5 * h, z + 0.9 * fz]);
        fx_crescent(c, p0, p1, bc, w, false, 0.06, sd, PAL_BLOOD, 0.95, 0.3);
        fx_crescent(c, p0, p1, bc, 0.4 * w, false, 0.04, sd + 10.0, PAL_HIT, 0.98, 0.34);
    }
}

/// port: ichigo-look.lisp VFX-IC-CRESCENT — a Getsuga crescent at (x y z) flying along YAW, W tip to tip, tips TILT; CORE 0 white rim,
/// 1 BLOOD rim, 2 BLOOD core (the Gran Rey Cero), 3 the Shikai's yellow-white, 4 KESSA's pitch black; presence K.
#[allow(clippy::too_many_arguments)]
pub fn vfx_ic_crescent(c: &mut Ctx, x: f32, y: f32, z: f32, yaw: f32, w: f32, k: f32, tilt: f32, core: i32) {
    let (fx, fz) = (-f_sin(yaw), -f_cos(yaw));
    let (px, pz, hw, dr) = (-fz, fx, 0.5 * w, drawing_no(c.clock, 12.0));
    let dy = 0.3 * w * tilt;
    let (x0, z0, x1, z1) = (x - hw * px, z - hw * pz, x + hw * px, z + hw * pz);
    let (bx, bz, rw, ahead) = (x + 0.5 * w * fx, z + 0.5 * w * fz, 0.035 * w, 0.04 * w);
    let (p0, p1) = ([x0, y - dy, z0], [x1, y + dy, z1]);
    if core == 4 {
        fx_crescent(c, p0, p1, [bx + ahead * fx, y, bz + ahead * fz], 0.24 * w, false, 0.1, 330.0 + dr, PAL_SMOKE, 0.55 * k, 0.06);
        fx_crescent(c, p0, p1, [bx + 2.5 * ahead * fx, y, bz + 2.5 * ahead * fz], 0.2 * w, false, 0.18, 340.0 + dr, PAL_BLACK_SMOKE, 0.8 * k, 0.08);
    }
    fx_crescent(c, p0, p1, [bx, y, bz], 0.15 * w, false, 0.06, 300.0 + dr, if core == 3 { PAL_REIATSU } else { PAL_INK }, k, 0.1);
    let pal = match core {
        1 => PAL_BLOOD,
        4 => PAL_BLACK_SMOKE,
        _ => PAL_HIT,
    };
    let (r0, r1) = ([x0 + ahead * fx, y - dy, z0 + ahead * fz], [x1 + ahead * fx, y + dy, z1 + ahead * fz]);
    fx_crescent(c, r0, r1, [bx + 1.5 * ahead * fx, y, bz + 1.5 * ahead * fz], rw, false, 0.04, 310.0 + dr, pal, k, 0.16);
    if core == 2 {
        fx_crescent(c, p0, p1, [bx + ahead * fx, y, bz + ahead * fz], 0.06 * w, false, 0.05, 320.0 + dr, PAL_BLOOD, k, 0.13);
    }
}

/// port: ichigo-look.lisp IC-WAVE-K — a flying crescent's presence (eroding over its last 8 f).
fn ic_wave_k(hz: &Hazard) -> f32 {
    duel_sim::cl::min_f32(0.95, (hz.life - hz.age).max(0) as f32 / 8.0)
}

/// port: ichigo-look.lisp ICHIGO-BURST-LOOK — a clone bursting or puffing out.
fn burst_look(c: &mut Ctx, hz: &Hazard) {
    let (x, z, s, age) = (hz.x, hz.z, hz.size, hz.age);
    let k = duel_sim::cl::max_f32(0.02, 1.0 - age as f32 / 16.0);
    fx_disc(c, x, 1.0, z, s * (0.5 + 0.08 * age as f32), 0.2, 700.0 + x, PAL_INK, k, -1.0);
    fx_disc(c, x, 1.0, z, s * 0.35, 0.1, 710.0, PAL_HIT, 0.8 * k, 0.3);
    if age < 3 {
        for i in 0..10 {
            let a = 0.628 * i as f32;
            let vy = c.rr(0.5, 3.0);
            let sz = c.rr(0.03, 0.07);
            let pal = if i % 2 == 0 { PAL_INK } else { PAL_BLOOD };
            c.fx.emit_a(P_T_SHARD, x, 1.0, z, 5.0 * s * f_cos(a), vy, 5.0 * s * f_sin(a), 0.35, sz, 4.0, 0.05, 0.0, 0.0, pal);
        }
    }
}

/// port: ichigo-look.lisp ICHIGO-ZANZO-LOOK — a pale ring round the owner's feet P, a white wisp now and then.
fn zanzo_look(c: &mut Ctx, hz: &Hazard, p: [f32; 3], rdt: f32) {
    let (x, z) = (p[0], p[2]);
    let k = 0.6 * duel_sim::cl::min_f32(1.0, (hz.life - hz.age) as f32 / 30.0);
    tring(c, x, 0.0, z, 0.7, 0.03, PAL_HIT, k, 5.0, 24);
    if c.rnd() < 6.0 * rdt {
        let px = x + c.rr(-0.3, 0.3);
        let py = c.rr(0.4, 1.6);
        let pz = z + c.rr(-0.3, 0.3);
        let s = c.rr(0.04, 0.07);
        t_blob(&mut c.em(), px, py, pz, 0.0, 0.4, 0.0, 0.5, s, -0.1, 0.05, PAL_HIT);
    }
}

/// port: ichigo-look.lisp ICHIGO-RENZAN-LOOK — KAGE-RENZAN's cut N bursting on the body: a black-red slash, a white core, a light;
/// the slash faces the owner at P.
fn renzan_look(c: &mut Ctx, hz: &Hazard, owner: Option<[f32; 3]>) {
    let n = match hz.data {
        duel_sim::components::HzData::Int(n) => n,
        _ => 0,
    };
    let age = hz.age;
    let k = duel_sim::cl::max_f32(0.0, 1.0 - age as f32 / 9.0);
    let th = [0.7f32, -0.8, 1.5][(n.clamp(1, 3) - 1) as usize];
    let (x, z, cs, sn, y) = (hz.x, hz.z, f_cos(th), f_sin(th), 1.1f32);
    let (mut rx, mut rz) = (1.0f32, 0.0f32);
    if let Some(p) = owner {
        let (dx, dz) = (p[0] - x, p[2] - z);
        let l = duel_sim::cl::max_f32(0.01, duel_sim::math::hypot(dx, dz));
        (rx, rz) = (-dz / l, dx / l);
    }
    let a = [x + rx * 1.5 * cs, y + 1.5 * sn, z + rz * 1.5 * cs];
    let b = [x - rx * 1.5 * cs, y - 1.5 * sn, z - rz * 1.5 * cs];
    fx_line(c, a, b, 0.34 * k, 0.55, 0.04, 0.05, 0.9 * k, super::Mode::Alpha, 0.0, 0.9 * k);
    fx_line(c, a, b, 0.1 * k, 1.0, 0.92, 0.85, k, super::Mode::Add, 0.0, k);
    c.light(x, y, z, 1.0, 0.3, 0.2, 4.0, 1.8 * k, 6);
}
