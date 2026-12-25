//! `duel-tools arena --pairs yk,yi [--one 0|1|01] [--seeds N] [--seed0 S] [--dif easy|normal|hard[,B]] [--jobs J] [--moves 1] [--set k=v]…`: CPU
//! matches as the page plays them (every ruling on), P1's wins per pair with a 95 % interval (Wilson). `--one`: the sides the one brain
//! plays (cpu/one.rs; none by default: today's CPU). `--jobs 1`: on this thread (wasm32-wasip1), each match's frame times printed. `--dif A,B`: P1's and P2's difficulties. `--masher`: the seeded button-masher
//! plays that side. `--moves 1`: what
//! P1 starts, his forms' frames and entries, a `T` line each a match. `--set`: one::Cfg's fields. Not a gate:
//! run when the user asks for win rates (DUEL_AI_ONE).
use duel_sim::components::{Character, Difficulty, Flow};
use duel_sim::cpu::{one, Search};
use duel_sim::flow::{self, PilotInput};
use duel_sim::state::{Match, Rulings, Winner};
use std::process::ExitCode;
use std::sync::atomic::{AtomicI64, Ordering};

const USAGE: &str = "usage: duel-tools arena --pairs yk,yi [--one 0|1|01] [--masher 0|1] [--seeds N] [--seed0 S] [--dif D[,D]] [--jobs J] [--moves 1] [--set rolls|focus|horizon|margin|w_fs|w_aw|extra|good=V]";

struct Null;
impl duel_sim::screens::ScreenInput for Null {}
impl PilotInput for Null {
    fn read(&mut self, _m: &mut Match, _side: usize) {}
    fn rollout_read(&mut self, _m: &mut Match, _side: usize) {}
    fn step_end(&mut self, _m: &mut Match, _s: &mut Search) {}
}

#[derive(Clone)]
struct Opt {
    one: [bool; 2],
    time: bool,
    moves: bool,
    masher: [bool; 2],
    dif: [Difficulty; 2],
    cfg: one::Cfg,
}

/// P1's result (1 win, 0.5 draw, 0 loss), the match's ticks, both Konpakus, the one brain's picks.
type Row = (f64, i64, [i64; 2], [[u32; one::N]; 2]);

/// One match.
fn play(data: &'static duel_data::Data, pair: [Character; 2], seed: i64, o: &Opt) -> Result<Row, String> {
    let (mut m, mut s) = (Match::new(data), Search::new());
    m.rulings = Rulings::ALL;
    s.one_cfg = o.cfg;
    flow::go_title(&mut m);
    m.turbo = !o.time && !o.moves; // (timed: a step a frame)
    duel_sim::gate::start_cvc(&mut m, &mut s, seed, Some(pair));
    m.one = o.one;
    for (e, d) in [(m.p1, o.dif[0]), (m.p2, o.dif[1])] {
        let delay = m.knobs.ai_delay.get(d.name(), 14);
        let ch = |x| m.fighter.get(x).and_then(|f| f.character).unwrap();
        let strat = duel_sim::cpu::strategy::strat_lookup(m.data, &m.knobs, ch(e), ch(if e == m.p1 { m.p2 } else { m.p1 }), d);
        let b = m.fighter.get_mut(e).unwrap().brain.as_mut().unwrap();
        b.reset(d, delay);
        b.strat = strat;
        b.masher = o.masher[(e == m.p2) as usize];
    }
    let mut ms: Vec<f32> = vec![];
    let (mut tally, mut last) = (std::collections::BTreeMap::<String, u32>::new(), (String::new(), -1i64, String::new()));
    for _ in 0..2_000_000 {
        let t0 = o.time.then(std::time::Instant::now);
        if !flow::frame_headless(&mut m, &mut s, &mut Null, &mut duel_sim::look::NoLook) {
            return Err(m.fatal.unwrap_or("?").into());
        }
        m.log.clear();
        if o.moves && m.flow == Flow::Battle {
            let f = m.fighter.get(m.p1).unwrap();
            *tally.entry(format!("time {}", f.form.name())).or_default() += 1;
            let now = (f.mv.map_or(String::new(), |id| m.data.moves[id.0 as usize].name.clone()), f.cls_t, f.form.name().to_string());
            if now != last && !now.0.is_empty() {
                *tally.entry(format!("move {}", now.0)).or_default() += 1;
            }
            if now.2 != last.2 {
                *tally.entry(format!("enter {}", now.2)).or_default() += 1;
            }
            last = now;
        }
        if let Some(t0) = t0 {
            ms.push(t0.elapsed().as_secs_f32() * 1000.0);
        }
        if m.flow == Flow::Results {
            if o.time {
                ms.sort_by(f32::total_cmp);
                let at = |q: f64| ms[((ms.len() - 1) as f64 * q) as usize];
                println!("  seed {seed}: frame ms avg {:.3} p50 {:.3} p99 {:.3} max {:.3}", ms.iter().sum::<f32>() / ms.len() as f32, at(0.5), at(0.99), at(1.0));
            }
            let r = match m.winner {
                Some(Winner::Side(0)) => 1.0,
                Some(Winner::Side(_)) => 0.0,
                _ => 0.5,
            };
            if o.moves {
                tally.iter().for_each(|(k, n)| println!("T {k} {n}"));
            }
            let k = [m.p1, m.p2].map(|e| m.gauges.get(e).unwrap().konpaku);
            return Ok((r, m.match_tick, k, s.one_picks));
        }
    }
    Err("no end".into())
}

fn wilson(p: f64, n: f64) -> (f64, f64) {
    let (z, d) = (1.96f64, 1.0 + 1.96 * 1.96 / n);
    let (c, h) = ((p + z * z / (2.0 * n)) / d, z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / d);
    (100.0 * (c - h), 100.0 * (c + h))
}

pub fn arena_cmd(args: &[String]) -> ExitCode {
    let usage = |k: &str| {
        eprintln!("arena: bad argument {k:?}\n{USAGE}");
        ExitCode::from(2)
    };
    let (mut pairs, mut seeds, mut seed0, mut jobs) = (vec![], 40i64, 1i64, std::thread::available_parallelism().map_or(4, |n| n.get()));
    let mut o = Opt { time: false, moves: false, masher: [false; 2], one: [false; 2], dif: [Difficulty::Normal; 2], cfg: one::Cfg::default() };
    let ch = |c: char| Some(match c { 'y' => Character::Yamamoto, 'k' => Character::Kenpachi, 'i' => Character::Ichigo, 'h' => Character::Hisagi, 'r' => Character::Rukia, _ => return None });
    let dif = |s: &str| Some(match s { "easy" => Difficulty::Easy, "normal" => Difficulty::Normal, "hard" => Difficulty::Hard, _ => return None });
    let mut it = args.iter();
    while let Some(k) = it.next() {
        let Some(v) = it.next() else { return usage(k) };
        let ok = match k.as_str() {
            "--pairs" => v.split(',').all(|p| {
                let c: Vec<_> = p.chars().filter_map(ch).collect();
                c.len() == 2 && p.len() == 2 && { pairs.push((p.to_string(), [c[0], c[1]])); true }
            }),
            "--one" => { o.one = [v.contains('0'), v.contains('1')]; true }
            "--masher" => { o.masher = [v.contains('0'), v.contains('1')]; true }
            "--moves" => { o.moves = v == "1"; true }
            "--seeds" => v.parse().map(|n| seeds = n).is_ok(),
            "--seed0" => v.parse().map(|n| seed0 = n).is_ok(),
            "--jobs" => v.parse().map(|n| jobs = n).is_ok(),
            "--dif" => {
                let d: Vec<_> = v.split(',').filter_map(dif).collect();
                !d.is_empty() && { o.dif = [d[0], *d.last().unwrap()]; true }
            }
            "--set" => match v.split_once('=').and_then(|(a, b)| b.parse::<f32>().ok().map(|x| (a, x))) {
                Some(("rolls", x)) => { o.cfg.rolls = [x as i64; 3]; true }
                Some(("focus", x)) => { o.cfg.focus = [x; 3]; true }
                Some(("horizon", x)) => { o.cfg.horizon = x as i64; true }
                Some(("good", x)) => { o.cfg.good = x; true }
                Some(("extra", x)) => { o.cfg.extra = x as i64; true }
                Some(("margin", x)) => { o.cfg.margin = x; true }
                Some(("w_fs", x)) => { o.cfg.w_fs = x; true }
                Some(("w_aw", x)) => { o.cfg.w_aw = x; true }
                _ => false,
            },
            _ => false,
        };
        if !ok {
            return usage(k);
        }
    }
    if pairs.is_empty() {
        return usage("(no --pairs)");
    }
    o.time = jobs == 1;
    let data: &'static duel_data::Data = match crate::tool_data(None) {
        Ok(d) => Box::leak(Box::new(d)),
        Err(e) => { eprintln!("arena: data: {e}"); return ExitCode::from(3) }
    };
    for (nm, pair) in pairs {
        let next = AtomicI64::new(seed0);
        let t0 = std::time::Instant::now();
        let one_seed = |sd: i64| play(data, pair, sd, &o).map_err(|e| format!("seed {sd}: {e}"));
        let rows: Vec<_> = if jobs == 1 { (seed0..seed0 + seeds).map(one_seed).collect() } else { std::thread::scope(|sc| {
            let hs: Vec<_> = (0..jobs).map(|_| sc.spawn(|| {
                let mut v = vec![];
                loop {
                    let sd = next.fetch_add(1, Ordering::Relaxed);
                    if sd >= seed0 + seeds { return v; }
                    v.push(one_seed(sd));
                }
            })).collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        }) };
        if let Some(e) = rows.iter().find_map(|r| r.as_ref().err()) {
            println!("arena {nm}: {e}");
            return ExitCode::from(3);
        }
        let rows: Vec<_> = rows.into_iter().flatten().collect();
        let n = rows.len() as f64;
        let w = rows.iter().map(|r| r.0).sum::<f64>();
        let mut t: Vec<i64> = rows.iter().map(|r| r.1).collect();
        t.sort();
        let (lo, hi) = wilson(w / n, n);
        let kon = |i: usize| rows.iter().map(|r| r.2[i]).sum::<i64>() as f64 / n;
        println!("arena {nm} one {:?} P1 {w}/{n} = {:.1} % ({lo:.0}-{hi:.0}) konpaku {:.1}-{:.1} median {:.1} s  [{:.0} s]", o.one.map(|x| x as u8), 100.0 * w / n, kon(0), kon(1), t[t.len() / 2] as f64 / 60.0, t0.elapsed().as_secs_f32());
        for side in 0..2 {
            if o.one[side] {
                let tot: [u64; one::N] = std::array::from_fn(|a| rows.iter().map(|r| r.3[side][a] as u64).sum());
                let all = tot.iter().sum::<u64>().max(1) as f64;
                println!("  P{} answers: {}", side + 1, (0..one::N).filter(|&a| tot[a] > 0).map(|a| format!("{} {:.1}%", one::name(a), 100.0 * tot[a] as f64 / all)).collect::<Vec<_>>().join(", "));
            }
        }
    }
    ExitCode::SUCCESS
}
