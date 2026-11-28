/* stubs-draw.c — the draw key's recorder (docs/bevy/M3A_NOTES.md §1; the M3a plan's Task 1), widened into the shell key
   (docs/bevy/M3B_NOTES.md §1; the M3b plan's Task 1): the simgate C layer (tools/simgate/stubs.c, unchanged) with r_mesh_new keeping
   every mesh's floats, r_frame recording all nine arrays and the cosmetic RNG state at the frames DRAW_FRAMES lists, a viewport from
   the environment and the real HUD atlas; since M3b also scripted devices (keys, fingers, one pad, focus, viewport changes) and page
   values from the environment, and the real mixer (engine/c/audio.c, included behind sdl-audio-shim.h) with its call stream and its
   mixed PCM recorded. Widened from M0a's tools/port/capture/stubs-capture.c (which stays as it is). Built by gen.py draw:
     SG_STUBS=tools/port/oracle/stubs-draw.c ecl-host --norc --load tools/simgate/build.lisp -- build/oracle/draw-img/duel.fas
   (from the repo root: the atlas's .incbin paths below are relative to the assembler's working directory).

   "Frame F" everywhere below is the r_frame count since the process started (startup calls none, so frame 0 is the first %FRAME).
   Every device event and view change listed for frame F is applied in frame F's pf_pump (before its sim steps and its draw), in the
   order listed. Without any device variable the stub is the stock one (no keys, no fingers, no pad, never a focus loss, nothing saved).

   Environment:
     DRAW_FRAMES  the frames to key into the .bin: a comma list of items "a", "a-b" (both ends kept) or "a-b/k" (a, a+k, ... <= b). Required.
     DRAW_OUT     the .bin to write. Required.
     DRAW_W / DRAW_H / DRAW_DPR   pf_width / pf_height / pf_density (defaults 1280 / 720 / 1, the stock stub's); the .bin header's size.
     DRAW_CSS     "w:h", the window's CSS size (default DRAW_W / DPR x DRAW_H / DPR): the touch mapping's client size (below).
     DRAW_DT      "page": each pump's dt is the frozen page's under run.mjs --fixed-dt 16.666667 instead of the stub's raw_dt: on
                  emscripten SDL_GetTicksNS falls back to gettimeofday (CLOCK_MONOTONIC_RAW is refused), so it reads Date.now() =
                  d0 + Math.round(vt), vt += 16.666667 ms a frame; dt = (ns - prev) * 1e-9f over whole ms. The page's whole startup,
                  pf_init with it (platform.c: pf_t0 = pf_tprev = now), runs in the clock's first browser frame (vt 16.67, 17 ms), so
                  the first pump (frame 0, the page's first RUN-FRAME) is the second browser frame's: vt 33.33, dt 16 ms, and f[10]
                  (ELAPSED-TIME) counts from 17 ms (as duel_sim::flow::PageClock::after_startup; docs/bevy/M3A_NOTES.md §9, M3B_NOTES
                  §10: until 2026-11-29 the first pump was at vt 16.67 with dt 0, a frame the page never runs). A run.mjs step at
                  virtual T s lands in frame floor(T x 1000 / 16.666667) - 1. Unset (every scene before Task 9's fix round 2): the stub's.
     DRAW_KEYS    "F:SC:down|up,...": SDL scancode SC goes down / up in frame F (pf_key_down; a down also makes pf_key_pressed true
                  for frame F, as platform.c's pf_kdown; a repeat is never sent).
     DRAW_TOUCH   "F:ID:start|move|end|cancel:X:Y,...": finger ID's touch pointer event in frame F, at X Y CSS px of the window (run.mjs's
                  touch steps). As SDL3's emscripten backend (SDL_emscriptenevents.c Emscripten_UpdateTouchFromEvent, SDL_touch.c): x =
                  (float)((double)(float)X / (css_w - 1)), y likewise; start = FINGER_DOWN; move = FINGER_MOTION unless x and y are
                  unchanged (SDL drops it; a move of a finger SDL does not know is a FINGER_DOWN); end = a MOTION if moved, then
                  FINGER_UP; cancel = FINGER_CANCELED. Then platform.c's slots (pf_finger_slot, PF_NFING 10, PF_NTEV 64 with its
                  overflow rule) and pf_touch_copy's scaling (x * (float)pf_width, y * (float)pf_height). An event's ms field is
                  the previous pump's clock (the page holds at the script's time, the event is stamped there, the next frame reads it):
                  (float)((double)ns_prev * 1e-6), ns_prev the stub's (or DRAW_DT=page's) clock at the previous pump, 0 for frame 0.
     DRAW_PAD     "F:B:down|up,...": SDL gamepad button B (0 A, 1 B, 2 X, 3 Y, 4 back, 6 start, 9 LB, 10 RB, 11-14 dpad up / down / left
                  / right, 16 LT, 17 RT) of pad 0 in frame F. While the list is non-empty one pad is connected from the start
                  (pf_pad_count 1, slot 0); LT / RT down also set axis 4 / 5 (and f[7] / f[8]) to 1. No stick.
     DRAW_PAGE    "K=V,...": pf_page_get(K) = V (pwa.js's codes: 0 coarse, 3-6 the insets, 7 reduced motion, 10+i SETTINGS row i as
                  saved, 20000+... a binding); every other code 0. pf_page_set(K, V) prints "draw: page-set F K V" and, for K in
                  10..20 (SETTINGS), 20000..20199 (bindings) and 30..69 (ENDLESS / DANGAI slots), stores V for later gets as pwa.js's
                  localStorage would; pf_page_set_str prints "draw: page-set-str F K S". Code 1 (back gestures since the last ask) is
                  one-shot as pwa.js's get(1): its value is answered once, then 0. A malformed item, a field over 31 characters or an
                  item over 255 exits 7 (never a silent cut).
     DRAW_FOCUS   "F,...": frames whose pump loses the focus (platform.c's FOCUS_LOST: pf_focus_lost 1 for that frame, every key and
                  mouse button released, the touch slots cleared with a cancel-all event (type 4, slot -1, this pump's clock)),
                  applied before that frame's other device events.
     DRAW_VIEW    "F:CSSW:CSSH:DPR,...": the viewport from frame F on: pf_width = lroundf(CSSW * DPR), pf_height = lroundf(CSSH * DPR)
                  (SDL3 emscripten's SDL_GetWindowSizeInPixels), pf_density = DPR, the touch mapping's client size CSSW x CSSH.
     DRAW_AU      the .au to write (the mixer's call stream and mixed PCM, format below). Unset: no .au (the mixer still runs).
     DRAW_AU_FRAMES  the frames to key into the .au (DRAW_FRAMES's grammar; default DRAW_FRAMES).
   Lines (stdout): "draw: rng at start 0x<rng_state>" at the first pf_pump (the scene's start: after startup, before frame 0's
   draws); "draw: <made> meshes made, <drawn> drawn, <n> frames -> <path>" once the .bin is written; "draw: au <n> frames, <c> calls,
   <l> loads -> <path>" once the .au is written; the page-set lines above.
   When the .bin and the .au (if any) are both written the recorder sets DRAW_DONE=1 in the environment (draw.lisp polls it with
   EXT:GETENV after each frame, names the meshes and exits 0); the frame returns as usual.

   The audio rule: after each r_frame (keyed or not) the mixer is run for n = lround((double)raw_dt * 48000) frames, raw_dt being the
   f32 that frame's pf_pump wrote to f[11] (the stub's clock, or DRAW_DT=page's), by au_mix in chunks of AU_CHUNK (256) frames. The
   au_* calls between two r_frames belong to the later frame (startup's, i.e. the sound bank's loads and the first volumes, to frame 0).

   .bin format (little-endian; this header is authoritative; unchanged by M3b):
     "SDDRW1\0\0", u32 width, u32 height, u32 n_meshes, u32 n_frames;
     per mesh (only those the keyed frames draw, by id ascending): u32 id, u32 n_floats, then the f32s exactly as r_mesh_new got
       them (n_floats = 9 x its vertices: position, normal, sRGB colour);
     per keyed frame, in order: u32 frame, u32 tick (ENGINE::*TICK*), u32 rng_state (rng_float's xorshift32 state, engine/c/rng.c,
       as r_frame was called), then for each array in this order: fu (160), p (30), dq (n x 32), fxa, fxb, ui, ft, hb, hk:
       u32 n_floats and the f32s. (r_frame's own argument order is fu p dq fxa fxb ui ft hb hk; render.lisp END-FRAME. A dq record's
       mesh id is (int) record[23].)
   .au format (little-endian):
     "SDAU1\0\0\0", u32 rate (48000), u32 chunk (256), u32 n_loads, u32 n_frames;
     per au_load call, in call order: i32 slot, i32 n_samples (the sounds' samples are the look key's build/oracle/sound/<key>.f32);
     per keyed frame, in order: u32 frame, u32 n_calls, then each call: u8 op and its arguments (i32 / f32), in call order:
       1 au_play   i32 slot, f32 gain, f32 pan, f32 pitch, i32 loop, i32 bus, i32 the voice id it returned (-1: none)
       2 au_stop   i32 id, i32 fade
       3 au_gain   i32 id, f32 g
       4 au_set_volume  i32 bus, f32 v
       5 au_load   i32 slot, i32 n_samples
     then u32 n (the audio rule's frame count) and the 2n f32 of the mix (interleaved L R, after the master gain and the limiter).
   r_frame returns n (the browser's draw count; it only feeds *DRAW-COUNT*, the stats line and r_timing, which returns 0).
   The human vpad (.vpad) is draw.lisp's (its header): P1-READER / P2-READER (fighter.lisp, called by PILOT-SYSTEM's
   VPAD-BEGIN-STEP! and main.lisp PILOT-READ) wrapped, each read recorded right after it. */
#define r_mesh_new sg_unused_r_mesh_new
#define r_frame sg_unused_r_frame
#define pf_width sg_unused_pf_width
#define pf_height sg_unused_pf_height
#define pf_density sg_unused_pf_density
#define lhud_font sg_unused_lhud_font
#define pf_pump sg_pf_pump
#define pf_focus_lost sg_unused_pf_focus_lost
#define pf_touch_copy sg_unused_pf_touch_copy
#define pf_page_get sg_unused_pf_page_get
#define pf_page_set sg_unused_pf_page_set
#define pf_page_set_str sg_unused_pf_page_set_str
#define pf_key_down sg_unused_pf_key_down
#define pf_key_pressed sg_unused_pf_key_pressed
#define pf_pad_count sg_unused_pf_pad_count
#define pf_pad_connected sg_unused_pf_pad_connected
#define pf_pad_down sg_unused_pf_pad_down
#define pf_pad_pressed sg_unused_pf_pad_pressed
#define pf_pad_axis sg_unused_pf_pad_axis
#define au_open sg_unused_au_open
#define au_resume sg_unused_au_resume
#define au_load sg_unused_au_load
#define au_play sg_unused_au_play
#define au_stop sg_unused_au_stop
#define au_alive sg_unused_au_alive
#define au_gain sg_unused_au_gain
#define au_set_volume sg_unused_au_set_volume
#define au_active sg_unused_au_active
#define au_frames_mixed sg_unused_au_frames_mixed
#define au_take_peak sg_unused_au_take_peak
#define au_ctx_state sg_unused_au_ctx_state
#include "tools/simgate/stubs.c"
#undef r_mesh_new
#undef r_frame
#undef pf_width
#undef pf_height
#undef pf_density
#undef lhud_font
#undef pf_pump
#undef pf_focus_lost
#undef pf_touch_copy
#undef pf_page_get
#undef pf_page_set
#undef pf_page_set_str
#undef pf_key_down
#undef pf_key_pressed
#undef pf_pad_count
#undef pf_pad_connected
#undef pf_pad_down
#undef pf_pad_pressed
#undef pf_pad_axis
#undef au_open
#undef au_resume
#undef au_load
#undef au_play
#undef au_stop
#undef au_alive
#undef au_gain
#undef au_set_volume
#undef au_active
#undef au_frames_mixed
#undef au_take_peak
#undef au_ctx_state

/* the real mixer: stubs.c already defines au_rng (the same seed), so audio.c's copy is renamed away; the five recorded calls are
   renamed to dr_real_* and wrapped below (the others, au_open au_resume au_alive au_active au_frames_mixed au_take_peak au_ctx_state,
   are audio.c's own) */
#include "tools/port/oracle/sdl-audio-shim.h"
#define au_rng dr_unused_au_rng
#define au_play dr_real_au_play
#define au_stop dr_real_au_stop
#define au_gain dr_real_au_gain
#define au_set_volume dr_real_au_set_volume
#define au_load dr_real_au_load
#include "engine/c/audio.c"
#undef au_rng
#undef au_play
#undef au_stop
#undef au_gain
#undef au_set_volume
#undef au_load
#undef SDL_InitSubSystem
#undef SDL_OpenAudioDeviceStream
#undef SDL_LockAudioStream
#undef SDL_UnlockAudioStream
#undef SDL_PutAudioStreamData
#undef SDL_ResumeAudioStreamDevice
#undef SDL_GetError

static long dr_calls = 0;   /* r_frame calls so far = the current frame while it runs */

/* ---------------------------------------------------------------- the environment's lists */
static int dr_split(const char *s, char sep, char out[][32], int max) {   /* one item's fields */
  int n = 0, k = 0;
  for (; *s && n < max; s++) {
    if (*s == sep) { out[n][k] = 0; n++; k = 0; }
    else if (k < 31) out[n][k++] = *s;
    else { fprintf(stderr, "draw: a field over 31 characters\n"); exit(7); }
  }
  if (n < max) { out[n][k] = 0; n++; }
  return n;
}
typedef struct { long f; int a, b; float x, y, z; } DrEv;   /* frame, two ints, three floats: one device event */
static DrEv *dr_evs(const char *env, int nf, int *count) {
  /* ENV's comma list of NF-field items -> events (frame first); the fields' meaning is the caller's. Exit 7 on a malformed list. */
  const char *s = getenv(env); DrEv *v = 0; int n = 0, cap = 0;
  *count = 0;
  if (!s || !*s) return 0;
  while (*s) {
    char item[256]; int k = 0; char fl[8][32];
    while (*s && *s != ',' && k < 255) item[k++] = *s++;
    if (*s && *s != ',') { fprintf(stderr, "draw: a %s item over 255 characters\n", env); exit(7); }
    item[k] = 0; if (*s == ',') s++;
    if (dr_split(item, (nf == 2 && strchr(item, '=')) ? '=' : ':', fl, 8) != nf) { fprintf(stderr, "draw: bad %s item '%s'\n", env, item); exit(7); }
    if (n == cap) { cap = cap * 2 + 64; v = realloc(v, cap * sizeof(DrEv)); if (!v) exit(5); }
    memset(&v[n], 0, sizeof(DrEv));
    v[n].f = atol(fl[0]);
    if (!strcmp(env, "DRAW_KEYS") || !strcmp(env, "DRAW_PAD")) {
      v[n].a = atoi(fl[1]);
      if (!strcmp(fl[2], "down")) v[n].b = 1; else if (!strcmp(fl[2], "up")) v[n].b = 0; else { fprintf(stderr, "draw: bad %s '%s'\n", env, item); exit(7); }
    } else if (!strcmp(env, "DRAW_TOUCH")) {
      static const char *ph[] = {"start", "move", "end", "cancel"};
      v[n].a = atoi(fl[1]); v[n].b = -1;
      for (int i = 0; i < 4; i++) if (!strcmp(fl[2], ph[i])) v[n].b = i;
      if (v[n].b < 0) { fprintf(stderr, "draw: bad DRAW_TOUCH '%s'\n", item); exit(7); }
      v[n].x = (float)atof(fl[3]); v[n].y = (float)atof(fl[4]);
    } else if (!strcmp(env, "DRAW_VIEW")) {
      v[n].x = (float)atof(fl[1]); v[n].y = (float)atof(fl[2]); v[n].z = (float)atof(fl[3]);
    } else if (!strcmp(env, "DRAW_PAGE")) {
      v[n].a = atoi(fl[0]); v[n].b = atoi(fl[1]); v[n].f = -1;
    }
    n++;
  }
  *count = n;
  return v;
}

/* ---------------------------------------------------------------- the viewport */
static long dr_env(const char *k, long d) { const char *s = getenv(k); return s && *s ? atol(s) : d; }
static int dr_vinit = 0, dr_pw, dr_ph, dr_bw, dr_bh; static float dr_dpr; static double dr_cssw, dr_cssh;
static void dr_view_init(void) {
  const char *s = getenv("DRAW_DPR"), *c = getenv("DRAW_CSS");
  if (dr_vinit) return;
  dr_vinit = 1;
  dr_bw = dr_pw = (int)dr_env("DRAW_W", 1280); dr_bh = dr_ph = (int)dr_env("DRAW_H", 720);
  dr_dpr = s && *s ? (float)atof(s) : 1.0f;
  dr_cssw = dr_pw / (double)dr_dpr; dr_cssh = dr_ph / (double)dr_dpr;
  if (c && *c) { char fl[2][32]; if (dr_split(c, ':', fl, 2) != 2) exit(7); dr_cssw = atof(fl[0]); dr_cssh = atof(fl[1]); }
}
int pf_width(void) { dr_view_init(); return dr_pw; }
int pf_height(void) { dr_view_init(); return dr_ph; }
float pf_density(void) { dr_view_init(); return dr_dpr; }

/* ---------------------------------------------------------------- devices (platform.c's state, fed from the lists) */
static int dr_dinit = 0;
static DrEv *dr_key_ev, *dr_touch_ev, *dr_pad_ev, *dr_page_kv, *dr_view_ev, *dr_focus_ev;
static int dr_nkey, dr_ntouch, dr_npad, dr_npage, dr_nview, dr_nfocus, dr_ikey, dr_itouch, dr_ipad, dr_iview, dr_ifocus;
static unsigned char dr_key[SDL_SCANCODE_COUNT], dr_kdown[SDL_SCANCODE_COUNT];
#define DR_NBTN 18
static unsigned char dr_pb[DR_NBTN], dr_pprev[DR_NBTN]; static float dr_axes[6];
static int dr_flost = 0;
/* touch: SDL's fingers (by the script's id: down, last x y), platform.c's slots and event queue */
#define DR_NID 16
static int dr_sdl_down[DR_NID]; static float dr_sdl_x[DR_NID], dr_sdl_y[DR_NID];
#define PF_NFING 10
#define PF_NTEV 64
static long dr_fid[PF_NFING];               /* 0 = free; else the script's id + 1 (SDL's pointerid + 1) */
static float dr_tev[PF_NTEV * 5]; static int dr_ntev;
static int dr_finger_slot(long id, int alloc) {   /* platform.c pf_finger_slot */
  int k, free = -1;
  for (k = 0; k < PF_NFING; k++) { if (dr_fid[k] == id) return k; if (!dr_fid[k] && free < 0) free = k; }
  if (alloc && free >= 0) dr_fid[free] = id;
  return alloc ? free : -1;
}
static void dr_touch_push(int type, int slot, float x, float y, unsigned long long ns) {   /* platform.c pf_touch_push (pf_t0 = 0) */
  if (dr_ntev >= PF_NTEV) {
    if (type == 1) return;
    dr_ntev = PF_NTEV - 1;
  }
  float *r = dr_tev + 5 * dr_ntev++;
  r[0] = (float)type; r[1] = (float)slot; r[2] = x; r[3] = y; r[4] = (float)((double)ns * 1e-6);
}
static void dr_touch_event(int type, long fid, float x, float y, unsigned long long ns) {   /* platform.c pf_touch_event */
  int slot = dr_finger_slot(fid, type == 0);
  if (slot < 0) return;
  dr_touch_push(type, slot, x, y, ns);
  if (type >= 2) dr_fid[slot] = 0;
}
static void dr_sdl_touch(const DrEv *e, unsigned long long ns) {   /* SDL's finger events for one script event (header) */
  int id = e->a;
  if (id < 0 || id >= DR_NID) { fprintf(stderr, "draw: touch id %d out of range\n", id); exit(7); }
  float x = dr_cssw <= 1 ? 0.5f : (float)((double)e->x / (dr_cssw - 1));
  float y = dr_cssh <= 1 ? 0.5f : (float)((double)e->y / (dr_cssh - 1));
  long fid = id + 1;
  switch (e->b) {
  case 0: case 1:
    if (!dr_sdl_down[id]) { dr_sdl_down[id] = 1; dr_sdl_x[id] = x; dr_sdl_y[id] = y; dr_touch_event(0, fid, x, y, ns); break; }
    if (x == dr_sdl_x[id] && y == dr_sdl_y[id]) break;
    dr_sdl_x[id] = x; dr_sdl_y[id] = y; dr_touch_event(1, fid, x, y, ns); break;
  case 2:
    if (!dr_sdl_down[id]) break;
    if (x != dr_sdl_x[id] || y != dr_sdl_y[id]) dr_touch_event(1, fid, x, y, ns);
    dr_sdl_down[id] = 0; dr_touch_event(2, fid, x, y, ns); break;
  case 3:
    if (!dr_sdl_down[id]) break;
    dr_sdl_down[id] = 0; dr_touch_event(3, fid, dr_sdl_x[id], dr_sdl_y[id], ns); break;
  }
}
static void dr_dev_init(void) {
  if (dr_dinit) return;
  dr_dinit = 1;
  dr_key_ev = dr_evs("DRAW_KEYS", 3, &dr_nkey);
  dr_touch_ev = dr_evs("DRAW_TOUCH", 5, &dr_ntouch);
  dr_pad_ev = dr_evs("DRAW_PAD", 3, &dr_npad);
  dr_page_kv = dr_evs("DRAW_PAGE", 2, &dr_npage);
  dr_view_ev = dr_evs("DRAW_VIEW", 4, &dr_nview);
  { const char *s = getenv("DRAW_FOCUS"); int n = 0;
    if (s) for (const char *p = s; *p; p++) n += *p == ',';
    dr_focus_ev = calloc((size_t)n + 2, sizeof(DrEv)); if (!dr_focus_ev) exit(5); dr_nfocus = 0;
    if (s && *s) for (const char *p = s; *p; ) { dr_focus_ev[dr_nfocus++].f = atol(p); while (*p && *p != ',') p++; if (*p) p++; } }
  for (int i = 1; i < dr_nkey; i++) if (dr_key_ev[i].f < dr_key_ev[i-1].f) { fprintf(stderr, "draw: DRAW_KEYS not in frame order\n"); exit(7); }
  for (int i = 1; i < dr_ntouch; i++) if (dr_touch_ev[i].f < dr_touch_ev[i-1].f) { fprintf(stderr, "draw: DRAW_TOUCH not in frame order\n"); exit(7); }
  for (int i = 1; i < dr_npad; i++) if (dr_pad_ev[i].f < dr_pad_ev[i-1].f) { fprintf(stderr, "draw: DRAW_PAD not in frame order\n"); exit(7); }
  for (int i = 1; i < dr_nview; i++) if (dr_view_ev[i].f < dr_view_ev[i-1].f) { fprintf(stderr, "draw: DRAW_VIEW not in frame order\n"); exit(7); }
  for (int i = 1; i < dr_nfocus; i++) if (dr_focus_ev[i].f < dr_focus_ev[i-1].f) { fprintf(stderr, "draw: DRAW_FOCUS not in frame order\n"); exit(7); }
}
/* one pump's device work for frame F; NS_PREV / NS_NOW the clock at the previous pump and at this one */
static void dr_devices(long f, unsigned long long ns_prev, unsigned long long ns_now) {
  dr_dev_init(); dr_view_init();
  memset(dr_kdown, 0, sizeof dr_kdown); dr_flost = 0; dr_ntev = 0;
  memcpy(dr_pprev, dr_pb, DR_NBTN);
  for (; dr_iview < dr_nview && dr_view_ev[dr_iview].f <= f; dr_iview++) {
    const DrEv *e = &dr_view_ev[dr_iview];
    dr_pw = (int)lroundf(e->x * e->z); dr_ph = (int)lroundf(e->y * e->z); dr_dpr = e->z; dr_cssw = e->x; dr_cssh = e->y;
  }
  for (; dr_ifocus < dr_nfocus && dr_focus_ev[dr_ifocus].f <= f; dr_ifocus++)
    if (dr_focus_ev[dr_ifocus].f == f) {   /* platform.c FOCUS_LOST: keys / buttons released, the touch slots cleared */
      memset(dr_key, 0, sizeof dr_key); memset(dr_fid, 0, sizeof dr_fid); dr_touch_push(4, -1, 0, 0, ns_now); dr_flost = 1;
    }
  for (; dr_ikey < dr_nkey && dr_key_ev[dr_ikey].f <= f; dr_ikey++) {
    const DrEv *e = &dr_key_ev[dr_ikey];
    if (e->f < f || e->a < 0 || e->a >= SDL_SCANCODE_COUNT) continue;
    if (e->b) { dr_key[e->a] = 1; dr_kdown[e->a] = 1; } else dr_key[e->a] = 0;
  }
  for (; dr_itouch < dr_ntouch && dr_touch_ev[dr_itouch].f <= f; dr_itouch++)
    if (dr_touch_ev[dr_itouch].f == f) dr_sdl_touch(&dr_touch_ev[dr_itouch], ns_prev);
  for (; dr_ipad < dr_npad && dr_pad_ev[dr_ipad].f <= f; dr_ipad++) {
    const DrEv *e = &dr_pad_ev[dr_ipad];
    if (e->f == f && e->a >= 0 && e->a < DR_NBTN) dr_pb[e->a] = (unsigned char)e->b;
  }
  dr_axes[4] = dr_pb[16] ? 1.0f : 0.0f; dr_axes[5] = dr_pb[17] ? 1.0f : 0.0f;
}
int pf_focus_lost(void) { return dr_flost; }
int pf_touch_copy(float *out, int max) {    /* platform.c's: x y scaled to window pixels here */
  int n = dr_ntev < max ? dr_ntev : max;
  memcpy(out, dr_tev, sizeof(float) * 5 * n);
  for (int i = 0; i < n; i++) { out[5 * i + 2] *= (float)dr_pw; out[5 * i + 3] *= (float)dr_ph; }
  return n;
}
int pf_key_down(int sc) { return sc >= 0 && sc < SDL_SCANCODE_COUNT && dr_key[sc]; }
int pf_key_pressed(int sc) { return sc >= 0 && sc < SDL_SCANCODE_COUNT && dr_kdown[sc]; }
int pf_pad_count(void) { dr_dev_init(); return dr_npad > 0; }
int pf_pad_connected(int p) { dr_dev_init(); return p == 0 && dr_npad > 0; }
int pf_pad_down(int p, int b) { return p == 0 && b >= 0 && b < DR_NBTN && dr_pb[b]; }
int pf_pad_pressed(int p, int b) { return p == 0 && b >= 0 && b < DR_NBTN && dr_pb[b] && !dr_pprev[b]; }
float pf_pad_axis(int p, int a) { return p == 0 && a >= 0 && a < 6 ? dr_axes[a] : 0.0f; }

/* ---------------------------------------------------------------- page services (pwa.js's gamePage, from DRAW_PAGE) */
int pf_page_get(int k) {
  dr_dev_init();
  for (int i = dr_npage - 1; i >= 0; i--)   /* (the last write wins) */
    if (dr_page_kv[i].a == k) { int v = dr_page_kv[i].b; if (k == 1) dr_page_kv[i].b = 0; return v; }   /* code 1: one-shot (pwa.js) */
  return 0;
}
void pf_page_set(int k, int v) {
  printf("draw: page-set %ld %d %d\n", dr_calls, k, v); fflush(stdout);
  if ((k >= 10 && k <= 20) || (k >= 20000 && k < 20200) || (k >= 30 && k < 70)) {   /* pwa.js stores these; get reads them back */
    dr_dev_init();
    dr_page_kv = realloc(dr_page_kv, (size_t)(dr_npage + 1) * sizeof(DrEv)); if (!dr_page_kv) exit(5);
    memset(&dr_page_kv[dr_npage], 0, sizeof(DrEv)); dr_page_kv[dr_npage].a = k; dr_page_kv[dr_npage].b = v; dr_page_kv[dr_npage].f = dr_calls;
    dr_npage++;
  }
}
void pf_page_set_str(int k, const char *s) { printf("draw: page-set-str %ld %d %s\n", dr_calls, k, s ? s : ""); fflush(stdout); }

/* ---------------------------------------------------------------- the pump */
static float dr_raw_dt = 0;   /* the f32 this frame's pump wrote to f[11]: the audio rule's dt */
/* the stock pump, observed: its first call (the first %FRAME's poll, after startup) prints the cosmetic RNG's state there, the start
   state duel_look::CosRng takes ("draw: rng at start 0x..."); then the scripted devices of this frame (dr_devices). */
int pf_pump(float *f, float maxdt, int lock) {
  static int first = 1, page = -1;
  static double vt = 0;
  static unsigned long long prev = 0, ns_last = 0;
  unsigned long long ns_now;
  if (first) { first = 0; printf("draw: rng at start 0x%08x\n", rng_state); fflush(stdout); }
  if (page < 0) { const char *s = getenv("DRAW_DT"); page = s && !strcmp(s, "page"); }
  float ema = f[12];
  int r = sg_pf_pump(f, maxdt, lock);
  ns_now = (unsigned long long)(sg_now_ms() * 1e6);
  if (page) {   /* the frozen page's clock (DRAW_DT above); the stub's own pump still runs (its frame counter, the virtual ms) */
    static unsigned long long t0 = 0;
    if (!prev) { vt = 16.666667; t0 = prev = (unsigned long long)(vt + 0.5) * 1000000ull; }   /* the startup's browser frame: pf_init's pf_t0 = pf_tprev */
    vt += 16.666667;
    unsigned long long ns = (unsigned long long)(vt + 0.5) * 1000000ull;   /* Math.round of a positive vt, in SDL's ns */
    float raw = (ns - prev) * 1e-9f;                                        /* the first pump: 33 - 17 = 16 ms */
    prev = ns;
    f[11] = raw; f[9] = raw > maxdt ? maxdt : raw; f[10] = (ns - t0) * 1e-9f;
    f[12] = ema;
    if (raw > 0) f[12] = f[12] <= 0 ? 1.0f / raw : f[12] * 0.95f + 0.05f / raw;   /* platform.c's fps average (it skips a 0 dt) */
    ns_now = ns;
  }
  dr_raw_dt = f[11];
  dr_devices(dr_calls, dr_calls ? ns_last : 0, ns_now);
  ns_last = ns_now;
  f[7] = dr_axes[4]; f[8] = dr_axes[5];   /* (pad 0's axes into f[3..8], as platform.c; only the triggers ever move) */
  return r;
}

/* duel/hud-font/lhud-font.c's lhud_font with the same two files: that file uses #embed, which the host gcc (13) lacks, so the bytes
   come in through the assembler's .incbin (the stock stub returns none: no glyphs, the HUD streams stay empty natively) */
__asm__(".section .rodata\n.balign 4\ndr_lhud_atlas:\n.incbin \"duel/hud-font/atlas.r8\"\ndr_lhud_atlas_end:\n"
        ".balign 4\ndr_lhud_metrics:\n.incbin \"duel/hud-font/metrics.bin\"\ndr_lhud_metrics_end:\n.previous\n");
extern const unsigned char dr_lhud_atlas[], dr_lhud_atlas_end[], dr_lhud_metrics[], dr_lhud_metrics_end[];
const unsigned char *lhud_font(int k, int *n) {
  *n = k ? (int)(dr_lhud_metrics_end - dr_lhud_metrics) : (int)(dr_lhud_atlas_end - dr_lhud_atlas);
  return k ? dr_lhud_metrics : dr_lhud_atlas;
}

/* ---------------------------------------------------------------- the mixer's call stream */
static unsigned char *dr_cb = 0; static size_t dr_cbn = 0, dr_cbcap = 0; static unsigned dr_cbcalls = 0;   /* this frame's calls */
static int dr_loads[2 * 512]; static int dr_nloads = 0;
static void dr_cput(const void *p, size_t n) {
  if (dr_cbn + n > dr_cbcap) { dr_cbcap = (dr_cbn + n) * 2 + 4096; dr_cb = realloc(dr_cb, dr_cbcap); if (!dr_cb) exit(5); }
  memcpy(dr_cb + dr_cbn, p, n); dr_cbn += n;
}
static void dr_cop(unsigned char op) { dr_cput(&op, 1); dr_cbcalls++; }
static void dr_ci(int x) { dr_cput(&x, 4); }
static void dr_cf(float x) { dr_cput(&x, 4); }
int au_play(int s, float gain, float pan, float pitch, int loop, int bus) {
  int id = dr_real_au_play(s, gain, pan, pitch, loop, bus);
  dr_cop(1); dr_ci(s); dr_cf(gain); dr_cf(pan); dr_cf(pitch); dr_ci(loop); dr_ci(bus); dr_ci(id);
  return id;
}
void au_stop(int id, int fade) { dr_real_au_stop(id, fade); dr_cop(2); dr_ci(id); dr_ci(fade); }
void au_gain(int id, float g) { dr_real_au_gain(id, g); dr_cop(3); dr_ci(id); dr_cf(g); }
void au_set_volume(int bus, float v) { dr_real_au_set_volume(bus, v); dr_cop(4); dr_ci(bus); dr_cf(v); }
void au_load(int s, const float *src, int n) {
  dr_real_au_load(s, src, n);
  dr_cop(5); dr_ci(s); dr_ci(n);
  if (dr_nloads >= 512) { fprintf(stderr, "draw: more than 512 au_load calls\n"); exit(7); }
  dr_loads[2 * dr_nloads] = s; dr_loads[2 * dr_nloads + 1] = n; dr_nloads++;
}

/* ---------------------------------------------------------------- the keys (.bin and .au) */
typedef struct { int n; float *v; } DrMesh;
static DrMesh *dr_mesh = 0; static int dr_nmesh = 0, dr_mcap = 0;
static unsigned char *dr_used = 0; static int dr_ucap = 0;       /* meshes the keyed frames draw: only those are written */
typedef struct { unsigned char *want; long last; } DrList;       /* keyed frames (a bitmap) and the last one */
static DrList dr_bin = {0, -1}, dr_au = {0, -1};
static unsigned dr_frames = 0, dr_au_frames = 0, dr_au_calls = 0; static int dr_bin_done = 0, dr_au_done = 0, dr_started = 0;
static FILE *dr_tmp = 0, *dr_au_tmp = 0;                         /* the frames as they come (the meshes / loads go first in the file) */

int r_mesh_new(const float *v, int n) {
  if (dr_nmesh == dr_mcap) { dr_mcap = dr_mcap * 2 + 64; dr_mesh = realloc(dr_mesh, dr_mcap * sizeof(DrMesh)); if (!dr_mesh) exit(5); }
  dr_mesh[dr_nmesh].n = n;
  dr_mesh[dr_nmesh].v = malloc((size_t)n * 9 * sizeof(float) + 1);
  if (!dr_mesh[dr_nmesh].v) exit(5);
  memcpy(dr_mesh[dr_nmesh].v, v, (size_t)n * 9 * sizeof(float));
  return dr_nmesh++;
}

static void dr_parse(const char *env, const char *s, DrList *l) {   /* a frame list -> L; exit 7 on a malformed list */
  if (!s || !*s) { fprintf(stderr, "draw: %s unset\n", env); exit(7); }
  for (int pass = 0; pass < 2; pass++) {
    const char *p = s;
    while (*p) {
      char *e; long a = strtol(p, &e, 10), b = a, k = 1;
      if (e == p || a < 0) { fprintf(stderr, "draw: bad %s at '%s'\n", env, p); exit(7); }
      p = e;
      if (*p == '-') { b = strtol(p + 1, &e, 10); if (e == p + 1 || b < a) exit(7); p = e; }
      if (*p == '/') { k = strtol(p + 1, &e, 10); if (e == p + 1 || k < 1) exit(7); p = e; }
      if (*p == ',') p++; else if (*p) { fprintf(stderr, "draw: bad %s at '%s'\n", env, p); exit(7); }
      for (long f = a; f <= b; f += k) { if (pass) l->want[f] = 1; else if (f > l->last) l->last = f; }
    }
    if (!pass) { l->want = calloc((size_t)l->last + 1, 1); if (!l->want) exit(5); }
  }
}
static int dr_keyed(const DrList *l, long f) { return f <= l->last && l->want[f]; }

static void dr_put(FILE *t, const void *p, size_t n) { if (fwrite(p, 1, n, t) != n) exit(6); }
static void dr_u32(FILE *t, unsigned x) { dr_put(t, &x, 4); }
static void dr_arr(const float *v, int n) { dr_u32(dr_tmp, (unsigned)n); if (n > 0) dr_put(dr_tmp, v, (size_t)n * sizeof(float)); }

static unsigned dr_tick(void) {   /* ENGINE::*TICK* (a fixnum; time.lisp) */
  static cl_object sym = 0;
  if (!sym) sym = ecl_make_symbol("*TICK*", "ENGINE");
  return (unsigned)ecl_fixnum(ecl_symbol_value(sym));
}

static FILE *dr_open(const char *out) {
  FILE *f;
  if (!out || !*out) { fprintf(stderr, "draw: DRAW_OUT unset\n"); exit(7); }
  f = fopen(out, "wb"); if (!f) { fprintf(stderr, "draw: cannot write %s\n", out); exit(6); }
  return f;
}
static void dr_copy(FILE *tmp, FILE *f) {   /* TMP's frames after F's head, then both closed */
  static char buf[1 << 16]; size_t k;
  rewind(tmp);
  while ((k = fread(buf, 1, sizeof buf, tmp)) > 0) if (fwrite(buf, 1, k, f) != k) exit(6);
  if (fclose(f)) exit(6);
  fclose(tmp);
}
static void dr_write(void) {
  const char *out = getenv("DRAW_OUT"); FILE *f = dr_open(out);
  unsigned nused = 0;
  dr_view_init();
  for (int i = 0; i < dr_nmesh && i < dr_ucap; i++) nused += dr_used[i];
  fwrite("SDDRW1\0\0", 1, 8, f);
  { unsigned h[4] = { (unsigned)dr_bw, (unsigned)dr_bh, nused, dr_frames }; fwrite(h, 4, 4, f); }
  for (int i = 0; i < dr_nmesh && i < dr_ucap; i++) {
    if (!dr_used[i]) continue;
    unsigned h[2] = { (unsigned)i, (unsigned)dr_mesh[i].n * 9 }; fwrite(h, 4, 2, f);
    fwrite(dr_mesh[i].v, sizeof(float), (size_t)dr_mesh[i].n * 9, f);
  }
  dr_copy(dr_tmp, f);
  printf("draw: %d meshes made, %u drawn, %u frames -> %s\n", dr_nmesh, nused, dr_frames, out); fflush(stdout);
}
static void dr_au_write(void) {
  const char *out = getenv("DRAW_AU"); FILE *f = dr_open(out);
  fwrite("SDAU1\0\0\0", 1, 8, f);
  { unsigned h[4] = { AU_RATE, AU_CHUNK, (unsigned)dr_nloads, dr_au_frames }; fwrite(h, 4, 4, f); }
  fwrite(dr_loads, 4, (size_t)dr_nloads * 2, f);
  dr_copy(dr_au_tmp, f);
  printf("draw: au %u frames, %u calls, %d loads -> %s\n", dr_au_frames, dr_au_calls, dr_nloads, out); fflush(stdout);
}

/* after r_frame F: its calls (if keyed), the audio rule's mix (always: the voices move on), its PCM (if keyed) */
static void dr_audio(long fr) {
  static float buf[AU_CHUNK * 2];
  int keyed = !dr_au_done && dr_au_tmp && dr_keyed(&dr_au, fr);
  int n = (int)lround((double)dr_raw_dt * 48000.0), left = n;
  if (keyed) {
    dr_u32(dr_au_tmp, (unsigned)fr); dr_u32(dr_au_tmp, dr_cbcalls); if (dr_cbn) dr_put(dr_au_tmp, dr_cb, dr_cbn);
    dr_u32(dr_au_tmp, (unsigned)n);
    dr_au_calls += dr_cbcalls;
  }
  dr_cbn = 0; dr_cbcalls = 0;
  while (left > 0) {
    int k = left < AU_CHUNK ? left : AU_CHUNK;
    au_mix(buf, k);
    if (keyed) dr_put(dr_au_tmp, buf, (size_t)k * 2 * sizeof(float));
    left -= k;
  }
  if (keyed) dr_au_frames++;
  if (dr_au_tmp && !dr_au_done && fr == dr_au.last) { dr_au_write(); dr_au_done = 1; }
}

int r_frame(const float *fu, const float *rp, const float *dq, int n, const float *fxa, int nfa, const float *fxb, int nfb,
            const float *ui, int nui, const float *fxt, int nft, const float *hud, int nhud, const float *hudb, int nhudb) {
  long fr = dr_calls;
  if (!dr_started) {
    const char *au = getenv("DRAW_AU"), *auf = getenv("DRAW_AU_FRAMES");
    dr_started = 1;
    dr_parse("DRAW_FRAMES", getenv("DRAW_FRAMES"), &dr_bin);
    dr_tmp = tmpfile(); if (!dr_tmp) exit(6);
    if (au && *au) { dr_parse("DRAW_AU_FRAMES", auf && *auf ? auf : getenv("DRAW_FRAMES"), &dr_au); dr_au_tmp = tmpfile(); if (!dr_au_tmp) exit(6); }
    else dr_au_done = 1;
  }
  if (!dr_bin_done && dr_keyed(&dr_bin, fr)) {
    dr_u32(dr_tmp, (unsigned)fr); dr_u32(dr_tmp, dr_tick()); dr_u32(dr_tmp, rng_state);
    dr_arr(fu, 160); dr_arr(rp, 30); dr_arr(dq, n * 32);
    for (int i = 0; i < n; i++) {
      int id = (int)dq[32 * i + 23];
      if (id >= dr_ucap) { int nc = id * 2 + 64; dr_used = realloc(dr_used, nc); if (!dr_used) exit(5); memset(dr_used + dr_ucap, 0, nc - dr_ucap); dr_ucap = nc; }
      if (id >= 0) dr_used[id] = 1;
    }
    dr_arr(fxa, nfa); dr_arr(fxb, nfb); dr_arr(ui, nui); dr_arr(fxt, nft); dr_arr(hud, nhud); dr_arr(hudb, nhudb);
    dr_frames++;
    if (fr == dr_bin.last) { dr_write(); dr_bin_done = 1; }
  }
  dr_audio(fr);
  dr_calls++;
  if (dr_bin_done && dr_au_done && !getenv("DRAW_DONE")) setenv("DRAW_DONE", "1", 1);
  return n;
}
