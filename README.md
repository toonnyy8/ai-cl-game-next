# SOUL DUEL NEXT

（2026-10-29 起改名，之前叫 SOUL DUEL；程式碼和文件裡的 SOUL DUEL 指的是同一款遊戲。）

1 對 1 的 3D 競技場格鬥遊戲，玩法參考《BLEACH: Rebirth of Souls》，角色取自《千年血戰篇》（TYBW）。整款遊戲用 Rust 寫成（`rs/`，遊戲引擎是 Bevy），編成 WebAssembly 在瀏覽器裡執行，畫面透過 Bevy 自己的算圖走 WebGPU。所有模型、動作、特效、字形、音效和配樂都是程式依 `rs/duel-data/data/` 的資料產生的，整個專案沒有任何美術或音訊素材檔。

遊戲原本用 Common Lisp 寫成（ECL 編成 C、Emscripten 編成 WebAssembly、SDL3 的 SDL_GPU 繪圖），2026-11-26 起逐行移植到 Rust + Bevy，模擬、畫面與聲音和凍結的 Lisp 版逐位元比對過（[docs/bevy/BEVY_PORT.md](docs/bevy/BEVY_PORT.md)）；網頁版另外套用了使用者裁決要修的幾個 Lisp 錯誤（[docs/bevy/DIVERGENCES.md](docs/bevy/DIVERGENCES.md) §1），其餘玩起來和 Lisp 版相同；Lisp 版的程式碼、引擎和工具都保存在分支 `lisp-archive`。

**線上試玩：<https://toonnyy8.github.io/ai-cl-game-next/>**（電腦用 Chrome／Edge；手機直拿可以單手玩，也能「加到主畫面」當 App 離線開）。完整的遊戲說明在遊戲內的 MANUAL，原始檔是 [rs/duel-app/web/manual.html](rs/duel-app/web/manual.html)。

![劍八開卍解的演出：全身染紅的鬼神型態](docs/duel/readme/ken-bankai.png)

截圖由無頭 Chrome（SwiftShader 軟體算圖）在 1280×720 下自動拍攝。

這是**非商業的同人練習作品**（fan study）：角色與招式名稱應使用者要求使用，沒有使用原作動畫或遊戲的任何素材。

## 角色

目前可玩的六名角色（山本、露琪亞、利捷都已用核心系統重做回歸；千手丸的程式碼在封存分支 `retired-kits`），每人有自己的招式表、覺醒型態、角色量表、覺醒演出和電腦 AI。

| 角色 | 打法 | 覺醒 |
|---|---|---|
| 更木劍八 | 吃招換招、越打越強的血戰狂人 | 呑め、野晒（一杯 片手 → 二杯 両手 → 三杯 飲み干せ）；三杯且魂魄剩 4 顆以下時，可以拿魂魄換卍解 |
| 黑崎一護 | 雙刀近身猛攻 | 血鎖の一護（KESSA），帶著分身圍毆 |
| 檜佐木修兵 | 始解風死：鎖鏈連著兩把鐮刀，2–6 公尺最強，風車擋飛行道具 | 卍解・風死絞縄：遠距靠鏈尖命中，首掛把兩人綁在一起 |
| 山本元柳斎重國 | 始解流刃若火：NS 以外的攻擊累積炎熱量表，NS 花熱量換強化；量表滿了進入爆炎，招式全面變強但持續扣血（最低留 1） | 卍解・殘火の太刀：東／西／南三種指針，湊齊三個標記後短暫進入最強的「北」·天地灰盡 |
| 朽木露琪亞 | 始解袖白雪：SP 打中會在對手身上結霜（變慢），J 接 SP 引爆霜；三個指針是鬼道、斬術、斬魄刀 | 絕對零度：自己越冷 SP 越強、走得越慢，降到 −273 度進入卍解・白霞罸 |
| 利捷・巴羅 | 瞬間命中的遠距狙擊手，花子彈強化招式；被逼近靠槍鬥和重揮脫身 | 左眼睜開三次後才能覺醒成八翼的神之裁決；覺醒中爆氣變成梟頭 |

設計與數值的正本是 [docs/duel/DUEL_DESIGN.md](docs/duel/DUEL_DESIGN.md)，每個角色另有自己的設計文件（[docs/README.md](docs/README.md) 有索引）。

## 模式

| 模式 | 內容 |
|---|---|
| VS CPU | 對電腦，難度 EASY／NORMAL／HARD。電腦預設會學習你的習慣（見下方） |
| PRACTICE | 對假人練習：假人可以站著、全防、被打中後才防、交給電腦，或在硬直結束時用 J1 反擊；可以鎖血、量表無限 |
| VS PLAYER | 兩人同機對戰（鍵盤左右兩半，或兩支手把） |
| CPU VS CPU | 看兩個電腦對打 |

## 規則速覽

- **勝負**：每人有 1300 點靈子（Reishi，血）和 9 顆魂魄（Konpaku，命），魂魄打光就輸，一場最長 300 秒。一般攻擊只扣靈子；要削魂魄只有兩種方法：對手靈子低於 30%（紅血）時用 **Kikon** 一次取走 2 顆（覺醒後 3 顆），或把靈子打到 0 的 **Soul Break**。
- **猜拳**：防禦 > J > I（抓技 Breaker）> 防禦。J 是快的輕攻擊，K 是慢而遠的重攻擊，J／K 組成最多三段的連段（J／K 之間最多換一次）。
- **步法**：Step、跑步，以及花瞬步量表瞬移到對手背後的 Hoho；抓準時機是完美 Hoho，觸發慢動作反擊。
- **量表**：靈壓 REIATSU（SP1／SP2 用，依招式種類與連段數回復）、瞬步 FLASH STEP（Hoho 與三種爆氣）、覺醒 AWAKEN（滿了按 P 覺醒）、防禦量表（扣光就 GUARD CRUSH），再加上每個角色自己的量表。
- **爆氣**：白色 SOUL REVERSE、藍色 BURST REVERSE（被連段時脫身）、橙色 CHAIN REVERSE（自己的連段打中後接下去），依狀態自動決定。

## 操作

移動是相對於對手的：往前就是朝對手，左右是繞著對手走。按鍵都可以在 CONTROLS 畫面自訂。

| 動作 | P1 鍵盤 | P2 鍵盤 | 手把 |
|---|---|---|---|
| 移動 | W A S D | 方向鍵 | 左搖桿／十字鍵 |
| J 輕攻擊／K 重攻擊／L 招牌技 | J／K／L | 數字鍵 1／2／3 | X／Y／B |
| U 防禦（按住）／I 抓技 Breaker | U／I | 數字鍵 4／5 | LB／RB |
| O Kikon 突進（按住＝Kikon） | O | 數字鍵 6 | RT |
| Step（按住＝跑） | Space | 數字鍵 0 | A |
| SP1／SP2／Hoho／爆氣 | Shift＋K／L／Space／J | Enter＋2／3／0／1 | LT＋Y／B／A／X |
| 覺醒 | P | 數字鍵 + | Back，或 LS＋RS |
| 暫停 | Esc | Esc | Start |

**手機**：直拿時自動變成單手模式。畫面右側是圓鈕，下半部是手勢區：點下半塊是 J、點上半塊是 K、按著不動是防禦、拖曳移動、撥動是 Step，往上撥是 Hoho。SETTINGS 可以切換慣用手、觸控靈敏度和 J／K 的分界。

**輔助**：SETTINGS 裡的 AUTO GUARD、AUTO COMBO、AUTO BREAK 會替新手防禦、接連段、破防。

## 會學習的電腦

2026-12-23 起每個電腦角色都用同一套 AI（[rs/duel-sim/src/cpu/one.rs](rs/duel-sim/src/cpu/one.rs)，[docs/duel/DUEL_AI_ONE.md](docs/duel/DUEL_AI_ONE.md)）：照基本打法打，同時用真正的遊戲模擬往前演練約一秒，有更好的選擇就改；它不讀你的按鍵，有反應延遲。LEARNING CPU 暫停到下一階段。以下是它取代的舊做法：核心系統角色的電腦由 [rs/duel-sim/src/cpu/core_ai.rs](rs/duel-sim/src/cpu/core_ai.rs)（模糊規則）加上遊戲中的 MCTS（[rs/duel-sim/src/cpu/mcts_lite.rs](rs/duel-sim/src/cpu/mcts_lite.rs)、[rs/duel-sim/src/cpu/mcts.rs](rs/duel-sim/src/cpu/mcts.rs)）組成，風格是用 dream-rsi 在原生模擬裡搜尋出來的（[docs/guides/DREAM_RSI.zh-TW.md](docs/guides/DREAM_RSI.zh-TW.md)）。HARD 的一護對劍八會在 VS CPU 裡依每場結果小幅修正自己的打法選擇表（SETTINGS 的 LEARNING CPU，RESET LEARNING 可以清掉，存在瀏覽器裡）；它不讀你的按鍵，有反應延遲。細節在 [docs/duel/DUEL_AI_MCTS.md](docs/duel/DUEL_AI_MCTS.md) 與 [docs/duel/DUEL_AI_STRATEGY.md](docs/duel/DUEL_AI_STRATEGY.md)。

## 建置與執行

需要的工具鏈見下方「需求」。

```sh
tools/port/build-web.sh duel-app dist/rs-release release   # 建出 dist/rs-release/
python3 -m http.server -d dist/rs-release 8000             # 用 Chrome 開 http://localhost:8000/
```

`dist/rs-release/` 是可以直接放到任何靜態伺服器的完整網站：`index.html`、`index.js`、`index.gzip.wasm`（約 11 MB，頁面載入的是這份壓縮版；解壓後的 `index.wasm` 約 41 MB，含 HUD 的文字圖集）、說明書、PWA 的 manifest、service worker 和圖示。直接用 `file://` 開不行，瀏覽器不讓頁面這樣載入 wasm。第一次點擊或按鍵之後才會有聲音（瀏覽器的自動播放限制）。`tools/deploy-pages.sh` 把它發佈到 `gh-pages` 分支，也就是上面的線上版。

`build-web.sh` 的第三個參數是 `release`（預設，最佳化後再跑 `wasm-opt -Oz`）或 `web-dev`（快速、不最佳化，改完程式後幾秒就能重建）。網址參數 `?view` 會開美術檢視器（動作逐格、轉台、鏡頭），`?lisp` 關掉使用者對移植版 Lisp 錯誤的修正、照凍結版的行為玩。

## 測試

模擬是決定性的：固定 60 Hz 步長、所有輸入（鍵盤、觸控、手把、電腦）都走虛擬手把、亂數只在模擬步驟裡取。同一份 Rust 原始碼也編成原生程式，和瀏覽器裡的 wasm 逐位元一致，所以可以用固定種子的電腦對戰和輸入軌跡把關。

```sh
cd rs
cargo test --workspace --release                    # 主機測試；比對標準答案的測試讀 ORACLE（預設 build/oracle），ORACLE=none 會跳過它們並註明
cargo clippy --workspace --all-targets --release -- -D warnings
cargo build --release -p duel-tools
cd ..
rs/target/release/duel-tools cvc --check docs/bevy/cvc-tag.txt   # 固定種子的電腦對戰紀錄與參考檔逐行相同
tools/port/replay-gate.sh                           # 凍結版錄下的輸入軌跡逐位元重播
tools/port/page-smoke.sh dist/rs-release            # 無頭 Chrome 的頁面冒煙測試，啟動記憶體超過 116.6 MB 也算失敗
python3 tools/port/stills.py --base dist/rs-base --rust dist/rs-release   # 改動前後的畫面定格逐位元組相同
```

標準答案（`build/oracle`）是凍結的 Lisp 版錄下的軌跡、畫面與頁面紀錄，不進 git；取得方式見 [docs/bevy/M6_NOTES.md](docs/bevy/M6_NOTES.md) §1。移植後使用者要求的改動用 Rust 對 Rust 的基準把關（[docs/bevy/ref/README.md](docs/bevy/ref/README.md)）。

`tools/run.mjs` 不需要安裝任何套件：它起一個小 HTTP 伺服器，用 DevTools 協定開無頭 Chrome（WebGPU 走 SwiftShader），把 console 輸出轉到終端機，照腳本在指定時間送出按鍵、觸控、`eval` 並拍截圖；頁面丟出 JS 例外時結束碼是 1。瀏覽器腳本由 `python3 tests/scripts/duel.py` 產生，腳本透過 `Module._debug_cmd(n)` 跳到指定情境。除錯指令在 [docs/duel/DUEL_GAMEPLAY.md](docs/duel/DUEL_GAMEPLAY.md)，每一關的指令與通過標準在 [AGENTS.md](AGENTS.md)「Tests and gates」，怎麼把關見 skill `sim-balance-gates`。

## 資料夾

```
rs/              遊戲本體：一個 Cargo workspace，一個 crate 一件事
  duel-sim/        決定性的遊戲模擬（不依賴 Bevy）：規則、角色與招式、戰鬥、核心三角、電腦 AI（模糊規則、MCTS、策略、線上學習）、
                   練習模式、除錯指令登錄表；每個角色一個模組（ken、ichigo、hisagi、yama）
  duel-data/       原本在 Lisp 裡的資料，以 JSON 存放：角色、招式、動作、身體、調校數值、表格、字形、HUD 的文字圖集與字型授權
  duel-look/       畫面與聲音的純資料計算（不依賴 Bevy）：骨架與動作、模型、角色繪圖、特效、過場、HUD 與選單、音效合成、觸控板、美術檢視器
  duel-app/        Bevy 程式：算圖、輸入、遊戲迴圈、頁面橋接；web/ 是 HTML 外殼、說明書 manual.html、PWA（manifest、service worker、圖示）
  duel-tools/      原生命令列工具：重播軌跡、電腦對戰比對、繪圖比對、資料檢查
tools/           無頭 Chrome（run.mjs）、port/（建置網頁與各種把關工具）、部署
tests/scripts/   瀏覽器腳本與它們的產生器
skills/          八個 Claude skill（遊戲開發流程、平衡把關、畫風、角色設計與重做、招式模組、電腦 AI、動作風格），另有子模組 sakurai-skill（第三方，clone 後執行 git submodule update --init）
docs/            文件，依主題分資料夾（bevy/ 是移植與把關的紀錄）
```

已停止開發的 Babylon.js + TypeScript 移植版不在 `main`，程式碼和紀錄都放在 `babylon` 分支。Lisp 版（`duel/`、`engine/`、ECL 工具鏈與它的測試）在分支 `lisp-archive`。

## 文件與學習路徑

- **[docs/guides/TUTORIAL.zh-TW.md](docs/guides/TUTORIAL.zh-TW.md)**（Lisp 版的學習路徑，程式在分支 `lisp-archive`；Rust 版的架構見 [docs/bevy/BEVY_PORT.md](docs/bevy/BEVY_PORT.md) §4）：從建置開始，依序看幀迴圈與 GC、ECS、純函式規則、事件、算圖，再用 SOUL DUEL 學虛擬手把、角色即資料、同時結算的命中、過場導演和決定性重播，最後有練習題。
- [docs/README.md](docs/README.md)：全部文件的索引，一行一份。
- [docs/DEVLOG.zh-TW.md](docs/DEVLOG.zh-TW.md)：開發紀錄，每個設計決定的來由。
- [docs/guides/PLAYBOOK.zh-TW.md](docs/guides/PLAYBOOK.zh-TW.md)、[docs/guides/CHARACTER_DESIGN.zh-TW.md](docs/guides/CHARACTER_DESIGN.zh-TW.md) 與 `skills/`：可重複使用的開發經驗。
- [AGENTS.md](AGENTS.md)：給 AI agent 的專案總覽與工作規則。


## 加速開發迭代

改一個檔案就要等好幾分鐘重建測試，是因為 `--release` 開了 fat LTO 和單一 codegen unit：這是出網頁需要的設定，日常開發用不到。實測（DEVLOG §904）：碰一個 `duel-sim` 檔後重建測試，`--release` 578 秒，`--profile fast` 14 秒，測試結果完全相同。

```sh
cd rs
cargo test --workspace --profile fast        # 日常：release 的 opt-level 3，關掉 LTO、16 個 codegen unit、增量編譯（target/fast/）
cargo build --profile fast -p duel-tools     # 工具在 target/fast/duel-tools
cargo test --workspace --release             # 最終把關與出網頁前仍用 release
```

**只改數值時不用編譯**（BEVY_PORT §7.3）：資料平常嵌在執行檔裡，開發時可以改成從磁碟讀。

```sh
tools/port/build-web.sh duel-app dist/rs-dev web-dev   # 建一次；dist 的 data/ 連結到 rs/duel-data/data
python3 -m http.server -d dist/rs-dev 8000            # 開 http://localhost:8000/?data=dev，改 JSON 後重新整理就生效
DUEL_DATA_DIR=rs/duel-data/data rs/target/fast/duel-tools cvc --check docs/bevy/cvc-tag.txt   # 原生工具同理
```

主控台會印 `data: dev …, checksum X (manifest Y)`；改完要提交前照常 `duel-tools repin-data`。跑正式把關前記得 `unset DUEL_DATA_DIR`。`?data=dev` 多吃約 6 MB 啟動記憶體，只限開發頁。

**多個 worktree 共用編譯結果**：裝 sccache（`cargo install sccache --locked`），在 `~/.cargo/config.toml` 設 `[build] rustc-wrapper = "<家目錄>/.cargo/bin/sccache"`。每個 worktree 有自己的 `target/`，沒有它時每開一條平行線都要從零建置一次（約 18 分鐘）。連結器不用換：Rust 1.99 在 Linux 上預設已是 LLD。

## 需求

**瀏覽器**：支援 WebGPU 的瀏覽器，例如 Chrome／Edge 113 以上（Windows、macOS、ChromeOS、Android；Linux 視顯示卡和驅動而定，可試 `google-chrome --enable-unsafe-webgpu --enable-features=Vulkan`）、Safari 26 以上、Windows 上的 Firefox 141 以上。不支援時頁面會顯示「WEBGPU UNAVAILABLE」。

**建置工具鏈**：以下是這台機器上實際使用的版本。

| 元件 | 版本／位置 | 用途 |
|---|---|---|
| Rust | rustc 1.99（edition 2024），加上 `wasm32-unknown-unknown` target（`rustup target add wasm32-unknown-unknown`） | 編譯遊戲；Bevy 0.20.1 等依賴的版本鎖在 `rs/Cargo.lock` |
| wasm-bindgen-cli | 和 `rs/Cargo.lock` 裡的 wasm-bindgen 同版本（目前 0.2.130），裝在 `~/.cargo/bin`（`cargo install wasm-bindgen-cli --version 0.2.130`） | 產生頁面載入 wasm 用的 `index.js` |
| binaryen 的 `wasm-opt` | `PATH` 上的 `wasm-opt`，沒有時用 emsdk 附的 `/media/8tsp/projects/emsdk/upstream/bin/wasm-opt`（`WASM_OPT` 可覆寫） | release 版的 `-Oz` 縮小 |
| Node.js | ≥ 22（本機 v22.18.0） | 執行 `tools/run.mjs`（用到內建的 `WebSocket`）與 wasm32 的重播閘門 |
| Google Chrome | 系統上的 `google-chrome` | 無頭測試 |
| Python 3 | 任意版本 | 產生測試腳本、把關工具、`python3 -m http.server` |
| sccache（選用） | 0.21（`cargo install sccache --locked`，`~/.cargo/config.toml` 的 `rustc-wrapper`） | 各 worktree 共用依賴的編譯結果（見「加速開發迭代」） |

## 致謝與限制

建立在這些專案之上：[Rust](https://www.rust-lang.org/)、[Bevy](https://bevyengine.org/)、wasm-bindgen、binaryen。移植前的 Lisp 版（分支 `lisp-archive`）建立在 [ECL](https://ecl.common-lisp.dev/)（Embeddable Common Lisp）、[Emscripten](https://emscripten.org/)、[SDL3](https://libsdl.org/) 與其 SDL_GPU WebGPU 後端草稿（PR #16020）、Google Dawn 的 emdawnwebgpu、Boehm GC、GMP 之上。SOUL DUEL 是參考《BLEACH: Rebirth of Souls》的非商業同人練習作品，角色與招式名稱應使用者要求使用，素材全部由程式產生。這個專案由多個 AI agent 分工完成，流程記錄在 DEVLOG 第 9 節與第 14 節。

已知限制：

- 自動測試的畫面都在 SwiftShader 上拍攝與比對；手感、節奏和實體 GPU 上的畫面要靠真人試玩確認。
- 標準答案（凍結的 Lisp 版錄下的軌跡與頁面）只存在本機與備份，不進 git；凍結版的 wasm 無法逐位元組重建（[docs/bevy/M6_NOTES.md](docs/bevy/M6_NOTES.md) §1）。
- 移植版保留了 Lisp 版的錯誤以維持逐位元一致，使用者裁決要修的放在可開關的 `Match.rulings` 後面（[docs/bevy/DIVERGENCES.md](docs/bevy/DIVERGENCES.md)）。
