// Headless test driver (no deps; Node >= 22 for global WebSocket).
//   node tools/run.mjs dist/NAME [--secs N] [--shot out.png] [--script steps.json] [--size 1280x720]
// Serves the dist dir, runs it in headless Chrome (SwiftShader WebGPU), streams console
// output to stdout, optionally replays scripted input and saves a screenshot at the end.
// steps.json: [{"at":1.0,"key":"KeyJ","down":true}, {"at":1.1,"key":"KeyJ","down":false},
//              {"at":2,"shot":"mid.png"}, {"at":2.5,"eval":"Module._foo()"}, {"at":3,"size":"800x450"} ...]
// --fixed-dt MS: virtual clock (deterministic frames and frozen stills). performance.now / Date.now read a
//   clock that advances exactly MS per animation frame; "at" and --secs are then VIRTUAL seconds: before each
//   step the page is held at that time (no frame runs), the step is applied, then it resumes. The same binary
//   and script give byte-identical screenshots; --timeout SEC (default 900) bounds the wall time. The clock starts with the
//   first frame after the page's GPU device exists (Module.preinitializedWebGPUDevice, engine/web/shell.html). cancelAnimationFrame is
//   wrapped with it: a cancel reaches a callback the hold re-queued.
// --mobile [--dpr N]: a phone: device pixel ratio N (default 3), mobile viewport, touch emulation ((pointer: coarse)),
//   kept through "size" steps. Touch steps: {"at":1,"touch":"start","x":100,"y":700,"id":0} (CSS px; "move", "end",
//   "cancel" likewise; several ids = several fingers) -> Input.dispatchTouchEvent (the page sees touch pointer events).
// Exit code 1 on JS exceptions, on a request for a file the dist does not have (a 404: a page still naming a removed file), except the data/manifest.json probe (BEVY_PORT §7.3), on
// WebGPU validation errors / failed pipelines (the WGSL smoke test), and when the
// startup heap (the engine's `startup: heap N MB` line) is over --max-heap MB (default 128 since 2026-12-20, the user: 「可以超過上限」, DEVLOG §929: the Artifact with data/ starts at 121.1 MB; 116.6 since M6, the Rust page's gate: M4b-R2,
// 112.6 + 4; the frozen Lisp page's 110 before, docs/engine/ARCHITECTURE.md "Runtime model": a 359 MB heap from the build's #n= constants
// went unnoticed until the user felt hitches, 2026-10-26; the tools that still run the frozen page pass --max-heap 110).
// Exit code 3, the stall guard (ruling M6-R12, docs/bevy/M6_NOTES.md §4): at a --fixed-dt run's end, a page that counts its browser
//   frames and its rendered ones (`Module._raf_frames()`, `Module._frames_done()`: the Rust page) must not have rendered more than
//   STALL_GAP frames fewer than its rAF loop counted, else it prints `stall: N rAF frames, M frames done` and exits 3 (an exit 1
//   failure wins). That is M5's phone early end (M5_NOTES §10.10 item 3): the page's updates stopped while its own rAF loop moved this
//   clock to --secs. A page without the exports (the frozen page) or one that printed `engine fatal` (a loud stop) is not checked.
//   RUN_FRAMES=1 also samples both counters every 10 s of wall time while a --fixed-dt run waits (`[run] frames at T s: ..`): where a
//   gap opens, and whether it closes again.
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path';
import { spawn } from 'node:child_process';

const a = process.argv.slice(2), dir = path.resolve(a[0] || 'dist/game');
const opt = (k, d) => { const i = a.indexOf(k); return i >= 0 ? a[i + 1] : d; };
const secs = +opt('--secs', 8), shot = opt('--shot'), script = opt('--script');
const fixed = opt('--fixed-dt') ? +opt('--fixed-dt') : 0, wallMax = +opt('--timeout', 900), maxHeap = +opt('--max-heap', 128);
const [W, H] = opt('--size', '1280x720').split('x').map(Number);
const mobile = a.includes('--mobile'), dpr = +opt('--dpr', mobile ? 3 : 1);
const metrics = (width, height) => send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: dpr, mobile });
const steps = script ? JSON.parse(fs.readFileSync(script, 'utf8')).sort((x, y) => x.at - y.at) : [];
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.data': 'application/octet-stream', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.json': 'application/json', '.webmanifest': 'application/manifest+json' };

const srv = http.createServer((q, r) => {
  const f = path.join(dir, decodeURIComponent(q.url.split('?')[0]).replace(/^\/$/, '/index.html'));
  fs.readFile(f, (e, b) => { if (e) { const probe = q.url.split('?')[0] === '/data/manifest.json'; console.log(`[run] 404 ${q.url}${probe ? ' (the page\'s data/ probe: no data/, the embedded copy)' : ''}`); failed ||= !probe; r.writeHead(404); r.end(); } else { r.writeHead(200, { 'content-type': types[path.extname(f)] || 'application/octet-stream' }); r.end(b); } });
}).listen(0);
const port = srv.address().port;
const udd = fs.mkdtempSync('/tmp/claude-1000/chrome-');
const chrome = spawn(process.env.CHROME_BIN || 'google-chrome', ['--headless=new', '--no-sandbox', '--remote-debugging-port=0',   // Chrome picks a free port (DevToolsActivePort): parallel runs never share one
  `--user-data-dir=${udd}`, ...(process.env.CHROME_FLAGS ? process.env.CHROME_FLAGS.split(' ') : '--enable-unsafe-webgpu --enable-features=Vulkan --use-vulkan=swiftshader --use-webgpu-adapter=swiftshader --use-angle=vulkan --enable-unsafe-swiftshader'.split(' ')), '--autoplay-policy=no-user-gesture-required', '--mute-audio',   // headless=new still plays through the speakers; the sim never reads audio
  `--window-size=${W},${H}`, ...(process.env.CHROME_LOG ? ['--enable-logging=stderr', '--v=0'] : []), 'about:blank'], { stdio: ['ignore', 'ignore', process.env.CHROME_LOG ? 'inherit' : 'ignore'] });

const sleep = ms => new Promise(r => setTimeout(r, ms));
let ws, id = 0; const pending = new Map();
const send = (method, params = {}) => new Promise(res => { const i = ++id; pending.set(i, res); ws.send(JSON.stringify({ id: i, method, params })); });
const done = code => { chrome.once('exit', () => { spawn('sh', ['-c', `sleep 3; rm -rf '${udd}'`], { detached: true, stdio: 'ignore' }).unref(); process.exit(code); }); chrome.kill('SIGKILL'); srv.close(); };
for (const sig of ['SIGINT', 'SIGTERM']) process.on(sig, () => done(130));   // e.g. `timeout` — never orphan Chrome
let failed = false;
// a passing run's gap is the frames before the renderer was ready (7-11 in M5's runs, M6_NOTES §4); a stall's is thousands
const STALL_GAP = 120;
let loudStop = false;

for (let i = 0; ; i++) {
  try { const dport = fs.readFileSync(`${udd}/DevToolsActivePort`, 'utf8').split('\n')[0]; const t = await (await fetch(`http://127.0.0.1:${dport}/json`)).json(); const p = t.find(x => x.type === 'page'); if (p) { ws = new WebSocket(p.webSocketDebuggerUrl); break; } } catch {}
  if (i > 100) { console.error('chrome did not start'); done(2); } await sleep(100);
}
await new Promise(r => ws.onopen = r);
ws.onmessage = m => {
  const d = JSON.parse(m.data);
  if (d.id && pending.has(d.id)) { pending.get(d.id)(d.result ?? d.error); pending.delete(d.id); return; }
  const gpuErr = t => /WebGPU:|render: pipeline .* failed/.test(t) && (failed = true);
  if (d.method === 'Runtime.consoleAPICalled') { const t = d.params.args.map(x => x.value ?? x.description).join(' '); console.log(t); gpuErr(t); if (t.startsWith('engine fatal')) loudStop = true;
    if (t.startsWith('startup: heap')) { console.log(`[run] startup done ${wall().toFixed(2)} s after navigation`);
      const mb = parseFloat(t.slice(14)); if (mb > maxHeap) { failed = true; console.log(`[run] HEAP OVER BUDGET: ${mb} MB > ${maxHeap} MB`); } } }
  if (d.method === 'Log.entryAdded' && d.params.entry.level !== 'verbose') { console.log(`[browser ${d.params.entry.level}]`, d.params.entry.text); gpuErr(d.params.entry.text); }
  if (d.method === 'Runtime.exceptionThrown') { failed = true; console.log('EXCEPTION:', d.params.exceptionDetails.exception?.description || d.params.exceptionDetails.text); }
};
await send('Runtime.enable'); await send('Page.enable'); await send('Log.enable');
await metrics(W, H);
if (mobile) await send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });
await send('Emulation.setFocusEmulationEnabled', { enabled: true });   // parallel headless runs must not lose focus (the games pause)
// virtual clock: rAF callbacks advance it by DT; __hold(t) stops it at t (the frame loop idles, nothing is drawn)
if (fixed) await send('Page.addScriptToEvaluateOnNewDocument', { source: `(() => {
  const DT = ${fixed}, raf = window.requestAnimationFrame.bind(window), caf = window.cancelAnimationFrame.bind(window), d0 = 1.75e12;
  let vt = 0, hold = 0, last = -1, idle = 0, held = true, busy = false, nh = 0;
  const live = new Map();   // our handle -> the browser's id of its pending callback (re-queued while the clock is held)
  performance.now = () => vt; Date.now = () => d0 + Math.round(vt);
  window.__settle = async () => {   // the GPU finished every submitted frame, then 2 more browser frames
    const d = window.Module && Module.preinitializedWebGPUDevice; if (d) await d.queue.onSubmittedWorkDone();
    for (let i = 0; i < 2; i++) await new Promise(r => raf(r));
  };
  window.__vt = () => vt; window.__hold = t => { if (t * 1000 !== hold) idle = 0; hold = t * 1000; return vt + DT > hold + 1e-6 && idle >= 3; };
  window.requestAnimationFrame = cb => { const h = ++nh; live.set(h, raf(function tick(ts) {   // one step per browser frame, shared by every rAF user
    // a frame waits until the GPU finished the previous one: SDL skips drawing a frame whose swapchain
    // texture is not ready, and the canvas would then show an older frame than the state
    // no frame runs (and the clock stays) until the page's GPU device exists: the device arrives after a wall-time race, and
    // the frames main.c waited for it shifted the whole game against the script's virtual times (R0, REFACTOR_2026-11 §10.2)
    const nodev = !(window.Module && Module.preinitializedWebGPUDevice);
    if (ts !== last) { last = ts; held = nodev || busy || vt + DT > hold + 1e-6; if (held) idle += !busy && !nodev; else vt += DT; }
    if (held) { live.set(h, raf(tick)); return; }
    live.delete(h);
    cb(vt);
    const d = window.Module && Module.preinitializedWebGPUDevice;
    if (d && !busy) { busy = true; d.queue.onSubmittedWorkDone().then(() => { busy = false; }); }
  })); return h; };
  // a cancel reaches the callback however often the hold re-queued it (winit cancels and re-requests its frame on an event: without
  // this its stale callback lived on, one more Bevy update per frame per script step; M3A_NOTES §11). The frozen page never cancels.
  window.cancelAnimationFrame = h => { if (live.has(h)) { caf(live.get(h)); live.delete(h); } };
})();` });
// RUN_STORAGE=FILE: a JSON object of localStorage items put in place before the page's own scripts run (a run started from another
// run's saved data; each run's profile and origin are fresh); an item the page has set since is kept
if (process.env.RUN_STORAGE) await send('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const s = ${fs.readFileSync(process.env.RUN_STORAGE, 'utf8')};
  for (const k in s) if (localStorage.getItem(k) === null) localStorage.setItem(k, s[k]); })();` });
await send('Page.navigate', { url: `http://127.0.0.1:${port}/index.html${process.env.RUN_QUERY || ''}` });   // RUN_QUERY: e.g. ?msaa=off (the Bevy M0a page's switches)
const t0 = Date.now(), wall = () => (Date.now() - t0) / 1000;
const vnow = async () => (await send('Runtime.evaluate', { expression: 'window.__vt ? __vt() / 1000 : -1', returnByValue: true })).result?.value ?? -1;
const held = async t => (await send('Runtime.evaluate', { expression: `!!window.__hold && __hold(${t})`, returnByValue: true })).result?.value;
let traced = 0;
const traceFrames = async () => {   // RUN_FRAMES's sample (the stall guard's counters mid-run)
  const r = (await send('Runtime.evaluate', { returnByValue: true, expression: 'window.__vt && window.Module && typeof Module._raf_frames === "function" ? [__vt() / 1000, Module._raf_frames(), Module._frames_done()] : null' })).result?.value;
  if (r) console.log(`[run] frames at ${r[0].toFixed(2)} s: ${r[1]} rAF, ${r[2]} done`);
};
const waitUntil = async t => {       // wall mode: sleep; fixed mode: hold the page at virtual time T and wait for it
  if (!fixed) { while (wall() < t) await sleep(10); return; }
  while (!await held(t)) {           // (re)sent every poll: the first ones may hit about:blank
    if (process.env.RUN_FRAMES && wall() - traced >= 10) { traced = wall(); await traceFrames(); }
    if (wall() > wallMax) { console.log(`[run] TIMEOUT at virtual ${(await vnow()).toFixed(2)} s`); failed = true; return; }
    await sleep(20);
  }
  await send('Runtime.evaluate', { expression: '__settle()', awaitPromise: true });
};
const save = async f => { const r = await send('Page.captureScreenshot', { format: 'png' }); fs.writeFileSync(f, Buffer.from(r.data, 'base64')); console.log(`[run] screenshot ${f} @${(fixed ? await vnow() : wall()).toFixed(fixed ? 3 : 1)}s${fixed ? ' (virtual)' : ''}`); };
// numpad: code Numpad0..9 / NumpadEnter / NumpadAdd ... with the numpad virtual key codes and location 3
const numpad = { ...Object.fromEntries([...'0123456789'].map((d, i) => ['Numpad' + d, 96 + i])), NumpadEnter: 13, NumpadAdd: 107,
  NumpadSubtract: 109, NumpadMultiply: 106, NumpadDivide: 111, NumpadDecimal: 110 };
const keyEv = (key, down) => send('Input.dispatchKeyEvent', { type: down ? 'keyDown' : 'keyUp', code: key, key: key.replace(/^Key/, '').toLowerCase(), windowsVirtualKeyCode: key.startsWith('Key') ? key.charCodeAt(3) : ({ Space: 32, ShiftLeft: 16, Enter: 13, Escape: 27, Tab: 9, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, ...numpad }[key] || 0), ...(key in numpad ? { location: 3 } : {}) });
const fingers = new Map();
for (const s of steps) {
  await waitUntil(s.at);
  if (s.key) await keyEv(s.key, s.down !== false);
  if (s.mouse) await send('Input.dispatchMouseEvent', { type: s.mouse, x: s.x ?? W / 2, y: s.y ?? H / 2, button: s.button || 'left', clickCount: 1 });
  if (s.size) { const [w, h] = s.size.split('x').map(Number); await metrics(w, h); }
  if (s.touch) {                     // the active points after this change (CDP: one event per changed point)
    const id = s.id ?? 0;
    if (s.touch === 'start' || s.touch === 'move') fingers.set(id, { x: s.x, y: s.y, id }); else fingers.delete(id);
    const type = { start: 'touchStart', move: 'touchMove', end: 'touchEnd', cancel: 'touchCancel' }[s.touch];
    await send('Input.dispatchTouchEvent', { type, touchPoints: [...fingers.values()] });
  }
  if (s.eval) { const r = await send('Runtime.evaluate', { expression: s.eval, returnByValue: true }); console.log('[eval]', JSON.stringify(r.result?.value)); }
  if (s.shot) await save(s.shot);
}
await waitUntil(secs);
if (shot) await save(shot);
const fps = await send('Runtime.evaluate', { expression: 'document.getElementById("status")?.textContent', returnByValue: true });
if (fps.result?.value) console.log('[run] status:', fps.result.value);
let stall = false;
if (fixed && !loudStop) {
  const r = (await send('Runtime.evaluate', { returnByValue: true, expression: `(m => m && typeof m._raf_frames === 'function' && typeof m._frames_done === 'function'
    ? [m._raf_frames(), m._frames_done(), document.visibilityState, document.hasFocus(), innerWidth + 'x' + innerHeight,
       (c => c ? [c.x, c.y, c.width, c.height].map(Math.round).join(' ') : '-')(document.getElementById('bevy')?.getBoundingClientRect())]
    : null)(window.Module)` })).result?.value;
  if (r) {
    console.log(`[run] frames: ${r[0]} rAF, ${r[1]} done (visibility ${r[2]}, focus ${r[3]}, viewport ${r[4]}, canvas ${r[5]})`);
    if (r[0] - r[1] > STALL_GAP) { stall = true; console.log(`stall: ${r[0]} rAF frames, ${r[1]} frames done`); }
  }
}
done(failed ? 1 : stall ? 3 : 0);
