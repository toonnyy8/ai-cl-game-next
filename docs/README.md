# 文件索引

SOUL DUEL 的總覽、快速開始和建置需求在根目錄的 [README.md](../README.md)；給 AI agent 的專案總覽與工作規則在 [AGENTS.md](../AGENTS.md)。第一次接觸這個專案，先讀 [guides/TUTORIAL.zh-TW.md](guides/TUTORIAL.zh-TW.md)。技術參考文件大多是英文，是開發時各模組之間的「合約」；中文的開發紀錄說明這些決定背後的理由。

Claude skill 在 repo 根目錄的 `skills/`（Claude Code 經由 `.claude/skills/<name>` 的連結讀取），對應 [guides/PLAYBOOK.zh-TW.md](guides/PLAYBOOK.zh-TW.md)。

## 入門與經驗

| 文件 | 內容 |
|---|---|
| [TUTORIAL.zh-TW.md](guides/TUTORIAL.zh-TW.md) | （lisp-archive：Lisp 實作紀錄，程式在分支 `lisp-archive`）學習路徑：建置與執行、專案地圖、幀迴圈與 GC、ECS、純函式規則、事件、算圖、RAVEN EDGE 的組成、SOUL DUEL 的組成（虛擬手把、角色即資料、同時結算、過場導演、決定性）、練習題（中文） |
| [PLAYBOOK.zh-TW.md](guides/PLAYBOOK.zh-TW.md) | 遊戲開發經驗手冊：引擎與工具鏈、模擬與平衡測試、美術與演出風格、開發流程與協作、新遊戲啟動清單；對應 repo 裡 `skills/` 的九個 Claude skill（中文） |
| [CHARACTER_DESIGN.zh-TW.md](guides/CHARACTER_DESIGN.zh-TW.md) | 角色設計與開發手冊（以利傑·巴羅為範本）：開工前必須先確認的設計意圖（⚠ 清單與每項的代價）、流程、建模注意事項、動作模組要點、玩法系統規劃、平衡、演出與過場、多 agent 分工、新角色提問單；對應 skill `duel-character`、`duel-character-rework`（中文） |
| [DREAM_RSI.zh-TW.md](guides/DREAM_RSI.zh-TW.md) | 用 dream-rsi 搜尋每個角色 CPU AI 的經驗筆記：設定、流程與分數、踩到的問題、下次的檢查清單（中文） |
| [DEVLOG.zh-TW.md](DEVLOG.zh-TW.md) | 開發紀錄與技術思辨：從 GLES3 到 SDL_GPU（WebGPU）、建置管線、GC 問題、ECL 效能、算圖、音訊、玩法設計、團隊分工、已知限制、引擎／遊戲拆分與 ECS 重構、用第二款遊戲驗證引擎（中文） |

## 引擎（`engine/`，lisp-archive）

Lisp 引擎的實作紀錄：程式碼 2026-12 起在分支 `lisp-archive`，遊戲改由 `rs/` 的 Rust + Bevy 版維護（[bevy/BEVY_PORT.md](bevy/BEVY_PORT.md)）。每份文件開頭都有同一行說明。

| 文件 | 內容 |
|---|---|
| [ARCHITECTURE.md](engine/ARCHITECTURE.md) | 建置管線、執行模型、GC 規則、ECS／規則／事件、模組分工表，以及一長串 ECL／Emscripten／WebGPU 踩過的坑 |
| [ENGINE_API.md](engine/ENGINE_API.md) | 引擎 API 參考（依原始檔分組）：座標慣例、輸入與虛擬手把、數學、命中判定、算圖、模型產生、UI、音訊、動畫、剛體角色、時間、過場導演、特效、ECS、`RUN-GAME` |
| [AUDIO.md](engine/AUDIO.md) | 音訊：Lisp API、C 混音器設計、瀏覽器自動播放處理、合成工具、音效清單 |
| [REFACTOR_2026-10.md](engine/REFACTOR_2026-10.md) | 2026-10 的重構：精簡、抽象化、搬進引擎的元件；66 個候選項的判定、確定性規則、各批結果與延後清單 |
| [REFACTOR_2026-10-21.md](engine/REFACTOR_2026-10-21.md) | 第二輪重構（2026-10-21）：大檔按職責拆分（角色檔同前綴）、`gate.lisp`、刪掉改版留下的死碼、共用 helper；64 個候選項的判定與各批結果 |
| [REFACTOR_2026-10-21-R3.md](engine/REFACTOR_2026-10-21-R3.md) | 第三輪重構（使用者的「第二輪」，2026-10-21）：清完待辦（劍八／露琪亞量表走掛鉤、測試檔按角色拆、`scripted.lisp`、82320 當掉）與 HUD 的浮點路徑（`hud-text` 208 → 16 B，千手丸繪圖約 1/5） |
| [REFACTOR_2026-11.md](engine/REFACTOR_2026-11.md) | 第四輪重構的盤點與計畫（2026-11-10）：一致性、高內聚低耦合、開發留下的冗餘、可搬進引擎的模組；各項附檔案行號與證據，分批計畫（證明方式、規模、風險、平行與先後）和待使用者決定的 ⚠ 問題（退役角色、凍結模式、策略庫、畫布 HUD 等） |
| [REFACTOR_NEXT.md](engine/REFACTOR_NEXT.md) | 下一輪重構的待辦清單（N1–N7）：`defdebug`、HUD 每幀配置、`hud-text` 快取、千手丸 `defun-fast`、`gate.lisp` 拆檔、`toon-ground-seg` 搬進引擎等，各附先量什麼與完成條件 |

## SOUL DUEL（`duel/`）

| 文件 | 內容 |
|---|---|
| [DUEL_DESIGN.md](duel/DUEL_DESIGN.md) | SOUL DUEL 的設計（照實作）：與 RoS 的差異、規則、操作、共通機制、兩個角色的招式表、AI、流程、開發中改過的決定；角色程式的檔案配置（角色檔同前綴、按職責拆分：`-ai` `-art` `-draw` `-meter` …）與共用的 hook 表 |
| [DUEL_GAMEPLAY.md](duel/DUEL_GAMEPLAY.md) | SOUL DUEL 的建置與操作、時間模型、除錯指令、log、測試腳本、決定性檢查、節奏測試結果、效能、主機測試（建置、檔案、時間模型、實體、角色資料、測試腳本、節奏測試、主機測試各節是 Lisp 實作紀錄，lisp-archive；除錯指令、log 與決定性仍適用 `rs/`） |
| [DUEL_STRINGS.md](duel/DUEL_STRINGS.md) | J／K 連段、O 收尾與「攻勢」KŌSEI（2026-09-27，已實作）：最多三段、J／K 只能切換一次、接觸閘門、揮空硬直、幀數預算、O 收尾只接在打中的第 3 段之後、進攻獎勵的公式、AI 調整、使用者的決定、實作偏離之處與節奏測試結果（英文） |
| [DUEL_YAMA_REWORK.md](duel/DUEL_YAMA_REWORK.md) | 山本卍解重製（2026-09-27，已實作）：U 從『東・旭日刃』切到『西・殘日獄衣』、東的穿透、西的全方位霸體防禦、新 L 技旭光／焦熱地獄、使用者的決定與實作偏離之處（英文） |
| [DUEL_YAMA_TYBW.md](duel/DUEL_YAMA_TYBW.md) | 山本千年血戰篇造型與動作模組重做（2026-10-13）：披風羽織、獄炎、卍解的燒破死霸裝、各型態動作、卍解東西的判定跟著刀走、gate（英文） |
| [DUEL_YAMA_CORE.md](duel/DUEL_YAMA_CORE.md) | 山本回歸核心系統的玩法設計（2026-11-19，設計中）：始解的炎熱量表（NA／SA／AS 命中或相消累積、NS 花熱量依比例加成）、爆炎（變招、扣血最低留 1、NS／AS 不耗閃步）、卍解東西南三指針與標記、北・天地灰尽（英文） |
| [DUEL_NOZARASHI_V2.md](duel/DUEL_NOZARASHI_V2.md) | 劍八野晒形態的重新設計 v2「呑め」三杯梯（已實作），含西式「按住 U＝鎧甲」與移除 `:ignore-armor`；三杯之後的卍解見 DUEL_KEN_BANKAI.md |
| [DUEL_KEN_BANKAI.md](duel/DUEL_KEN_BANKAI.md) | 劍八卍解（第二次覺醒）與片腕（2026-09-28，已實作）：三杯紅血按 P、魂魄變 1 且 HP 回滿、「腕」4 格與爆裂、卍解招式表（咬、盾ごと、殴り飛ばし、真っ二つ）、片腕、過場、HUD、AI 的進入規則、使用者的決定、實作偏離之處、節奏測試與「必開／不開」A/B（英文）。同時記錄 Soul Break 的新規則（播攻擊方的毀魂技動畫、上限 5）；「腕」與 NOME 的程式在 `ken-meter.lisp`（第三輪重構） |
| [DUEL_KEN_REWORK.md](duel/DUEL_KEN_REWORK.md) | 劍八動作與造型重做（2026-10-08，討論中）：現況診斷、研究摘要、待決問題（英文） |
| [DUEL_RUKIA.md](duel/DUEL_RUKIA.md) | 朽木露琪亞（血戰篇）：袖白雪與絶対零度的設計與實作（英文）；冷度計的程式曾在 `rukia-meter.lisp`（第三輪重構）；露琪亞的程式碼已於 2026-11-12 隨封存分支 `retired-kits` 移出 main |
| [DUEL_RUKIA_TYBW.md](duel/DUEL_RUKIA_TYBW.md) | 露琪亞重做（2026-10-24，設計中）：整體造型、動作模組（原作舉止＋日本舞踊）、新的始解戰鬥邏輯；覺醒只改動作與判定距離（英文） |
| [DUEL_RUKIA_CORE.md](duel/DUEL_RUKIA_CORE.md) | 露琪亞回歸核心系統（2026-12-17，準備中）：舊程式盤點（造型可抽取、規則重設計）、移植路線與閘門、始解鬼道／斬術／斬魄刀三指針靠臨時切換組合、覺醒絕對零度的冷度量表（換指針降溫、SP 升溫）、最低溫進卍解白霞罸（英文） |
| [DUEL_ICHIGO.md](duel/DUEL_ICHIGO.md) | 黑崎一護（血戰篇）：二刀斬月與血鎖の一護，含試玩後的 v2 重新設計（英文） |
| [DUEL_ICHIGO_TYBW.md](duel/DUEL_ICHIGO_TYBW.md) | 一護千年血戰篇造型與動作模組重做（2026-10-14）：診斷、正手短刀與 TYBW 服裝、各型態動作標準、月牙殘光與地面龜裂、K3 真的往前踏步、gate（英文） |
| [DUEL_SENJUMARU.md](duel/DUEL_SENJUMARU.md) | 修多羅千手丸：刺絡與卍解娑闥迦羅骸刺絡辻的設計與實作（英文） |
| [DUEL_LILLE.md](duel/DUEL_LILLE.md) | 舊版利傑巴羅的設計紀錄（2026-10-06 起；2026-10-12 移出遊戲、2026-10-13 程式移除，roster 5 號保留為空位）：純遠距狙擊、萬物貫通穿防、覺醒 Jilliel 的無實體架式（英文） |
| [DUEL_LILLE_V2.md](duel/DUEL_LILLE_V2.md) | 利傑巴羅・重製（2026-10-09 起，roster 7 號；原名 Lille II，2026-10-13 起就叫利傑；2026-10-10 起改為第三版，見 DUEL_LILLE_V3）：萬物貫通、常態狙擊架式＋狙擊量表、覺醒近戰／遠程兩模式＋軌跡實體化與回收衍生連段、保留貓頭鷹復活（英文） |
| [DUEL_LILLE_V3.md](duel/DUEL_LILLE_V3.md) | 利傑巴羅・重製的第三版（2026-10-10 起，已實作）：Lille 全部動畫模組總覽；L 進架勢、LL 收資源／KK→JJ 加傷／JJ→KK 加回復，三種型態共用；翼、爆氣梟頭、唯一的全彈、看資源數的 SP、花 4 翼受擊不斷（英文） |
| [DUEL_CORE.md](duel/DUEL_CORE.md) | 核心系統改版（2026-10-27）：攻擊鍵＋SP 鍵的三角相剋（NA / NS / AS / SA）、SP 指針、毀魂技性格、保留與移除的機制、決定紀錄與關卡 |
| [DUEL_CORE_DOC.zh-TW.md](duel/DUEL_CORE_DOC.zh-TW.md) | 使用者的原始設計筆記「簡化格鬥遊戲：核心系統設計」（原文保留） |
| [DUEL_HISAGI.md](duel/DUEL_HISAGI.md) | 檜佐木修兵（2026-10-16 起，設計中）：始解風死的鎖鏈中距離、擲鐮收回、卍解風死絞縄（英文） |
| [DUEL_KEN_CORE.md](duel/DUEL_KEN_CORE.md) | 劍八常態在核心系統上的重新設計（2026-10-29）：三指針主題、NS2 霸體與抵銷計數、NS3 續力架式（英文） |
| [DUEL_KEN_V3.md](duel/DUEL_KEN_V3.md) | 劍八從零重新設計（2026-11-02，設計中）：封印／始解／卍解三形態依武器分，指針依握法與刀位分，整體總表（英文） |
| [DUEL_KEN_KATATE.md](duel/DUEL_KEN_KATATE.md) | 劍八第一杯片手（KATATE）的核心系統重設計（2026-10-30）：空著的左手出拳、抓摔、不被打斷的架式蓄力（英文） |
| [DUEL_KEN_RYOTE.md](duel/DUEL_KEN_RYOTE.md) | 劍八第二杯雙手（RYOTE）的核心系統重設計（2026-10-30）：劈道正統的 NS / SA / AS、高倍率但沒有霸體的上段蓄力（英文） |
| [DUEL_SUBLIMATION.md](duel/DUEL_SUBLIMATION.md) | 共用的新系統：昇華 SUBLIMATION（覺醒條滿後的粉色第二階）與 SPIRIT DRIVE（覺醒後的紅色量表）、全角色性能加成、劍八卍解改成 DRIVE 滿才能按（2026-10-31，英文） |
| [DUEL_MATCHUP_AI.md](duel/DUEL_MATCHUP_AI.md) | 對戰組合專用的風格 CPU（2026-11-06 起）：先做劍八 vs 一護，§369 四步加 dream-rsi，雙方每輪換上對方最佳版（英文） |
| [DUEL_LILLE_CORE.md](duel/DUEL_LILLE_CORE.md) | 利捷·巴羅回歸核心系統（2026-12-25）：舊行為清單、三個型態的指針表與段表（瞬間射線、子彈與羽翼、白血、左眼、翼盾、梟頭）、實作紀錄與還沒做完的替代品（英文） |
| [DUEL_AI_ONE.md](duel/DUEL_AI_ONE.md) | 一顆腦給所有角色用的統一 AI（2026-12-22 起，第 2 階段完成：所有角色）：通用 CPU 照常打，旁邊用真實模擬往前演練同一份按鍵清單，明顯更好才改；公平性、難度、設定與勝率（英文） |
| [DUEL_AI_MCTS.md](duel/DUEL_AI_MCTS.md) | 核心 AI 全面換成 MCTS + fuzzy + 學習型（2026-11-08 起，進行中）：決定、五階段計畫、依文獻回顧定的設計（英文；文獻：`research/ai-mcts-fuzzy-learning/`） |
| [DUEL_AI_STRATEGY.md](duel/DUEL_AI_STRATEGY.md) | 用 dream-rsi 找出跨角色的策略庫，再由 fuzzy + Decoupled UCT 在動作層之上挑策略（2026-11-08 起，進行中；英文） |
| [DUEL_AI_TEACHER.md](duel/DUEL_AI_TEACHER.md) | 離線 MCTS 老師與遊戲中的即時 MCTS（2026-11-07 起）：「像人、讀得懂」的 CPU；模擬存檔、離線搜尋、老師表，§9 起所有組合的中立改用輕量模型上的即時 MCTS（英文） |
| [DUEL_KEN_NOMIHOSE.md](duel/DUEL_KEN_NOMIHOSE.md) | 劍八第三杯飲み干し（NOMIHOSE）的核心系統重設計（2026-10-30）：瘋狂失控、KUKAN-GIRI 收進 NS2、AS2 結尾的飲酒、快拔刀 BATTOU（英文） |
| [DUEL_AI_V2.md](duel/DUEL_AI_V2.md) | （已移除 2026-11-13：舊 AI 與每個角色的反應函式隨退場角色和 ai.lisp 離開 main，核心系統的 CPU 見 DUEL_AI_MCTS；存檔在分支 `retired-kits`，歷史紀錄）每個角色的 AI v2（2026-10-02）：dream-rsi 搜尋、選用的變體、各角色行動方針、NORMAL 校正、與學習型 AI 和 ASSIST 的整合、gate 結果（英文） |
| [DUEL_LEARNING.md](duel/DUEL_LEARNING.md) | （已移除 2026-11-13：習慣學習器隨 R4 離開 main，存檔在分支 `frozen-modes`；留下的是 `fq-online.lisp` 的線上模糊 Q，見 DUEL_AI_STRATEGY §8）學習型 CPU：從對戰中學玩家習慣的讀心與反制、學習 gate（英文） |
| [DUEL_ASSIST.md](duel/DUEL_ASSIST.md) | （已移除 2026-11-13：ASSIST 隨 R4 離開 main，存檔在分支 `frozen-modes`）ASSIST：AUTO GUARD／AUTO COMBO／AUTO BREAK 輔助模式與它的代價、assistgate（英文） |
| [DUEL_ENDLESS.md](duel/DUEL_ENDLESS.md) | （已移除 2026-11-13：ENDLESS 隨 R4 離開 main，存檔在分支 `frozen-modes`）ENDLESS 無限連戰：CPU 關卡、規則與 gate（英文） |
| [DUEL_ROGUE.md](duel/DUEL_ROGUE.md) | （已移除 2026-11-13：斷界行隨 R4 離開 main，存檔在分支 `frozen-modes`）疊在 ENDLESS 上的 roguelite 新模式（暫名斷界行）：10 步一輪、兩扇門、分類格數的獎勵、精英與頭目、靈壓階（設計中，英文，2026-10-22） |
| [DUEL_ROGUE_B1_PLAN.md](duel/DUEL_ROGUE_B1_PLAN.md) | （已移除 2026-11-13：同上）斷界行第 1 批（骨架）的實作計畫：純規則、疊在 ENDLESS 上的一輪、門的畫面、MODE 列、測試與文件（英文，2026-10-22） |
| [DUEL_WEBUI.md](duel/DUEL_WEBUI.md) | HTML／CSS／SVG 的選單（§1–§5）與對戰畫面（HUD、手機操作區、暫停、開場與結算，§6–§7）的設計紀錄：2026-11-11 HTML 版已移除，Lisp HUD 照這份設計重現（英文，2026-10-28） |
| [DUEL_LISP_HUD.md](duel/DUEL_LISP_HUD.md) | （lisp-archive：Lisp 實作紀錄，外觀設計仍適用；Rust 版在 `rs/duel-look/src/hud/`）用 Lisp 畫的 HUD 與選單：還原標準、HTML 介面盤點、引擎有什麼缺什麼、離線烘焙的 SDF 圖集、繪製流、版面、補間、分階段計畫與各階段結果；2026-11-11 起是唯一的繪製方式，HTML 版移除（§16，英文，2026-11-10） |
| [DUEL_SP.md](duel/DUEL_SP.md) | SP 消耗改由閃步量表支付：每段依強度消耗、相消退還、ATK 恢復、相消後突破奪取（2026-11-12 規則定案，尚未實作） |
| [DUEL_HITFEEL.md](duel/DUEL_HITFEEL.md) | 打擊感與水墨特效：頓幀震動、有方向的畫面震動、亮暗交替閃白、負片只留給大場面、分層命中音、連擊音階、配樂讓位、墨點、實心墨筆軌跡、留在地上的墨漬（第一批 A + C，2026-12-03 起；英文） |
| [DUEL_MOBILE_DESIGN.md](duel/DUEL_MOBILE_DESIGN.md) | 單手（片手）直式手機模式的設計 v2：預設右手、FULL 輔助不打折、不做本機直式雙人、日後藍牙／Wi-Fi 對戰；§12 是 2026-09-26 已做好的簡單版（P0 + PWA）與偏離之處 |

## 畫風（`style/`）

| 文件 | 內容 |
|---|---|
| [STYLE_STORM_RESEARCH.md](style/STYLE_STORM_RESEARCH.md) | 《究極風暴》畫風解析，加上久保帶人畫風與千年血戰篇動畫的研究：角色著色、墨線、手繪式特效、鏡頭、舞台，附來源與可信度標記（英文，開頭有中文摘要） |
| [STYLE_STORM_DESIGN.md](style/STYLE_STORM_DESIGN.md) | SOUL DUEL 改成《究極風暴》畫風的設計 v4（究極風暴技術 × 久保帶人的黑白語言）：引擎算圖改動、特效系統、各招式重新設計、奧義鏡頭、舞台、預算、分階段計畫與驗收、辯論紀錄（英文，開頭有中文摘要與待決事項） |
| [STYLE_INKWASH.md](style/STYLE_INKWASH.md) | 戰鬥特效改成水墨暈染：墨色濃淡、暈開、飛白、紙紋，範圍是全部戰鬥特效（2026-12-14 起；英文） |
| [STYLE_MIX.md](style/STYLE_MIX.md) | NPR + PBR 混合渲染（2026-12-25 定案，現在的畫風）：每個表面的材質、霧面規則（只有鋼與冰有高光）、投影、成本；`?mix=0` 看原本的賽璐璐（英文） |
| [FX_JSON.md](style/FX_JSON.md) | 特效與過場做成 JSON（`fx.json` / `cines.json`）：運算式、圖層種類、事件種類、用 `?data=dev` 調整、怎麼新增（2026-12-20；英文） |
| [DATA_FORMAT.md](bevy/DATA_FORMAT.md) | 每個資料檔（`rs/duel-data/data/`：moves、kits、clips、poses、rig、bodies、weapons、tables、tuning…）的欄位、單位、意義與讀取者；改資料的流程（2026-12-20；英文） |
| [FACES.md](style/FACES.md) | 角色臉部照原作重做（2026-12-17）：一護、檜佐木的 M 形凹下巴改成 V 字下巴，劍八的長臉下半往下收窄；原作臉型研究在 `research/faces/`（英文） |

## Babylon 移植版（已停止）

Babylon.js + TypeScript 移植版 2026-10-06 起不再開發；它的程式碼和紀錄（BABYLON_PORT、BABYLON_LOOK）2026-10-27 起只在 `babylon` 分支的 `babylon/` 與 `docs/babylon/`。

## Bevy 移植版（`bevy/`）

Rust + Bevy 移植（2026-11-26 起；M5 一致性掃尾的自動閘門 2026-12-02 全過；M6 切換 2026-12-03 完成：Lisp 版已移到分支 `lisp-archive`，`rs/` 是遊戲本體；之後的改動用 Rust 對 Rust 基準把關，見 BEVY_PORT §7.2）：Lisp 版在 `lisp-freeze`（395fd0b6）凍結作為標準答案（`build/oracle`，不進 git；取得方式見 M6_NOTES §1）。

| 文件 | 內容 |
|---|---|
| [BEVY_PORT.md](bevy/BEVY_PORT.md) | Bevy 移植的設計：目標、架構、驗證方式（凍結版當標準答案）、里程碑 |
| [M0A_SPEED.md](bevy/M0A_SPEED.md) | M0a 速度測試的數字 |
| [M0_NOTES.md](bevy/M0_NOTES.md) | M0 筆記（英文）：無頭裝置遺失、空白頁合約、資料檔與浮點校驗、標準答案（`build/oracle`）、裁決、M1–M3 待辦 |
| [M0_CODE_FIELDS.md](bevy/M0_CODE_FIELDS.md) | 資料檔裡以符號名寫出的程式欄位（掛鉤、演出、tick 回呼、風格函式）全表 |
| [M1_NOTES.md](bevy/M1_NOTES.md) | M1 筆記（英文）：模擬核心 + 劍八、一護、22 條閘門軌跡逐位元重播、快照、速度、`unported!` 只在重播器、交給 M2–M5 的待辦與延後小項 |
| [M2_NOTES.md](bevy/M2_NOTES.md) | M2 筆記（英文）：CPU 移植（感知、核心 CPU、策略、風格、MCTS、線上學習）、快照邊界、`cvc` 指令、20 條活軌跡閘門、CPU 開啟時 0 配置與速度、覆蓋率、交給 M3–M5 的待辦與延後小項 |
| [M3A_NOTES.md](bevy/M3A_NOTES.md) | M3a 筆記（英文）：戰鬥畫面移植（繪製答案鍵、骨架與動畫、網格、look 佇列、FX、角色、過場、Bevy 渲染器、遊戲迴圈與鍵盤）、與凍結版的頁面比對、opt-level 決定與數據、交給 M3b 的待辦 |
| [M3B_NOTES.md](bevy/M3B_NOTES.md) | M3b 筆記（英文）：外殼移植（介面答案鍵、繪圖引擎、戰鬥 HUD、選單與畫面、音效、觸控板與手機值、存檔／按鍵設定／手把、頁面比對與除錯指令、靜態圖表、§11 收尾：數據、clippy 與 forbid(unsafe_code)、待辦核對、全部閘門、發佈檔案清單）、交給 M4／M5 的待辦 |
| [M4A_NOTES.md](bevy/M4A_NOTES.md) | M4a 筆記（英文）：檜佐木移植（答案鍵與基準堆積、掛鉤表、始解與卍解、CPU 與 HARD 搜尋、外觀掛鉤表與身體、HISAGI-DRAW、九段過場、靜態指令、選角與頁面、靜態圖表、§12 收尾：數據、覆蓋率、待辦核對、全部閘門、發佈檔案清單）、交給 M4b／M5 的待辦 |
| [M4B_NOTES.md](bevy/M4B_NOTES.md) | M4b 筆記（英文）：山本移植（答案鍵與 39 條新軌跡、YSS／始解／熱量／爆炎、卍解與過場步事件、CPU、外觀與身體、YAMA-DRAW 與火焰、八段過場、選角與頁面、靜態圖表、`unported!` 鷹架拆除、§11 收尾：數據、覆蓋率、待辦核對、全部閘門、發佈檔案清單）、交給 M5 的待辦 |
| [M5_NOTES.md](bevy/M5_NOTES.md) | M5 筆記（英文）：一致性掃尾（PRACTICE 與木樁、亂按機、除錯指令登錄表改為資料、凍結版頁面腳本日誌當答案鍵、渲染縮放階梯、先量測的效能、`unported!` 鷹架全拆、Lisp 錯誤改為停機、111 支腳本掃描、§11 收尾：數據、覆蓋率、待辦核對、全部閘門、發佈檔案清單、給使用者的問題）、交給 M6 的待辦 |
| [M6_NOTES.md](bevy/M6_NOTES.md) | M6 筆記（英文）：切換。標準答案的備份與重新產生（§1）、`rs/` 自給自足（網頁檔、字型授權、測試 fixture、`lispless-check.sh`）、切換後的閘門（缺答案鍵時大聲失敗、`ORACLE=none`、Rust 對 Rust 基準 `cvc --write`／`repin-data`／`stills.py --base`、腳本旗標表）、`?view` 美術檢視器、效能、使用者的 DIVERGENCES 裁決、切換本身（§9）與收尾（§10） |
| [BACKLOG.md](bevy/BACKLOG.md) | 移植留下的整理小項待辦清單（M6-R14），每項附出處（英文） |
| [PARITY_RETIRED.md](bevy/PARITY_RETIRED.md) | 使用者要求的改動讓哪些一致性比對列退休：列、日期、改動、DEVLOG §（M6-R3，英文） |
| [ref/](bevy/ref/README.md) | 移植後改動用的 Rust 對 Rust 基準：先建 base、改、再用 `duel-tools cvc --check`、`stills.py --base`、`repin-data` 檢查的流程，與存放的參考檔（英文） |
| `bevy/cvc-tag*.txt`、`bevy/oracle-index.json` | 標準答案進 git 的部分：CPU 對戰的參考行（88／193／224 行）與答案鍵的索引 |
| [DIVERGENCES.md](bevy/DIVERGENCES.md) | 移植版與 Lisp 的差異（英文）：照搬的 Lisp 錯誤（M2–M5 找到的，含 M5 的 PRACTICE 選項漏出快照、`*mc-recs*` 快取、木樁 NIL 起手停機）、刻意保留的怪癖、無軌跡到達之路徑上的移植版差異（M5 關閉的列與新的開放項） |
| `bevy/plans/` | M0a / M0 / M1 / M2 / M3a / M3b / M4a / M4b / M5 / M6 的實作計畫（M1：`2026-11-26-m1-sim-core.md`；M2：`2026-11-27-m2-cpu.md`；M3a：`2026-11-27-m3a-fight-picture.md`；M3b：`2026-11-28-m3b-shell.md`；M4a：`2026-11-29-m4a-hisagi.md`；M4b：`2026-11-30-m4b-yamamoto.md`；M5：`2026-11-30-m5-parity-sweep.md` 與 `2026-11-30-m5-surveys/`；M6：`2026-12-02-m6-switch-over.md` 與 `2026-12-02-m6-surveys/`）；工具在 `tools/port/`，Rust workspace 在 `rs/` |

## 研究（`research/`）

| 文件 | 內容 |
|---|---|
| [tybw-characters/report.zh-TW.md](research/tybw-characters/report.zh-TW.md) | 血戰篇四角色（劍八卍解、二刀一護、露琪亞、千手丸）的格鬥設計研究報告，附來源；`notes/` 是各角色的研究筆記（英文；`lille_barro.md` 是利傑巴羅，2026-10-06） |
| [ai-v2-drsi/](research/ai-v2-drsi/) | AI v2 的 dream-rsi 工作區：五個角色的 baseline、兩輪 cell（brief、proposal、lisp、分數）、policy 與 trace，加上 coordinator 腳本（`brief.py`、`step.sh`、`rescore.sh`） |
| [flame-motion/notes.md](research/flame-motion/notes.md) | 煙霧與火焰的上升路徑：McCaffrey 的三區速度（連續火焰 z^½、間歇、羽流 z^(−1/3)）、脫落頻率 f ≈ 1.5/√D、羽流錐形擴散、輕量模擬法比較；新版焰氣（STYLE_OIL §6.10）依此而定（英文，2026-12-22） |
| [lille-retrospective/digest.md](research/lille-retrospective/digest.md) | 利傑巴羅的設計回顧摘要：56 個決定的時間線、10 條重工鏈與各自該先問的問題、做對的流程／設計／技術模式、建模與系統筆記、數字（英文，2026-10-08） |
| [roguelike/digest.md](research/roguelike/digest.md) | roguelike／roguelite 設計要點彙整（核心支柱、關卡路線、獎勵與 build、meta 進度、格鬥遊戲先例、陷阱），以及對應到 ENDLESS 的 12 個選項，附來源（英文，2026-10-22） |
| [kenpachi-rework/](research/kenpachi-rework/) | 劍八重做的研究：`canon-looks.md` 各型態的原作外觀與建模清單，`motion-refs.md` 各場戰鬥的打法、遊戲參考與三個型態的招式動作清單（英文，附來源與可信度，2026-10-08）；`combat-refs.md` 戰鬥模組的參考研究：各武器的動作分析、狂戰士與霸體機制、格鬥設計理論、原作節拍轉模組，證據在 `combat/`（英文，已逐頁核對，2026-11-02） |
| [yamamoto-rework/](research/yamamoto-rework/) | 山本總隊長（千年血戰篇）重做的研究：`canon-looks.md` 各狀態的原作外觀與建模清單，`motion-refs.md` 各場戰鬥的打法、RoS 等遊戲參考、原型表與各型態的招式動作清單（英文，附來源與 A～D 等級，2026-10-13） |
| [ichigo-rework/](research/ichigo-rework/) | 黑崎一護（千年血戰篇）重做的研究：`canon-looks.md` 原作外觀（短刀正手握、TYBW 服裝），`canon-motion.md` 各場戰鬥的打法，`style-refs.md` 其他遊戲與動漫的大劍／雙刀風格、原型表、演出技巧與動作清單（英文，附來源與 A～D 等級，2026-10-14）；`getsuga-kikons.md` 兩段月牙毀魂技在原作與動畫裡的樣子（2026-12-25） |
| [kikon-cines/](research/kikon-cines/) | 露琪亞與利捷各型態、各指針的毀魂技過場分鏡（18 段，提案，2026-12-25） |
| [awaken-cines/](research/awaken-cines/) | 露琪亞與利捷覺醒過場的分鏡，與新動作 `ru-zero-circle` 的來源（2026-12-25） |
| [lille-ai-drsi/](research/lille-ai-drsi/) | 利傑巴羅自適應 AI 的 dream-rsi 工作區（DUEL_LILLE §24）：凍結的 baseline（lille.lisp、proposal、40／80 場分數、NORMAL 漂移參考值）、drsi 設定與 policy，加上 coordinator 腳本（`brief.py`、`step.sh`、`rescore.sh`）；見其 README |
| [lille2-ai-drsi/](research/lille2-ai-drsi/) | Lille II 風格化 AI 的 dream-rsi 工作區（DUEL_LILLE_V3 §22）：兩輪 16 格、合併版、coordinator 腳本；見其 README |
| [hisagi-ai-drsi/](research/hisagi-ai-drsi/) | 檜佐木風格化 AI 的 dream-rsi 工作區（DUEL_HISAGI §25）：凍結的 baseline、drsi 設定與 policy、coordinator 腳本（`brief.py`、`step.sh`、`rescore.sh`、`splice-tests.py`）；見其 README |
| [ki-ai/](research/ki-ai/) | 劍八 vs 一護對戰組合 CPU 的第 1、2 步：兩人的幀數資料表（生成腳本）、原生模擬驗證的連段目錄、對這個對手的手段（DUEL_MATCHUP_AI §3） |
| [ki-ai-drsi/](research/ki-ai-drsi/) | 劍八 vs 一護風格 CPU 的 dream-rsi 工作區，雙方各一個：三輪的 cell、冠軍、策略、coordinator 腳本（DUEL_MATCHUP_AI §8–§11）；見其 README |
| [anim-pipeline/](research/anim-pipeline/) | 動畫製作流程（skill `duel-anim-pipeline`，DEVLOG §905）的依據與試點：LLM 動作規劃研究報告 2024–2026（中文）、試點 clip 的計畫列、四格姿勢表與量測、盲審用連環圖 |
| [rukia-stances/](research/rukia-stances/) | 露琪亞卍解三個指針的站姿（`ru-s-stance-1/2/3`，DEVLOG §907）：Opus 計畫列、三個定稿的連環圖與量測、兩輪審核的連環圖；未裝進遊戲 |
| [hisagi/notes.md](research/hisagi/notes.md) | 檜佐木修兵的原作研究：始解風死的形狀與用法、小說裡的卍解風死絞縄、外觀、RoS 與 Brave Souls 的招式（英文，附來源與 A～D 等級，2026-10-16） |
| [hisagi/motion-refs.md](research/hisagi/motion-refs.md) | 檜佐木的動作風格研究：原作各場戰鬥的神態、混沌之刃／鎖鐮術／繩鏢／RoS 四種參考、始解與卍解每個招式格位的動作提案、定裝照的造型細節（英文，附來源與 A～D 等級，2026-10-17） |
