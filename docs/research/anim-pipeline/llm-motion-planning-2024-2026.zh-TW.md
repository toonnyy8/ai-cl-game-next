# 以 LLM 進行角色動作／動畫規劃：2024–2026 研究與實務全景，以及 Haiku＋Fable 工作流程建議

截至 2026 年底，LLM 在角色動畫中最可靠的角色是「規劃者與程式碼／結構撰寫者」，而不是「動作本身的生成者」：學術界與業界的成功案例幾乎都採用「LLM 產生結構化中介表示（動作腳本、接觸鏈、符號標記、約束程式、狀態機規格）→ 專用動作模型、物理控制器、引擎或既有動作庫負責低階執行」的分層架構，並在最後加上「可量測檢查＋渲染後視覺審查」的回饋迴圈。

## TL;DR

- **分層才有效**：讓 LLM 直接輸出關節數值效果差；有效的作法是讓 LLM 輸出中介表示（例如 UniHSI 的 Chain of Contacts、LaMoGen 的 LabanLite 符號、Programmable Motion Generation 的誤差函式程式碼、Unreal 狀態機 JSON 規格），再交給生成模型、物理控制器或引擎執行。已上市的遊戲（PUBG Ally、inZOI）也是讓 LLM「選動作／下指令」，由行為樹與既有動畫執行，而不是讓 LLM 生成肢體動作。
- **VLM 審美有明確邊界**：NextMotionQA（2026 preprint）顯示 VLM 評審在粗粒度判斷與人類專家高度一致（Cohen's κ = 0.70），但在細部、逐身體部位的判斷崩潰（κ = 0.10，系統層級相關係數甚至變成 −0.146）。因此 Fable 5.2 的視覺審查適合把關「整體讀得懂、節奏、剪影、語意對不對」，腳滑、穿模、迴圈接縫、四元數翻轉等細節必須交給腳本化的量測（如 keyframe-coach 的 audit.py）。
- **推薦工作流程**：Fable 5.2 負責「動作意圖→關鍵姿勢表／狀態機規格」的規劃與最終審美；Haiku 5.5 負責透過 MCP（Blender／Unity／Unreal／Godot）落實關鍵幀、匯出與跑檢查腳本；每一輪都輸出多視角截圖或 GIF，先過自動檢查再交 Fable 看圖。自訂 skill 的核心應是「中介表示 schema＋可執行檢查清單＋固定的視覺審查提示」，而不是一長串動畫原則說明。

## Key Findings

1. **LLM 直接當動作生成器仍落後專用模型。** PlanMoGPT（arXiv 2506.17912，Chuhao Jin 等，2025 preprint）摘要指出 text-to-motion 仍有顯著效能差距：「LLM-based methods lag far behind non-LLM methods」，並稱其方法把長序列 FID 從 0.380 改善到 0.141；MotionGPT3（ICLR 2026）在 HumanML3D 上文字對齊 R@1 達 0.553，高於 MoMask 的 0.521，但品質指標 FID 為 0.208，遠差於 MoMask 的 0.045。這意味著「LLM 骨幹」帶來的是語意理解與對齊，而非動作品質。
2. **「LLM 規劃＋專用執行器」是 2024–2026 的主流範式**，涵蓋 token 級（Motion-Agent，ICLR 2025）、符號級（LaMoGen，CVPR 2026）、接觸級（UniHSI，ICLR 2024 Spotlight）、約束程式級（Programmable Motion Generation，CVPR 2024）、關鍵幀＋物理修正級（Re2MoGen，arXiv 2604.17807；ICMPG，arXiv 2606.26981）。
3. **自我評估—修正迴圈有實證收益。** IRG-MotionLLM（ECCV 2026）把「生成→評估→修正」交錯進同一模型，論文消融實驗顯示評估與修正任務能提升文字—動作對齊，且多輪修正持續改善結果。\[1\]
4. **評估指標本身不可盡信。** 傳統的腳滑、穿模指標與人類感知的相關性很低（PP-Motion 報告 Penetration 指標 PLCC 僅 0.169、Skating 0.219），FID 等特徵空間指標也被 NextMotionQA 指出與人類感知相關性弱。\[2\]\[3\]實務上必須「量測指標＋人／VLM 粗粒度審查」並用。
5. **業界上市案例都是「LLM 選擇／指揮，傳統系統執行」。** KRAFTON 的 PUBG Ally 由 2B 參數 SLM 做決策、行為樹處理移動與戰鬥；inZOI 的 Smart Zoi 由 0.5B 模型從有限動作集合中挑選動作。\[4\]\[5\]\[6\]\[7\]生成式動作目前只用在臉部（Audio2Face）與離線製作工具（NVIDIA Kimodo、Unity AI Animate、HY-Motion）。
6. **工具鏈已成熟到可由 Claude Code 直接操作**：Blender 有官方連接器與多個 MCP server，Unity（CoplayDev／IvanMurzak）、Unreal（GenOrca、UEAgent、mcp-unreal）、Godot（godot-mcp）都已有動畫狀態機與關鍵幀相關工具。\[8\]\[9\]\[10\]\[11\]\[12\]\[13\]
7. **社群 skill 中品質最好的特徵是「會自己量測、會自己看」**：keyframe-coach 要求先問清楚匯出目標與風格、用影格規劃時間、以 audit.py 檢查迴圈接縫與腳滑，再從側面與遊戲鏡頭兩個角度檢視結果；\[14\]這正是研究文獻中「分解＋驗證＋視覺回饋」的工程化版本。

## Details

### 1. 學術研究全景（2024–2026）

#### 1.1 五種「LLM 參與動作規劃」的範式

| 範式 | 代表工作（年份／狀態） | LLM 輸出什麼 | 誰負責低階動作 | 對遊戲開發的啟示 |
|---|---|---|---|---|
| A. 動作即語言（motion token） | MotionGPT（NeurIPS 2023）、MotionGPT-2（arXiv 2410.21747）、MotionGPT3（ICLR 2026）、PlanMoGPT（arXiv 2506.17912，preprint） | 離散動作 token | VQ-VAE 解碼器 | 需微調專用模型；與通用 Claude 工作流程關聯低 |
| B. LLM 分解＋專用生成器 | Motion-Agent（ICLR 2025）、CoMA（arXiv 2412.07320，preprint） | 原子動作描述序列、局部編輯指令 | MotionLLM／T2M 模型，再串接 | 「把長指令拆成原子動作」可直接移植到 prompt 設計 |
| C. LLM→符號／中介表示 | LaMoGen（CVPR 2026）、UniHSI（ICLR 2024） | LabanLite 符號序列；關節—物件部位接觸鏈 | 符號解碼器；統一 RL 控制器 | 最適合遊戲：中介表示人類可讀、可審查、可版本控管 |
| D. LLM→程式／約束 | Programmable Motion Generation（CVPR 2024） | 誤差函式程式碼（由原子約束組合） | 對預訓練模型潛在碼做最佳化 | 「LLM 寫約束、最佳化器滿足約束」可對應到引擎 IK／腳本 |
| E. LLM→關鍵幀＋物理修正 | Re2MoGen（arXiv 2604.17807）、ICMPG（arXiv 2606.26981，preprint） | 關鍵姿勢的關節位置、原子動作基元 | 姿勢先驗最佳化＋物理感知修正 | 對應「關鍵姿勢表→補間→物理清理」的傳統動畫流程 |

各範式的關鍵細節：

- **Motion-Agent（ICLR 2025）**：以 GPT-4 處理對話與分解，MotionLLM 負責文字↔動作轉換，透過「分解再串接」生成任意長度的複雜動作，並支援多輪編輯；論文也展示多人生成範例。\[15\]\[16\]\[17\]限制是串接本身仰賴訓練資料中的原子動作分佈。
- **CoMA（arXiv 2412.07320）**：先讓 GPT-4o 改寫提示，刪除資料集中不存在的描述（例如「在榻榻米上摔倒」），改用從訓練資料檢索到的術語；再把每段動作拆成「全域基礎生成＋局部身體編輯」，因為現有模型對「邊走邊舉左手放右手」這類空間組合動作表現差。\[18\]這直接說明：**LLM 規劃時必須把詞彙對齊到下游執行器實際「會的」動作。**
- **LaMoGen（CVPR 2026）**：以舞譜 Labanotation 改造出 LabanLite 符號表示，LLM 透過檢索增強提示組合符號序列（不需微調 LLM），再解碼為動作；作者聲稱在自建 benchmark 與兩個公開資料集上優於先前方法，並強調可解釋性與可控性。\[19\]\[20\]
- **UniHSI（ICLR 2024 Spotlight）**：LLM Planner 接收語言指令與場景資訊，輸出 Chain of Contacts（「人體關節—物件部位」接觸對的步驟序列），由統一控制器逐步執行；專案頁坦承「多角色互動」目前只在指令層級實現。\[21\]\[22\]
- **Programmable Motion Generation（CVPR 2024）**：把任意控制任務拆為原子約束並寫成誤差函式；作者測試 20 個任務讓 GPT 自動寫程式，失敗模式主要是「選錯不等式運算子」或「加入過多且錯誤的物理約束」，但 LLM 也會提出人工未想到的新約束。\[23\]\[24\]
- **ICMPG（arXiv 2606.26981，preprint）**：明確指出 LLM 方法「能理解開放詞彙並組合高階計畫，但常產生違反物理約束的動作」，因此讓 LLM Planner 拆成原子基元，再以語意＋物理獎勵做修正。\[25\]\[26\]

#### 1.2 物理角色控制與語言

- NVIDIA／Xue Bin Peng 系列是主線：PADL（2022）→ SuperPADL（SIGGRAPH 2024，結合 RL 與行為複製、可擴展到數千段動作）→ MaskedMimic（SIGGRAPH Asia 2024／ACM TOG，把物理角色控制統一成「遮罩動作補全」，支援文字、關節目標、場景等多模態部分約束，並可在模式間無縫轉換）。\[27\]\[28\]\[29\]\[30\]程式碼整合在 NVLabs ProtoMotions。\[31\]
- 2026 年延伸到接觸密集的全身物件互動（LYRIC，arXiv 2609.19688）與以擴散策略做語言驅動人形控制（SCRIPT，arXiv 2605.22894），均為 preprint。\[32\]\[33\]
- **對遊戲開發者的意義**：這些是研究用的模擬控制器，需 Isaac 類模擬環境與 RL 訓練，短期內不適合小團隊直接導入；但其「LLM 規劃高階目標、物理控制器負責可行性」的分工，與遊戲中「LLM 決策、行為樹／動畫系統執行」同構。

#### 1.3 HSI、多角色、長時序與編輯

- **HSI**：UniHSI 的接觸鏈是最值得借鏡的中介表示——遊戲裡「坐下、拿杯子、開門」都可以寫成「哪個骨骼要接觸哪個物件部位、依序幾步」，正好對應引擎中的 IK target 與 animation notify。
- **多角色**：Social Agent（arXiv 2510.04637）讓 LLM 依場景與對話規劃兩名角色的初始站位與核心關節軌跡，再以 guidance 控制擴散策略輸出。\[34\]目前多角色工作多停留在「LLM 規劃站位與時序，生成器各自執行」。
- **長時序**：Motion-Agent 與 CoMA 都採「分解→分段生成→串接／過渡」。這與 2505.21531 的發現一致：多步驟動作會累積錯誤，所以分段必須在每段結束處定義清楚的銜接姿勢。
- **編輯**：CoMA 的「基礎動作＋局部編輯」與 FineMoGen、CoMo、FrankenMotion（CVPR 2026）等逐身體部位方法，說明動作編輯最好以「部位＋時間區間」為單位下指令。\[2\]

#### 1.4 評估方法與 benchmark

- **常用指標**：文字對齊（R-Precision、MM-Dist）、分佈品質（FID、Diversity）、物理合理性（腳滑距離、Footskating Frame Ratio、地面穿透深度與頻率、漂浮、jerk／jitter），整理於 Motion Generation survey（arXiv 2507.05419）。\[35\]
- **T2MBench（arXiv 2602.13751，preprint）**：針對分佈外提示的綜合評分，權重為地面穿透 0.15、腳滑 0.15、身體穿透 0.15、抖動 0.15、腳漂浮 0.10、姿勢品質 0.10、動態程度 0.10，以及「LLM 評估的物理合理性」0.10——LLM\[36\] 評審已被納入正式指標，但只佔一小部分。
- **指標效度問題**：PP-Motion（ACM MM 2025）顯示穿透與腳滑指標與人類判斷的相關性很低（PLCC 0.169／0.219），因此「數字好看」不等於「看起來對」。\[3\]
- **VLM 當動畫評審（最重要的證據）**：NextMotionQA（arXiv 2606.04773，2026 preprint，Tübingen／MPI）以 Gemini-3.1-Flash 當評審、對照 60 位人類評估者與九種 T2M 方法：\[2\]
  - V1 單一動作：實例層級 r = 0.774、κ = 0.701、系統層級 r = 0.966；
  - V2 組合動作：實例層級降到 0.495、κ = 0.346，但系統排名仍完全一致（r = 1.000）；
  - V3 逐部位細粒度：κ = 0.104，系統層級 r = −0.146（與人類偏好反向）。\[2\]
  - 同一研究也發現「方向（前後左右平移）」是所有 VLM 的共同弱點，且 VLM 找出錯誤的能力遠高於修正錯誤的能力（Gemini-3.1-Flash 找出 76.8% 的錯誤片段，但只正確修正 44.9%）。\[2\]
- **實用的 VLM 評審提示結構**：〈Video Models are Excellent Motion Models〉（arXiv 2611.32432，preprint）的評審提示先要求模型「描述每段影片中觀察到的動作」，再分別回答「哪段較符合文字（含所有動作、時間順序、同時動作）」與「哪段較自然（考慮腳滑、漂浮、抖動、不合理姿勢、僵硬部位）」——先描述、\[37\]後判斷，且把語意與自然度拆開評分。

#### 1.5 已知失敗模式與有效的提示／推理策略

| 失敗模式 | 證據 | 對策 |
|---|---|---|
| 直接輸出關節參數效果差 | 2505.21531（使用者先前已讀） | 改輸出中介表示（關鍵姿勢語意描述、接觸鏈、符號） |
| 高自由度部位（手、脊椎）與多步驟動作錯誤累積 | 2505.21531；CoMA | 階層式粗到細；分段並明確定義銜接姿勢 |
| 用了下游模型不會的詞彙 | CoMA 先改寫提示到資料集術語 | skill 內建「可用動作／骨骼名稱詞彙表」 |
| 違反物理（漂浮、穿模、平衡） | ICMPG、Re2MoGen | 物理修正或引擎內 IK／地面對齊＋自動檢查 |
| 約束邏輯寫錯（不等式方向、多餘約束） | Programmable Motion Generation | 約束程式要經單元測試或可視化驗證 |
| 方向／左右參考系混淆 | NextMotionQA（方向是最弱軸；BABEL 標註本身也有觀察者 vs 角色左右的歧義） | 中介表示強制使用「角色本地座標」並註明\[2\] |
| VLM 細部審查失準 | NextMotionQA V3 κ = 0.10 | 細節交給腳本量測，VLM 只做粗粒度把關\[2\] |

有實證支持的策略：分解與階層（2505.21531、Motion-Agent、CoMA）、搜尋（Re2MoGen 的 MCTS）、生成—評估—修正迴圈（IRG-MotionLLM）、檢索增強詞彙對齊（LaMoGen、CoMA）、渲染後 VLM 回饋（CoMA 使用 VideoChat2 作為 VLM）。\[18\]\[38\]

### 2. 業界與遊戲引擎實務

#### 2.1 商業與開源動作生成工具

- **Unity**：Muse 已於 2025 年 10 月 1 日退役，由 Unity 6.2 起的 Unity AI 取代；Unity AI 的 Generators 提供 Unity 自家 text-to-animation 模型與 Kinetix 的 video-to-animation 模型，需消耗 Unity Points。\[39\]\[40\]依套件原始碼說明，Unity.AI.Animate 會把 AI 服務回傳的「逐幀、逐關節變換 JSON」轉成 Humanoid AnimationClip（映射到 muscle 值），僅支援人形骨架。\[41\]
- **Tencent HY-Motion 1.0**（arXiv 2512.23464，2025 年 12 月 30 日開源）：DiT＋flow matching，標準版 1.0B、Lite 版 0.46B 參數，輸出 SMPL-H 骨架動作；依 Tencent Hunyuan 3D Digital Human Team 的論文摘要，訓練流程為「large-scale pretraining on over 3,000 hours of motion data, high-quality fine-tuning on 400 hours of curated data, and reinforcement learning from both human feedback and reward models」，涵蓋 6 大類、200 多種動作類別。（注意：部分中文媒體誤寫為「百億／10B 參數」，以官方 GitHub 的 1.0B 為準。）\[42\]\[43\]
- **NVIDIA Kimodo**：以 700 小時光學動捕資料訓練的文字＋約束驅動動作擴散模型；NVIDIA 2026 年 11 月技術部落格稱其為首個整合進 Unreal Engine 5.9 Preview guided animation 框架的 AI 動作模型，可在 Sequencer 中用文字、樣條路徑與目標姿勢生成動作——**定位是離線製作工具，\[44\]\[45\]\[46\]非即時遊戲 AI**。
- **Cascadeur**：定位是「AI 輔助關鍵幀」而非生成器（AutoPosing、AutoPhysics、Animation Unbaking），適合在 AI 產出後由人手修姿勢、弧線與時間。**DeepMotion\[47\]\[48\] SayMotion**、**Rokoko Vision AI** 提供文字→動作；Move.ai、Plask、DeepMotion Animate 3D 主要是影片動捕。\[47\]\[49\]這些工具都以文字或影片作輸入，本身並非以 LLM 做規劃；比較性評論多出自 SEO 型網站，**沒有受控 benchmark 比較其動作品質**。\[49\]

#### 2.2 工作室公開經驗：LLM 如何連到角色動作

| 案例 | 年份 | 機制 | 已公開數據 | 來源性質 |
|---|---|---|---|---|
| KRAFTON PUBG Ally | GDC 2026 演講；2026 年 6 月 17–30 日公開測試 | SLM 為「決策核心」，事件驅動；遊戲動作交給**行為樹**執行，移動、瞄準、即時戰鬥由行為樹以遊戲 tick 速率處理（System 1／System 2 分工）；KRAFTON 以超過一千名玩家（「over a thousand players」）的回饋調校系統 | Mistral-NeMo-Minitron 2B，量化後可在 8GB VRAM GPU 執行；後期改為工具呼叫代理，每循環呼叫工具 3–5 次；範圍限一張地圖（Sanhok）、一種模式（AI Duo） | NVIDIA 技術部落格 Q&A、KRAFTON AI 部落格（技術性） |
| KRAFTON inZOI Smart Zoi | 2025 年 3 月 28 日搶先體驗 | 從**有限動作集合**中選擇動作（單次推論、無工具使用、每事件一次） | Minitron 0.5B | KRAFTON AI 部落格（技術性）、NVIDIA GeForce News（偏行銷）\[4\]\[5\]\[7\]\[50\]\[51\] |
| Ubisoft Teammates | 2025 年 11 月 21 日公開；依 Ubisoft News，已與「a few hundred players」進行封閉測試 | 依玩家語音指令即時回應與行動；設計師設下「圍欄」讓 NPC 在世界觀內即興 | 未公開模型大小、延遲、動作數 | Ubisoft News（偏行銷）；GTC 2026 S81739 演講可能有細節 |
| NVIDIA Audio2Face-3D | 2025 年 9 月 24 日開源 | LLM 文字→TTS→音訊→臉部 blendshape | SDK 採 MIT 授權 | NVIDIA 技術部落格\[52\]\[53\] |

結論很一致：**上市遊戲讓 LLM 決定「做什麼」，由行為樹／動畫狀態機決定「怎麼動」**；生成式全身動作尚未出現在即時遊戲玩法中（就本次找到的公開資料而言）。媒體試玩也有負面評價——Gizmodo 原文寫道「PUBG Ally is a bad friend and worse co-op buddy」，inZOI 的 AI 規劃看起來像「乏味版 The Sims」。

#### 2.3 讓 LLM 直接操作 DCC／引擎的 MCP 工具

- **Blender**：Blender Lab 提供官方連接器，Claude 可在開啟的場景中執行 Python、截圖與渲染；社群版 ahujasid/mcp-for-blender 依第三方追蹤站 Beeknoee 的快照約 36.1k 星（另一追蹤站 GStars 記錄 32.4k，各站數字不一）。專注遊戲動畫的有 peterbobwalton/BlenderMcp（validate_rig、export_animation_for_unreal、render_animation_frames、viewport_screenshot）與 pakkio/mcp-blender（關鍵幀烘焙、修正 Unity −90° X 軸問題的 FBX 匯出）。\[54\]\[55\]
- **Unity**：CoplayDev/unity-mcp（MIT）的 manage_animation 可操作 Animator、AnimationClip、AnimatorController，manage_sprite 可「切 sprite sheet→建 clip→建 Animator controller」一條龍；IvanMurzak/Unity-MCP 的 Animation 擴充可新增參數、狀態與轉換（例如 AddTransition("Idle","Walk","Speed","Greater",0.1)）。\[12\]\[56\]
- **Unreal**：GenOrca/unreal-mcp 提供 anim_blueprint（建立 AnimBP、locomotion 狀態機）、retarget（IK Rig／Retargeter）與 vision（擷取視窗畫面並標註 actor）；UEAgent 的 build_anim_state_machine 以**單一 JSON 規格、可冪等重跑**的方式建立狀態、轉換與規則；remiphilippe/mcp-unreal 可查詢 AnimBP 狀態機與 blend space。\[9\]\[10\]\[11\]
- **Godot**：alexmeckes/godot-mcp 有 8 個動畫工具，包括建立帶關鍵幀的 Animation 資源、設定 AnimationPlayer／AnimationTree、產生狀態機與 blend space 規劃。\[13\]

「以單一 JSON 規格冪等地建立狀態機」這個設計（UEAgent）特別值得採用：它讓 LLM 只需產出一份可審查、可 diff 的規格，而不是一連串容易出錯的單步操作。

### 3. Claude Code skill／agent 資源評估

| Skill／資源 | 範圍 | 優點 | 疑慮 | 適用性 |
|---|---|---|---|---|
| Guilherme-M-Mateus/keyframe-coach | Blender 3D 遊戲動畫（走路循環、審查、匯出 Unity／Unreal／Godot／Roblox） | 先問匯出目標、風格、loop vs one-shot、in-place vs root motion；以影格規劃時間、pose-to-pose；audit.py 唯讀檢查迴圈接縫、腳滑、四元數翻轉、引擎會丟棄的 scale key、缺少 overlap 與 twinning；完成前從側面與遊戲鏡頭檢視 | 作者在 Claude Opus 5.5 上各只跑一次有／無 skill 對照（n = 1），屬示範而非評測 | **高**，是目前最接近「研究建議工程化」的範本\[14\]\[57\]\[58\] |
| EL4CTEO/blender-skills（blender-animation） | Blender 關鍵幀、F-curve、NLA、Mixamo／BVH 重定向、root motion 抽取 | 涵蓋重定向與烘焙到遊戲骨架 | 需 Blender 5.2+ | 高（3D 管線）\[8\]\[59\] |
| GenielabsOpenSource/spine-animation-ai | Spine 2D 骨架：拆部件、建骨架、走路／待機／跑／攻擊、Spine Web Player 預覽 | 以 SIFT＋RANSAC 對位部件，輸出 .json＋.atlas＋.png | 依賴 Gemini 生成部件圖集；約 520 星 | 中高（2D 骨架）\[60\]\[61\]\[62\]\[63\] |
| asaeed/sprite-animation-skill | 2D sprite：手繪幀、分段 2D rig、3D 烘成 sprite sheet | 視覺、技術、執行期三種檢查分開 | 作者明言其檢查工具「不能證明解剖品質或視覺通過」 | 中高（2D 逐幀）\[64\] |
| Aseprite「animate」skill（pebbly） | 從關鍵姿勢建 idle／walk／run／attack 循環、加 tag、以 filmstrip 審查 | 強調「未標 tag 的幀引擎無法使用」等實務規則 | 需先依其 rig 流程分層 | 中（像素風）\[65\] |
| summer「sprite-sheet」skill | 生成 sprite sheet 並接上 Godot AnimatedSprite2D | 提供逐幀 img2img 與單次整張生成兩種路徑 | 作者自評單次整張生成「快但不可靠」 | 中（原型）\[66\] |
| zhuyansen/awesome-3d-skills | Blender／Unity／Godot／Unreal MCP 與 skill 清單 | 每項附安全分級（SAFE／CAUTION） | 清單非評測 | 作為索引\[58\] |

**2D 與 3D 的差異處理**：

| 面向 | 2D sprite／逐幀 | 2D 骨架（Spine、DragonBones、Live2D） | 3D 骨架 |
|---|---|---|---|
| LLM 可直接編輯的資料 | 幀序列、時間、tag（Aseprite JSON） | 骨架 JSON（骨骼、slot、keyframe） | 引擎／DCC 的 Python 或 C# API、FBX |
| 主要失敗模式 | 幀間角色不一致、迴圈斷裂、腳步「滑行」 | 部件旋轉軸心錯、穿插、變形破圖 | 腳滑、穿模、四元數翻轉、root motion 錯誤、重定向失真 |
| 有效檢查 | filmstrip 一覽圖＋迴圈 GIF | Web Player 預覽＋骨骼角度範圍檢查 | 腳部速度量測、迴圈接縫比對、多視角渲染 |
| LLM 最適合做的事 | 規劃關鍵姿勢與時間表、寫切圖與匯入腳本 | 規劃骨架階層與關鍵幀、寫 JSON | 規劃關鍵姿勢、寫 bpy／引擎腳本、建狀態機 |

### 4. 實務建議：Haiku 5.5（執行）＋ Fable 5.2（規劃／審查／審美）

#### 4.1 推薦工作流程

| 步驟 | 負責模型 | 輸入 → 輸出 | 理由 |
|---|---|---|---|
| 0. 需求釐清 | Haiku 5.5 | 使用者需求 → 釐清問題清單（引擎、骨架、風格、loop、root motion、FPS、鏡頭） | 機械化提問，照抄 keyframe-coach 的「先問」清單即可 |
| 1. 動作意圖拆解 | **Fable 5.2**（advisor） | 需求 → 結構化動作計畫（分段、原子動作、銜接姿勢、接觸點） | 分解與階層是研究中最關鍵、最難的推理步驟 |
| 2. 關鍵姿勢表 | **Fable 5.2** | 動作計畫 → 每個關鍵姿勢的語意描述＋少數關鍵骨骼的角度範圍＋影格號 | 姿勢語意與節奏是「審美」決定，且直接輸出關節數值容易出錯 |
| 3. 狀態機／blend tree 規格 | Fable 5.2 起草，Haiku 5.5 驗證 schema | → 單一 JSON 規格（狀態、轉換條件、參數、blend space） | 結構決策交給強模型，格式檢查交給便宜模型 |
| 4. 實作 | Haiku 5.5 | 規格 → MCP 呼叫／bpy／C#／GDScript；匯出 | 照規格執行，失敗可快速重試 |
| 5. 自動量測 | Haiku 5.5 | 執行 audit 腳本 → 量化報告（腳滑、接縫、翻轉、穿模、幀數、tag） | 細節錯誤用腳本抓，比 VLM 可靠 |
| 6. 渲染 | Haiku 5.5 | 側視＋正視＋遊戲鏡頭三視角截圖、迴圈 GIF、2D 則輸出 filmstrip | 單一正面視角會漏掉背面與方向問題 |
| 7. 視覺審美審查 | **Fable 5.2**（`model: fable` subagent） | 圖片＋量測報告＋原始意圖 → 先描述、再分項評分、再列具體修正 | 只要求粗粒度判斷：剪影可讀性、節奏、重量感、語意是否符合 |
| 8. 修正迴圈 | Haiku 5.5 執行，最多 2–3 輪 | 修正清單 → 回到步驟 4 | 對應 IRG-MotionLLM 的生成—評估—修正；設上限避免無限迴圈 |

設計原則：
- **Fable 只看「結構化文件＋圖片」，不看大量程式碼**，以節省強模型 token；Haiku 負責把結果整理成可審查的格式。
- **把 VLM 評分限縮在它可靠的範圍**：依 NextMotionQA，請 Fable 判斷「這是不是在揮手」「節奏是否拖沓」「剪影是否清楚」，不要請它判斷「左手腕在第 14 幀是否多轉了 10 度」。
- **方向一律用角色本地座標**，並在截圖上標註角色正面方向，對策是 NextMotionQA 揭露的方向弱點。

#### 4.2 建議的中介表示法

建議三層表示，由粗到細，每層都可被人或 Fable 審查：

1. **動作腳本（自然語言＋時間軸）**：例如「0–12 幀：預備（重心下沉、手臂後擺）；12–18 幀：出拳（右肩領先、髖部旋轉）；18–30 幀：收招回到待機」。
2. **結構化 JSON 動作計畫**（建議欄位）：
   - `clip`：名稱、fps、總幀數、loop、root_motion、目標引擎與骨架；
   - `segments[]`：起訖幀、原子動作、意圖、動畫原則提示（預備、跟隨、緩入緩出）；
   - `key_poses[]`：幀號、姿勢語意描述、關鍵骨骼的角度範圍（只寫少數關鍵骨骼）、接觸點（借鏡 UniHSI 的「骨骼—物件／地面」接觸鏈）；
   - `constraints[]`：例如「支撐腳在 0–10 幀不得水平位移超過 1 cm」「首尾幀姿勢一致」，可直接轉成 audit 檢查（借鏡 Programmable Motion Generation 的約束程式化）；
   - `acceptance`：自動檢查門檻與視覺審查問題清單。
3. **狀態機定義 JSON**：狀態、進入條件、轉換（來源、目標、參數、比較子、門檻、過渡時間）、blend space 軸與取樣點；以單一檔案冪等套用（仿 UEAgent 的 build_anim_state_machine）。

#### 4.3 自訂 skill 設計大綱（`character-motion-planner/SKILL.md`）

```
---
name: character-motion-planner
description: 規劃並實作遊戲角色動畫（3D 關鍵幀、2D sprite／Spine、動畫狀態機）。當使用者提到動作、動畫、走路循環、攻擊動作、狀態機、blend tree、sprite sheet、root motion 時使用。
---
## 0. 先問（缺一不可）
引擎與版本／骨架類型與骨骼命名／2D 或 3D／風格（寫實、卡通、像素）／fps 與幀數／loop 或 one-shot／in-place 或 root motion／遊戲鏡頭角度
## 1. 規劃（呼叫 advisor：Fable）
- 產出 motion_plan.json（schema 見 references/schema.md）
- 規則：先分段→再關鍵姿勢→最後才是細部；不得直接輸出完整逐幀關節數值
- 詞彙只能使用 references/vocab.md 中的骨骼名稱與動作詞
- 方向一律使用角色本地座標
## 2. 實作（Haiku）
- 依 motion_plan.json 透過 MCP 建立關鍵幀／狀態機；每次修改後讀回確認
## 3. 自動檢查（scripts/audit.*，唯讀）
- 迴圈接縫、支撐腳滑動、四元數翻轉、穿地、引擎會丟棄的 scale key、未標 tag 的幀、狀態機中無法到達的狀態與缺少回到 Idle 的轉換
## 4. 渲染
- 側視／正視／遊戲鏡頭三張關鍵姿勢合成圖＋迴圈 GIF（2D：filmstrip）
## 5. 視覺審查（subagent model: fable）
- 先逐段描述「看到的動作」，再分別評分：語意符合度、可讀性（剪影）、節奏與重量感、動畫原則
- 只做粗粒度判斷；細節以 audit 報告為準
- 輸出：通過／不通過＋最多 5 條具體修正（指明段落與幀號）
## 6. 修正迴圈：最多 3 輪；仍不通過則交回人類並附報告
## references/
schema.md、vocab.md、principles.md（12 原則精簡版＋遊戲特有規則：可取消窗口、hit frame、root motion）、engines.md（Unity／Unreal／Godot 匯出差異）
```

自我評估標準（寫進 skill，作為「完成」定義）：
- 所有 audit 項目通過或附上說明；
- 視覺審查的語意符合度與可讀性兩項皆為「通過」；
- 狀態機每個狀態都可到達、且都有回到預設狀態的路徑；
- 匯出檔能在目標引擎無警告匯入。

## Caveats

- **證據強度分級**：
  - *已驗證（同儕審查會議）*：UniHSI（ICLR 2024）、Programmable Motion Generation（CVPR 2024）、Motion-Agent（ICLR 2025）、MaskedMimic（SIGGRAPH Asia 2024）、SuperPADL（SIGGRAPH 2024）、MotionGPT3（ICLR 2026）、LaMoGen（CVPR 2026）、IRG-MotionLLM（ECCV 2026）、PP-Motion（ACM MM 2025）。
  - *preprint*：NextMotionQA、Re2MoGen、ICMPG、PlanMoGPT、CoMA、T2MBench、LYRIC、SCRIPT、Social Agent、〈Video Models are Excellent Motion Models〉、2505.21531。
  - *推測／作者自評*：社群 skill 的效果全部未經受控評測（keyframe-coach 為 n = 1 示範）；本報告的 Haiku／Fable 分工是依研究結果推論的設計建議，尚無直接比較兩種模型分工的實驗。
- **研究與遊戲的落差**：學術 benchmark 多用 SMPL 人體與 HumanML3D／AMASS 資料，與遊戲的非人形、風格化角色與引擎骨架差距大；AMASS、BABEL、HumanML3D 也是禁止商用的研究授權。\[2\]
- **VLM 評審結果來自單一研究**（NextMotionQA，60 位評估者、每版 20–50 段影片），樣本不大；\[2\]Fable 5.2 的實際視覺判斷能力可能不同，建議自建 10–20 段已知好壞的動畫做校準。
- **工具資訊變動快**：MCP server 與 skill 的星數、工具數與功能都是 2026 年 10–12 月的快照；部分工具比較文章來自 SEO 型網站。安裝第三方 MCP／skill 前應檢查其能否執行任意程式碼（多數 Blender／Unreal MCP 允許執行任意 Python）。
- **業界案例資訊有限**：Ubisoft Teammates 未公開技術細節；inZOI 的動作集合大小與延遲未公開；PUBG Ally 早期報導的 8B 模型與 2026 年測試版的 2B 模型不同——KRAFTON 在 NVIDIA 技術部落格 Q&A（2026-06-25）證實有蒸餾（「We distilled all of that into the on-device student model」），但教師模型只稱「a larger teacher model」，未說明參數量。

## Sources

1. [IRG-MotionLLM: Interleaving Motion Generation, Assessment and Refinement for Text-to-Motion Generation (arXiv:2512.10730)](https://paperswithcode.co/paper/2512.10730)
2. <https://arxiv.org/pdf/2606.04773>
3. [PP-Motion: Physical-Perceptual Fidelity Evaluation for Human Motion Generation](https://hcsi.cs.tsinghua.edu.cn/Paper/paper25/MM2025_Sihan%20Zhao_PP-Motion_Physical-Perceptual%20Fidelity%20Evaluation%20for%20Human%20Motion%20Generation.pdf)
4. [NVIDIA Redefines Game AI With ACE Autonomous Game Characters](https://www.nvidia.com/en-us/geforce/news/nvidia-ace-autonomous-ai-companions-pubg-naraka-bladepoint/)
5. [NVIDIA ACE Autonomous Game Characters Debut This Month In inZOI & NARAKA: BLADEPOINT MOBILE PC VERSION](https://www.nvidia.com/en-us/geforce/news/nvidia-ace-naraka-bladepoint-inzoi-launch-this-month/)
6. [Q&A: How KRAFTON Built PUBG Ally, a Co-Playable Character Powered by NVIDIA ACE | NVIDIA Technical Blog](https://developer.nvidia.com/blog/how-krafton-built-pubg-ally-a-co-playable-character-powered-by-nvidia-ace/)
7. [From Workflow-Based SLM to Autonomous Agent: Evolving PUBG Ally's Architecture | KRAFTON AI](https://www.krafton.ai/blog/pubg_ally_nemotron/)
8. [Claude 3D animation (Dec 2026): Blender, three.js, skills](https://getkeyframes.com/blogs/guides/claude-3d-animation)
9. [GitHub - remiphilippe/mcp-unreal: MCP server that gives AI coding agents (Claude Code, Cursor, etc.) full control over Unreal Engine 5.7 projects — headless builds & tests, Blueprint editing, actor manipulation, procedural mesh generation, and UE API documentation lookup. · GitHub](https://github.com/remiphilippe/mcp-unreal)
10. [GitHub - GenOrca/unreal-mcp: Unreal Engine MCP Server: Control UE5 with Claude & AI Agents. Supports Python and C++ for custom tool development. · GitHub](https://github.com/GenOrca/unreal-mcp)
11. [build\_anim\_state\_machine - UEAgent](https://glama.ai/mcp/servers/CarlxsMG/UEAgent/tools/build_anim_state_machine)
12. [Unity-MCP/extensions/Animation/README.md at main · IvanMurzak/Unity-MCP · GitHub](https://github.com/IvanMurzak/Unity-MCP/blob/main/extensions/Animation/README.md)
13. [GitHub - alexmeckes/godot-mcp · GitHub](https://github.com/alexmeckes/godot-mcp)
14. [Release v0.1.0 · Guilherme-M-Mateus/keyframe-coach · GitHub](https://github.com/Guilherme-M-Mateus/keyframe-coach/releases/tag/v0.1.0)
15. [Motion-Agent: A Conversational Framework for Human Motion Generation with LLMs](https://www.alphaxiv.org/abs/2405.17013)
16. [Published as a conference paper at ICLR 2025](https://proceedings.iclr.cc/paper_files/paper/2025/file/77c6ccacfd9962e2307fc64680fc5ace-Paper-Conference.pdf)
17. [Motion-Agent: A Conversational Framework for Human Motion Generation with LLMs \[Quick Review\]](https://liner.com/review/motionagent-a-conversational-framework-for-human-motion-generation-with-llms)
18. [CoMA: Compositional Human Motion Generation with Multi-modal Agents](https://arxiv.org/pdf/2412.07320)
19. [CVPR Poster LaMoGen: Language to Motion Generation Through LLM-Guided Symbolic Inference](https://cvpr.thecvf.com/virtual/2026/poster/37790)
20. [LaMoGen: Language to Motion Generation Through LLM-Guided Symbolic Inference](https://arxiv.org/html/2603.11605v1)
21. [UniHSI: Unified Human-Scene Interaction via Prompted Chain-of-Contacts](https://xizaoqu.github.io/unihsi/)
22. [Unified Human-Scene Interaction via Prompted Chain-of-Contacts](https://arxiv.org/html/2309.07918v1)
23. [Programmable Motion Generation for Open-Set Motion Control Tasks](https://arxiv.org/pdf/2405.19283)
24. [Programmable Motion Generation for Open-Set Motion Control Tasks](https://www.computer.org/csdl/proceedings-article/cvpr/2024/530000b399/20hU6cnCPJe)
25. [In-Context Model Predictive Generation: Open-Vocabulary Motion Synthesis from Language Models to Physics](https://arxiv.org/pdf/2606.26981)
26. [In-Context Model Predictive Generation: Open-Vocabulary Motion Synthesis from Language Models to Physics](https://arxiv.org/html/2606.26981)
27. [\[PDF\] MaskedMimic: Unified Physics-Based Character Control Through Masked Motion Inpainting](https://www.semanticscholar.org/paper/MaskedMimic:-Unified-Physics-Based-Character-Masked-Tessler-Guo/5e669e2a900d124d96f7128955e9e5122130d96f)
28. [MaskedMimic: Unified Physics-Based Character Control Through Masked Motion Inpainting](https://www.alphaxiv.org/abs/2409.14393)
29. [Paper page - MaskedMimic: Unified Physics-Based Character Control Through Masked Motion Inpainting](https://huggingface.co/papers/2409.14393)
30. [Xue Bin (Jason) Peng](https://xbpeng.github.io/)
31. [GitHub - DanielTruong99/MaskedMimic: Masked Mimic 🥷: Unified Physics-Based Character Control Through Masked Motion Inpainting · GitHub](https://github.com/DanielTruong99/MaskedMimic)
32. [LYRIC: Language-Driven Physics-Based Character Control for Contact-Rich Whole-Body Object Interaction](https://arxiv.org/pdf/2609.19688)
33. [SCRIPT: Scalable Diffusion Policy with Multi-stage Training for Language-driven Physics-Based Humanoid Control](https://arxiv.org/pdf/2605.22894)
34. [Social Agent: Mastering Dyadic Nonverbal Behavior Generation via Conversational LLM Agents](https://arxiv.org/pdf/2510.04637)
35. [Motion Generation: A Survey of Generative Approaches and Benchmarks](https://arxiv.org/html/2507.05419v1)
36. [T2MBench: A Benchmark for Out-of-Distribution Text-to-Motion Generation](https://arxiv.org/html/2602.13751)
37. [Video Models are Excellent Motion Models](https://bytez.com/docs/arxiv/2611.32432/paper)
38. [IRG-MotionLLM: Interleaving Motion Generation, Assessment and Refinement for Text-to-Motion Generation — Lacuna](https://lacuna.tiptreesystems.com/work/irg-motionllm-interleaving-motion-generation-assessment-and-refinement-for-text/wrk_a99795193880002873a30a0ac0444211)
39. [About Muse Animate](https://docs.unity3d.com/Packages/com.unity.muse.animate@1.2/manual/index.html)
40. [Unity rolls out Unity AI in Unity 6.2](https://www.cgchannel.com/2025/08/unity-rolls-out-unity-ai-in-unity-6-2/)
41. [com.unity.ai.generators/Modules/Unity.AI.Animate/README.md at master · needle-mirror/com.unity.ai.generators · GitHub](https://github.com/needle-mirror/com.unity.ai.generators/blob/master/Modules/Unity.AI.Animate/README.md)
42. [GitHub - Tencent-Hunyuan/HY-Motion-1.0: HY-Motion model for 3D human motion or 3D character animation generation. · GitHub](https://github.com/Tencent-Hunyuan/HY-Motion-1.0)
43. [Tencent Shocks the Market! 10 Billion Parameter Text-to-3D Motion Generator Open-Sourced, Making Game NPCs Come to Life in One Click!](https://news.aibase.com/news/24167)
44. [NVIDIA: Kimodo is the first AI motion-generation model in Unreal Engine 5.9 Preview’s guided animation framework; In-Game Inferencing SDK 1.8 expands on-device character AI](https://ffoolabs.com/en/ai-en/nvidia-kimodo-ue59-igi-en/)
45. [What’s New for Game Developers: AI Animation and RTX Tools](https://developer.nvidia.com/blog/whats-new-for-game-developers-ai-animation-and-rtx-tools-2/)
46. [NVIDIA Logo Spatial Intelligence Lab](https://research.nvidia.com/labs/sil/projects/kimodo)
47. [Best Cascadeur Alternatives (2026): Free & Open Source](https://aimocapfree.com/cascadeur-alternatives/)
48. [AI Animation Generators for Game Devs: Pick by Pipeline (2026)](https://sekin.in/rokoko-for-full-pipelines-plask-for-indie-phone-video-motion/)
49. [AI Animation Generators for Game Developers (2026): Which Tool Fits Your Stage](https://www.itechguides.com/ai-animation-generators-for-game-developers/)
50. [NVIDIA Redefines Game AI With ACE Autonomous Game Characters](https://www.nvidia.com/en-my/geforce/news/nvidia-ace-autonomous-ai-companions-pubg-naraka-bladepoint)
51. [Nvidia's AI characters are about to transform how we see video games](https://www.creativebloq.com/entertainment/gaming/nvidias-ai-characters-are-about-to-transform-how-we-see-video-games)
52. [NVIDIA open-sources Audio2Face AI to bring realistic lip-sync to 3D avatars](https://gadgetbond.com/nvidia-audio2face-ai-voice-animation-open-source/)
53. [ACE for Games](https://developer.nvidia.com/ace-for-games)
54. [GitHub - pakkio/mcp-blender · GitHub](https://github.com/pakkio/mcp-blender)
55. [GitHub - peterbobwalton/BlenderMcp · GitHub](https://github.com/peterbobwalton/BlenderMcp)
56. [CLI Reference](https://coplaydev.github.io/unity-mcp/reference/cli)
57. [GitHub - Guilherme-M-Mateus/keyframe-coach: Claude Code skill that animates in Blender like a game animator: walk cycles, audits, and Unity/Unreal/Godot export. · GitHub](https://github.com/Guilherme-M-Mateus/keyframe-coach)
58. [GitHub - zhuyansen/awesome-3d-skills: MCP servers and skills that let AI agents work in 3D: Blender, Unity, Godot, Unreal, CAD, Three.js and 3D model generation. By type, each security-graded. English / 中文. · GitHub](https://github.com/zhuyansen/awesome-3d-skills)
59. [blender-animation by blender-skills, skills-hub.ai](https://skills-hub.ai/skills/el4cteo-blender-skills-blender-animation)
60. [spine-animation-ai/SKILL.md at main · GenielabsOpenSource/spine-animation-ai · GitHub](https://github.com/GenielabsOpenSource/spine-animation-ai/blob/main/SKILL.md)
61. [Spine Animation AI Skill for 2D Characters](https://uichemy.com/design-skills/spine-animation/)
62. [GenielabsOpenSource/spine-animation-ai — 2 AI agent skills](https://devsly.io/best-skills/GenielabsOpenSource/spine-animation-ai)
63. [spine-animation — genielabsopensource/spine-animation-ai](https://www.skills.sh/genielabsopensource/spine-animation-ai/spine-animation)
64. [GitHub - asaeed/sprite-animation-skill: Shared Claude Code and Codex skill for producing and validating quality sprite animations · GitHub](https://github.com/asaeed/sprite-animation-skill)
65. [Animate (Grade A) - Claude Skill](https://www.skillsdirectory.com/skills/with-pebbly-animate)
66. [sprite-sheet](https://www.claudepluginhub.com/skills/summerengine-summer/sprite-sheet)
