//! port: duel/lisp/webui.lisp — the menus' model (`*ui-sent*`, V k: what the Lisp menus show) and their pointer's command queue
//! (`*ui-queue*`). `Ui::sync` (WEBUI-SYNC) is the model's one writer, at FLOW-UPDATE's end (`LookSink::flow_sync`); `Ui::take`
//! (WEBUI-COMMANDS' drain) hands the queued commands to the screens (duel-sim screens.rs WEBUI-COMMAND), which own every decision.
use duel_sim::components::{Character, Flow};
use duel_sim::screens::UiCmds;
use duel_sim::state::{Match, Mode, Winner};

/// The model's size (`*ui-sent*`).
pub const UV_N: usize = 64;

pub struct Ui {
    /// `*ui-sent*` (every value -1 at load).
    pub v: [i64; UV_N],
    /// `*ui-queue*`: SCREEN x 100000 + CMD x 1000 + ARG, oldest first, at most 16.
    q: [i64; 16],
    n: usize,
}

impl Default for Ui {
    fn default() -> Ui {
        Ui { v: [-1; UV_N], q: [0; 16], n: 0 }
    }
}

/// port: WEBUI-SCREEN — the screen code for the flow: 1 TITLE 2 MODE 3 SETTINGS 4 CONTROLS 5 SELECT 6 RESULTS, 0 none.
pub fn screen(f: Flow) -> i64 {
    match f {
        Flow::Title => 1,
        Flow::Mode => 2,
        Flow::Settings => 3,
        Flow::Controls => 4,
        Flow::Select => 5,
        Flow::Results => 6,
        _ => 0,
    }
}

/// port: UI-ROSTER-IX.
fn roster_ix(c: Character) -> i64 {
    Character::ALL.iter().position(|&x| x == c).unwrap_or(0) as i64
}

impl Ui {
    /// port: UI-SEND — queue CMD with ARG from the screen the menus show (dropped when 16 wait).
    pub fn send(&mut self, cmd: i64, arg: i64) {
        let scr = self.v[0];
        if scr > 0 && self.n < 16 {
            self.q[self.n] = scr * 100000 + cmd * 1000 + arg;
            self.n += 1;
        }
    }

    /// port: WEBUI-COMMANDS' drain — at most 8 queued commands for screen SCR into OUT; one from another screen is dropped; one press
    /// (2-5) a frame: the rest wait.
    pub fn take(&mut self, scr: i64, out: &mut UiCmds) {
        for _ in 0..8 {
            if self.n == 0 {
                return;
            }
            let c = self.q[0];
            self.q.copy_within(1..self.n, 0);
            self.n -= 1;
            let (from, rest) = (c.div_euclid(100000), c.rem_euclid(100000));
            let (cmd, arg) = (rest.div_euclid(1000), rest.rem_euclid(1000));
            if from == scr && scr > 0 && out.n_menu < out.menu.len() {
                out.menu[out.n_menu] = (cmd, arg);
                out.n_menu += 1;
            }
            if (2..=5).contains(&cmd) {
                return;
            }
        }
    }

    /// port: WEBUI-SYNC — this frame's menu state into the model (FLOW-UPDATE, after the screens). PORTRAIT the window's (CONTROLS'
    /// phone page: ONE-HAND-OFFERED-P).
    pub fn sync(&mut self, m: &Match, portrait: bool) {
        let scr = screen(m.flow);
        let v = &mut self.v;
        v[0] = scr;
        if scr <= 0 {
            return;
        }
        let s = &m.scr;
        v[1] = s.menu;
        (v[3], v[4]) = (roster_ix(m.picks[0]), roster_ix(m.picks[1]));
        v[11] = match m.flow {
            Flow::Title => (m.ft > 0.3) as i64,
            Flow::Results => (m.ft > 2.5) as i64,
            _ => 1,
        };
        match m.flow {
            Flow::Select => {
                v[2] = s.select_phase;
                v[5] = duel_sim::components::Difficulty::ALL.iter().position(|&d| d == m.difficulty).unwrap_or(1) as i64;
                v[6] = match m.mode {
                    Mode::VsCpu => 0,
                    Mode::Practice => 1,
                    Mode::VsPlayer => 2,
                    Mode::CpuCpu => 3,
                };
                v[7] = m.settings.cam_behind() as i64;
                let cam = duel_sim::screens::vs_cpu_p(m) && !m.settings.one_hand;
                v[8] = 1 + if cam { 2 } else { 0 };
            }
            Flow::Settings => {
                let mut shown = [0; duel_sim::state::SETTINGS_N];
                let n = duel_sim::screens::settings_shown(m, &mut shown);
                for (i, &pos) in shown[..n.min(10)].iter().enumerate() {
                    v[40 + i] = m.settings.ix[pos] as i64;
                }
            }
            Flow::Controls => {
                v[9] = s.bind_col + if s.capture { 10 } else { 0 };
                v[10] = (m.settings.coarse || portrait) as i64;
                let side = s.bind_col.div_euclid(2) as usize;
                let pad = s.bind_col % 2 != 0;
                for i in 0..duel_sim::control::BIND_N {
                    v[50 + i] = 1 + if pad { m.binds.pad[side][i] } else { m.binds.key[side][i] } as i64;
                }
            }
            Flow::Results => {
                v[20] = match m.winner {
                    Some(Winner::Side(0)) => 0,
                    Some(Winner::Side(_)) => 1,
                    _ => 2,
                };
                // (match-play-ticks) rounded to seconds: (round (play-ticks *match-seconds* *timer*) 60)
                let ticks = duel_sim::rules::play_ticks(m.knobs.match_seconds, m.timer);
                v[21] = super::model::round_div(ticks, 60);
                for (e, o) in [(m.p1, 22), (m.p2, 27)] {
                    if m.ents.alive(e)
                        && let Some(g) = m.gauges.get(e)
                    {
                        (v[o], v[o + 1], v[o + 2], v[o + 3], v[o + 4]) = (g.dealt, g.kikons, g.perfects, g.best_combo, g.konpaku);
                    }
                }
            }
            _ => {}
        }
    }
}
