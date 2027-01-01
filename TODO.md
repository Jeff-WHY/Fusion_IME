# 開發任務與驗收紀錄

**繁體中文** · [English](TODO.en.md)

進度只在本頁維護。產品優先級見[需求](keyboard_requirements.md)，不等於實作次序。設計見[架構與流程](DEVELOPMENT.md)。

**[R7](#r7) 只追加試用已驗；待決：缺詞及詞幹改寫。D1 實機驗收仍待重測 Codex、滑鼠及 Shift。** 使用者要求「繼續下一項」時只取第一個依賴已完成的未勾選項。若明確指定里程碑，按依賴順序做到該里程碑終點。文件審查不代表授權開始實作、安裝、部署或改變桌面。

2026-12-31｜核心 `6c88c16`：乾淨副本離線 62 過、12 略，`D=data` 完整內建及 Aspell 各 74 過。下方為各階段歷史；桌面指令只在 Linux 線執行。
2026-12-31｜Linux `7db37c4`：乾淨副本離線 62 過、12 略，內建完整 74 過，可攜 CLI 13 組通過。`desktop/package.sh` 建立 d2.6；依下方方案 B 指令跑六組隔離 IBus（18／6／2／2／2／2，普通模式另略 3）、四組 GTK（含 384 次 R7 操作）及故障復原均通過。未安裝；未重跑缺少元件的 fmt／Clippy。下一步：Ubuntu 日常桌面驗收。


## 已有證據（非引擎驗收）

- [x] R0 公開資料基線：`research/probe.py` 核對七份資料的 SHA-256，結果見 [results.txt](research/results.txt)。[重現方法](research/README.md#重現及下一步)。只測文字資料，沒有 Rust 執行結果、桌面相容性或效能數據。

## Phase 1A.1｜離線精確查詢（A1 → A5）

只用 Rust、固定小樣本和明確指定的公用資料目錄。禁止把下載、完整詞庫、私人紀錄、Python 執行環境或桌面服務變成預設 Rust 測試的前提。此里程碑不做近似匹配、詞語切分、英文、真記憶或平台整合。

- [x] **A1｜建立可測的最小 Rust 核心。** 專案根目錄建立 Cargo 套件、鎖檔及已確認可用的工具鏈設定，分開函式庫與命令列入口。按[共用候選契約](keyboard_requirements.md#phase-1-前置約束輸入方案註冊與共用候選)建立候選型別、最小註冊表及查詢接口，預留可注入的策略與匹配路徑資料（不實作完整設定解析），用測試替身驗證：啟用時可查、停用或 `can_handle=false` 時不查、重置後無殘留。零來源應回空集合，不崩潰。交付一條離線測試指令及輸出。只做 A1 時在此停止，不實作正式碼表或引入平台依賴。
- [x] **A2｜碼表載入及合併。** 依賴 A1。讀取 [sources.tsv](research/sources.tsv) 的三代 `cj3.txt` 與五代 `Cangjie5_HK.txt` 對應檔，以清單第一欄為本機檔名，含來源摘要校驗。保留原序、來源、註記、別碼、字面 `z`、`zxaa` 的 U+3000。測缺檔、錯誤摘要、壞行、重複碼、同字異碼。全量統計逐欄對照 R0。輸入格式見[調研](research/README.md)。
- [x] **A3｜精確查詢及可解釋排序。** 依賴 A2。另讀 `rime-essay_essay.txt` 和 `OpenCC_TSCharacters.txt`，預設轉換不需反向表、英文或粵拼檔；硬過濾另核對字形分類證據與未知字處理。實作 `query <碼> --explain`，記錄資料路徑參數及可複製命令。先驗原碼集合，再驗繁轉簡及穩定排序。加入文字設定控制轉換、禁簡及保留，測 C1–C3、P1–P3 的 A3 分支；無英文空位。若索引落盤，另測格式不相容與安全重建。
- [x] **A4｜等長萬用查詢。** 依賴 A3。實作前、中、尾、連續及全未知 `z`，分開保留原碼與萬用路徑，完整精確結果可取回。測 C4–C5 及 P3 的萬用分支；不把 `≈` 或繁簡衍生數量計入精確數。
- [x] **A5｜整合與基線量測。** 依賴 A4。重播 C1–C5、P1–P3 的 1A 分支，對照小樣本與固定全量資料；測最佳化建置下的冷啟動、預熱單次查詢 P99、RAM 和磁碟用量，留下環境、樣本數及重跑指令。沒有完整資料時只報小樣本通過，不標全量完成。這不是平台按鍵至畫面的延遲。

### 中文測試對照

全量數字只適用於[固定版本](research/sources.tsv)。原碼／萬用集合在加繁簡對應、近似字和其他來源**之前**分開計數；C1–C6 的前五名則以預設策略最終顯示結果驗收。不可把以下輸入硬編為特例。

| 案例 | 輸入 | 預期結果 |
|---|---|---|
| C1 | `mwyl`、`mwsl`、`ab` | 前兩者分別從三代及五代得到「面」；`ab` 的「明」只顯示一次，保留兩代來源 |
| C2 | `wirm`、`wmgi` | 前者原碼為「國」「㽣」，首選「國」，另有「国」在前五；後者首選「国」，不反向補「國」 |
| C3 | `zxaa`、`anmk`、`abmk` | 原碼分別含 U+3000、含「𨳨」、無單字。不能在 A3 要求分詞結果 |
| C4 | `zb`、`azc`、`bkzzf` | 不含字面 z 的等長萬用集合分別為 62、7、9 字；`zb` 另有 10 個原碼符號。`明`、`鷄` 分別進 `zb`、`bkzzf` 前五，顯示 `= 明 日月 (AB)`、`= 鷄 月大竹日火 (BKHAF)` |
| C5 | 小樣本僅含 `ab` 明、`aa` 昌、`bkhaf` 鷄、`za` 引號 | `az`、`zz` 的萬用結果均為明和昌，不跨碼長；`za` 字面引號與萬用命中的昌均可選；普通 `ab` 不顯示完整碼 |
| C6 | `abmk`、`anmk`、`gi`（A6 起） | 前兩者均能找到「明天」，誤按不掩蓋原碼「𨳨」；另查 `gi` 得「去」。離線按鍵重播階段再驗完整「明天去」 |

## Phase 1A.2 → 1B｜中文容錯、再混合英文

- [x] **A6｜中文容錯與分詞。** 依賴 A5。從 `rime-cantonese_jyut6ping3.words.dict.yaml` 補充香港詞彙，不引入粵拼操作；優先搜尋兩至四字詞，不截斷長輸入。驗 C6、短碼干擾及已知位錯一碼的 `≈`；近似搜尋不得刪除 C4 的原始精確集合。預留 P6 的碼限定覆寫。重測 P99，分開記錄候選召回與前五命中。
- [x] **B1｜離線按鍵狀態機。** 依賴 A6。先處理 1B 的[邊界問題](DEVELOPMENT.md#四尚未定案的邊界行為)，重播組字、取消、游標、跨頁 5→6→7→8 及 6→5、Tab／Space／數字／Enter。以假前端記錄上屏及學習事件，不存真實歷史。支援部分選字與可選回呼，驗 P9、P11 的組字分支。
- [x] **B2｜英文方案 C 與共用排序。** 依賴 B1。驗證英文庫和資料授權，接精確、補全、糾錯及大小寫；測缺英文庫時中文可用。完成設定檔、觸發條件、校準、來源重疊去重、首五保留及穩定翻頁，執行[混合案例](keyboard_requirements.md#原型驗收案例)。完成手動調權、可選反向生成及碼限定規則，驗 P1 反向分支、P4–P7、P9，凍結中英重播基線。
- [x] **B2.1｜原生可攜 CLI。** 分別在隔離環境驗證 Linux PowerShell 7、Windows x64 PowerShell 5.1／7。下載七份固定檔、拒絕損壞資料、重播解壓後 CLI 並跑全量測試。不做 Windows TSF 或桌面整合。[指南](TESTING.md)。
- [x] **B3｜擴充邊界。** 依賴 B2。只新增測試來源、註冊項和設定，完成[模擬第三來源驗收](keyboard_requirements.md#phase-1-驗收模擬第三來源mock-provider)。加測 P8。如果必須改核心，先記錄未通過原因、修正 B2 並重建基線，再獨立重測；不下載拼音詞庫。

## D1.1｜交給 A1–D1 維護者的修正清單

2026-12-29 · [試用回饋](RANKING_FEEDBACK.md) · [Fusion 架構提案](FUSION_ARCHITECTURE.md) · [正式需求](keyboard_requirements.md)。**目標：讓同一串按鍵在核心及桌面得到一致、可撤銷、可解釋的結果。** A1–B3 不重做。D1 已有隔離原型，並非實機通過；方案 A 允許 D2 試用版並行。本清單建議先修日常輸入，再擴充預測；不改既有里程碑的完成狀態。

### D1.1 的程式分工（納入 0–5，不另開重構）

沿用 `src/lib.rs` 的 `Provider`、`Registry` 及 `Path`。語言（language）決定輸出範圍；輸入方案（provider）負責解碼；字形／字音（shape-based / phonetic）是方案分類，不是兩個必經的執行層。`script` 表示書寫系統，不用於判斷方案。可為實際修正抽出有測試的 Rust 模組，不預建空目錄、新進程或第二套註冊表。

| 修正 | 放在哪裏 | D1.1-5 加驗（沿用 `tests/third.rs` 的模擬中文來源） |
|---|---|---|
| R1 | 倉頡提供整碼命中證據；`src/policy.rs` 合併時只對倉頡路徑套用此優先規則 | 另一 `zh` 來源也提供整碼單字與切分詞，固定其原始分數與設定，確認其獨立分數及相對順序不變；不要求混排位置不變。 |
| R3 | `src/session.rs` 在查詢前按語言篩選，接收結果時再檢查 `Path.language` | 含大寫時倉頡與另一純中文來源的 `query` 呼叫數都不增加；刪去最後一個大寫後兩者恢復。不可只檢查 `provider_id == "cangjie"`。 |
| R2、R5 | 共用組字與提交邏輯管理撤銷及自動空格；平台只執行可安全驗證的編輯 | 模擬來源也能撤銷部分選字；取消不寫入記憶，最終提交不重複。桌面不按倉頡碼或方案名稱分支。 |

### 修正順序與完成條件

- [x] **D1.1-0｜先對齊規格及失敗案例。** 逐項先用固定小樣本重現，再改對應模組。R1 是建議的預設排序；R3 取代「不因首字母大寫硬切」，R5 僅修訂「標點不回刪」；同步兩版需求、README、舊測試及例子後才按新規則驗收。R2 補入部分選字規則。不要把回饋當成已實作。先釐清部分選字後又編輯餘碼時的撤銷順序、引號歧義及中文標點輸入途徑，不能自行新增快捷鍵。
- [x] **D1.1-1｜R1，整碼單字優先（A3/A6/B2）。** `src/policy.rs` 目前四碼詞基分 900、單字 800。在預設、無歷史下，同一倉頡輸入的完整直接單字（`Literal`、消耗全碼、非衍生）優先於切分出的兩字詞；不是全面降低詞頻或提高所有單字。`phqm` 第一為「性」，「心生」仍可選；另造一組高頻詞碰撞防止硬編碼。`abmk` 保留「明天」，前綴「明」不獲優先；`anmk` 保留「𨳨」和容錯「明天」。驗萬用、英文保留、禁簡、固定排名及穩定翻頁；`--explain` 顯示優先原因及來源。
- [x] **D1.1-2｜R2，可撤銷的部分選字（B1/B3/D1）。** `src/session.rs` 修正前移除前綴並立即呼叫 `on_select`。以組字內的撤銷堆疊（undo stack）保存原碼、已選片段、游標及選取位置；恢復時重查並淘汰舊候選版本。`cangjie Tab` → `[金門]gjie`（括號只示意，仍在組字）→ Backspace 恢復 `cangjie` 及候選 → 再退格得 `cangji`。測兩次部分選取逐層復原、Esc 整段取消、失焦／重設清空。撤銷不提交、不學習；檢查回呼副作用，必要時延後，最終只對保留的勝出路徑各通知一次。用 `tests/mixed.rs`、`tests/third.rs` 計數，桌面驗組字及游標。
- [x] **D1.1-3｜R3，大寫只查英文（B2/D1）。** 在 `Session` 查詢前、`src/chinese.rs` 轉小寫前檢查未確認原文，並於接受延遲結果時套用相同限制；不是看 Caps Lock 或只藏首五項。`Cangjie`、`iPhone`、`USB`、`Zb`、`bkZZf` 所有頁均無中文，英文停用或無命中也不回退中文；Enter 保留原文。`zb`、`bkzzf` 仍支援萬用查詢。測中間插入、刪掉最後一個大寫、快取及舊版本選取；用替身確認未呼叫中文來源。
- [x] **D1.1-4｜R5，標點及安全上屏（B1/D1）。** 先在核心與模擬前端標明本次英文選詞所加的空格，再接 `desktop/bridge.rs`、`desktop/ibus.c`。現有介面只送提交字串，且一般可列印鍵只轉送 ASCII 至核心；須驗證實際標點事件及應用程式游標周邊文字（surrounding text）能力。僅在同一欄、游標未移、無選區、可證明緊鄰空格屬於引擎時調整。手動空格、移動、切焦、重設、私密欄位或證據不足時不刪字、不吞鍵、不重複輸入；私密欄位不取上下文。無安全支援時記為降級，不算完整通過。
  - 覆蓋 Tab、Space、數字及其他英文選詞入口。`␠` 表示一個空格，游標在末端：`hello␠` + `,` → `hello,␠`；`Really␠` + `?!` → `Really?!␠`；`firmware␠` + `，版本` → `firmware，版本`。普通中文接續仍為 `更新firmware␠版本`。中文 `、，。「」` 不補空格；未選詞的 `ab.`、`ab6` 仍先送原文。
  - 逐例重播 R5 全表、行首及相鄰標點、`He said "hello" yesterday.`、`Hello (world) again.`、`don't`、`Jeff's`。保留標點次序，驗最終文字、游標、提交和學習次數；不能只測字串替換。
- [x] **D1.1-5｜整合驗收（依賴 1–4）。** 跑下列指令及本頁 D1 隔離測試，補 `desktop/test_bus.py`、`desktop/test_gtk.py` 的真實欄位案例；記憶關／開各跑一次（僅臨時資料）。核對 P8–P11 適用分支、取消、故障復原、長大寫及快速退格的延遲第 99 百分位（P99），與同環境舊基線分列。逐項記錄前後結果、未測及阻塞；隔離通過不勾 D1。另待實機 Ubuntu 24.04／26.04 GNOME Wayland、四角、125%／150%、雙鍵盤、F13–F20、快捷鍵及不同應用程式標點降級驗收。

### 架構缺口與後續邊界

- [ ] **D2-R4｜下一詞，非 D1.1 阻塞。** `src/recent.rs`／`tests/recent.rs`：分開測公共、已學習及無可信結果（不顯示）。`hello → world` 僅示範。選英文後 Tab 選第一、Shift+數字預設只在中文後選有效格，Alt+數字放行，Space／數字照常輸入；移動及切焦清除舊預測。驗 R5 空格、P9–P10、清除及重啟，不讀私人歷史。
- [x] **F-pre｜Fusion 基礎。** 見[測試替身](tests/fusion.rs)及頁尾交接。D1 實機仍待驗。
  - [x] **F-pre-A｜共用詞庫。** 共用詞面、頻率、來源及字形證據，各方案獨立建碼索引，缺倉頡碼不刪共用詞。
  - [x] **F-pre-B｜分離偏好及歷史可見性。** 舊全局設定相容、按來源過濾、固定勝出路徑、歷史另存版本檔，不遷移舊檔。

### 修正前基線與重跑

2026-12-29 · 本機離線 18 通過、9 略過。七份公開資料、預設 CLI：`phqm` 心生 1007 > 性 946；`abmk`、`anmk` 首項明天；`Zb` 仍有中文「有」；R2 退格後仍選金門、餘碼 `gji`。本次未重跑全量測試、IBus 或實機；CLI `:keys` 不接受 `,`，R5 必須另測前端。既有 D1／D2 紀錄是舊基線。

```bash
cargo test --locked --offline
cargo build --release --locked --offline
for q in phqm abmk anmk cangjie Zb; do
  target/release/keyboard query "$q" --data data --explain
done
printf ':keys cangjie Tab Backspace\n:q\n' | target/release/keyboard interactive --data data
```

## RC1–RC3｜候選排序試用

與 A 階段 C1–C3 分開。[方案 C 及可信度](RANKING_FEEDBACK.md) · [正式需求](keyboard_requirements.md)。不取代 D1 實機驗收，不覆寫 B2 凍結名次。

- [ ] **RC1** 先用固定可信度等級測整碼覆蓋及持續 Shift。驗首兩位穩定、回退、修飾鍵、焦點、登出、固定、保留及 R3/R5。明列 `anmk` 舊基線差異。
- [ ] **RC2** 用未見樣本校準 E1–E6，對照 Q1-B/C、Q2-B 有／無有限英文加權。記錄誤搶、召回、棄權、首五、延遲及解說。驗收前以真實英文證據重跑 RC1。
- [ ] **RC3** 只在未保障位置比較語境、歷史與空白設定，驗證模式不漂移、保障位不退化。R4 另計。

## 後續工作（不屬 Phase 1）

- [ ] **D1｜IBus 前端。** 依賴 B3。先隔離測試，不替換現用鍵盤。驗收焦點與取消、橫排四角、快捷鍵、雙鍵盤、故障復原及[雙版本相容性](research/runtime.md)。先同進程；保留 IPC 切換點，實際比較時用同一事件集。
- [ ] **D2｜下一詞與短期記憶。** 依賴 D1。區分公共預測、近期詞對及最近詞面板，分別跑無歷史與已學習樣本；驗證重啟、清除、敏感欄位不讀寫、預測鍵位及 P9–P10。真正的無歷史下一詞模型及授權待選。
- [ ] **D3｜獨立聽寫。** 依賴 D1，與 D2 無相依。整句一次提交，驗證取消、切焦點、不寫入記憶及 P11 語音分支。無須等長期個人化，不預設啟動麥克風。
- [ ] **Windows TSF**：薄型 DLL＋獨立 Rust 引擎。實驗欄位不等於系統驗收；[跨機交接](GIT_WORKFLOW.md)。
- [ ] **延後且各自立項**：長期個人化、手動別碼檔、其他語言、旋鈕／HID、文法檢查。發布前逐項檢查[再分發條件](research/README.md#5-授權與維護)及排除私人資料。

## 候選策略驗收矩陣

**已驗 P1–P8 及 P9、P11 的組字分支；其餘待測。** 按[正式策略](keyboard_requirements.md#候選策略層candidate-policy-layer)分階段驗收，不另起引擎。用同一執行檔、固定樣本和初始分數，逐項改設定並重播，最後恢復基線比對文字、順序、來源及動作。檢查全部頁面，不只首屏。沒有獨立來源時才可把「未生成」等同「不顯示」。

| 編號／階段 | 操作 | 必須觀察到的結果 |
|---|---|---|
| P1／A3、B2 | 預設 → 關繁轉簡 → 還原，重播 C2 | `wirm` 的衍生「国」消失再恢復，`wmgi` 直接「国」全程存在；不反補「國」。不改索引或重編譯。B2 另用小樣本顯式開啟反向生成，`wmgi` 可補「國」但不循環；關閉後恢復 |
| P2／A3 | 用 `儘 → 尽／侭` 及繁簡同形樣本 | 預設只補唯一明確對應，歧義不任意選第一個，不重複共用字；可解釋各來源 |
| P3／A3、A4 | 完全禁簡，測 `wirm`、`wmgi`、`ab`、`mwyl`，另測 `zmgi` 和混排測試詞「中国 test」 | 「国」及含它的詞全部消失，「明」「面」仍可選。`zmgi` 萬用原始集合仍有「国」，可見集合無；沒有合格項時回空列表 |
| P4／B2 | 固定 `wirm` 樣本，直接「國」第一，降權令衍生「国」自然第六；另有四個合法項 | 保留開時「国」進前五，關保留後在第六，禁簡後不在任何頁；其他五項完整遞補。只關保留但提高分數仍可自然進前五 |
| P5／B2 | 分別僅改語言、字形、來源、匹配類別、字詞權重 | 每次用兩項可區分的樣本驗相對次序及分數理由，無關項分數不變。降權不等同過濾，相同文字多來源不加倍 |
| P6／B2 | 只提升 `anmk`＋明天、只隱藏 `wirm`＋国，同時嘗試固定被隱藏項 | `abmk` 的「明天」分數與 `wmgi` 的「国」不變；隱藏勝過固定。對不存在的匹配加權或固定不生造候選，不改拆碼及學習資料 |
| P7／B2 | 固定樣本原序甲乙丙丁戊己，依序固定丙、丁到第 2 位；再隱藏丙；另測目標位置越界、首五已全固定且另有保留要求 | 按暫定衝突規則，先得甲丙乙丁戊己，隱藏後甲丁乙戊己。越界不留洞，已固定位置不被保留擠出；禁用者即使最高權重也不可固定 |
| P8／B3 | `ab` 重疊回呼案例；模擬來源另直接提供 `wirm` → 国。分別關轉換、停模擬來源、禁簡、隱藏該碼該字 | 同字一項，來源可追溯，勝出路徑回呼一次。只關轉換仍有獨立「国」；再停模擬來源則消失。禁簡或條件隱藏均封鎖全部相同輸出路徑 |
| P9／B1、B2、D2 | 以測試注入新策略版本後回放舊快照選取及延遲回覆（不要求檔案熱載入）；分別停單方案、停整個語言、關英文保留、全部停用 | 舊項無回呼、提交或學習；其他已啟用方案仍可用，禁用語言不從其他來源或預測重現。僅關英文保留仍可自然入榜。無效位置由後頁合法項遞補，全停不佔鍵。設定錯誤可診斷、不部分生效 |
| P10／D2 | 使用臨時測試目錄，預置高分「国」、共用字、詞對及個人別碼。禁簡、重啟、查組字／預測／最近詞，再恢復；另測 `wirm` 限定隱藏 | 禁止項不能由歷史復活或用面板 Enter 選取。無查詢碼時不沿用 `wirm` 隱藏；設定切換前後比對別碼、記錄內容和次數不變，解除後原資料重現。私密模式不讀寫或顯示歷史 |
| P11／B1、D3 | 禁簡時輸入 `WiRm` 按組字 Enter；模擬聽寫回傳「中国 test」 | 分別原樣提交 `WiRm`、`中国 test` 各一次，不補空格、不學習；取消或焦點失效的語音仍不提交 |

## 交接規則

每完成一項，在下表附可重跑指令、結果和限制，再勾選、更新頁首下一項。未測、阻塞、只寫文件不算通過。已有 Cargo 專案後，至少執行 `cargo fmt --check`、`cargo test --locked --offline`；有 Clippy 時再執行 `cargo clippy --locked --offline --all-targets -- -D warnings`。缺工具或依賴要明說，不自行更改系統。更新基準須解釋差異，不能直接把新輸出覆蓋成預期值。

| 項目 | 驗證及限制 |
|---|---|
| R0 | 2026-12-28：`python3 research/probe.py "$D"` 與 [results.txt](research/results.txt) 比對；修正 U+3000 後兩表合併為 139,221 組。僅限七份指定資料。 |
| 文件 | 2026-12-28：7 組雙語文件，143 個本機連結及章節錨點通過檢查；`git diff --check` 通過。僅文件驗證，不變更開發進度。 |
| A1 | 下方離線測試：註冊、重置及命令列入口；7 通過，4 項全量測試略過。 |
| A2 | 全量：三代 116455/102544/524/0、五代 132441/103602/1524/0、合併 139221/103943/1949/0（碼字組／字形／含字面 z 組／超長）。逐欄符合 R0，逐組核對反查。 |
| A3 | C1–C3、P1–P3 的 1A 分支、設定及解說通過；無落盤索引。 |
| A4 | C4 萬用去重 62/7/9，`zb` 另有 10 個字面符號。C5 四筆樣本、P3 萬用及全未知逐組比對通過。 |
| A5 | 全量共 11 通過，含 CLI；格式與 Clippy 通過。[量測原始值](research/a5.txt)。停在 A6 前。 |
| A6 | C6、短碼、香港詞、部分選字、C4 精確集合及已知位錯一碼。純中文召回 9/9，首五 8/9。 |
| B1 | 模擬方向鍵、跨頁、提交、失焦、回呼、舊版失效、P9／P11 組字及假預測按鍵通過。無歷史或語音。 |
| B2 | P1 反向、P4–P7、P9、中英重播及缺英文詞頻檔通過。停在 B3 前。 |
| B2.1 | 2026-12-29 · [2e48932 原生 CI](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52346289901)：Ubuntu 24.04 pwsh 7.6.10、Windows Server 2022 PowerShell 5.1.20348.6016 及 pwsh 7.6.11 分別通過。詳見下方。 |
| B3 | 2026-12-29：[第三來源](tests/third.rs) 4/4 含 P8，只新增測試替身與註冊設定，不需改 B2。停用後 30 組 B2 快照、目標排名與 Tab 事件一致。 |
| D1 | 進行中。下方隔離測試不能取代雙版本實機及硬件驗收；方案 A 已允許 D2 並行。 |

## A5 基線

2026-12-28 · Ubuntu 24.04.5 x86_64，Ryzen 5 5500U，Rust 1.100.0，最佳化建置（release），零 Cargo 外部依賴。從根目錄以 Bash 執行，備妥 [CLI](DEVELOPMENT.md) 的五檔。本機使用現有本地版 rustfmt 及 Clippy（與 Rust 1.100 配套），重跑需相同工具在 PATH。

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored --nocapture
( export CARGO_TARGET_DIR=$(mktemp -d); for i in 1 2; do /usr/bin/time -f '%e s' cargo build --release --locked --offline; done )
cargo build --release --locked --offline --bin keyboard --example baseline
wc -c data/* target/release/keyboard
for i in {1..10}; do target/release/examples/baseline data cold; done
/usr/bin/time -f 'max RSS %M KiB' target/release/examples/baseline data
```

乾淨／無改動建置 1.08／0.01 秒。CLI 665,264 位元組；五檔 8,854,341 位元組（可選 ST 36,038）。10 次新進程從 main 至摘要驗證、記憶體建索引及首次 `wirm`，中位數 218.19 ms，範圍 212.41–226.33 ms；未清系統快取。預熱常駐／比例分攤記憶體（RSS／PSS）72,428／70,714 KiB，含壓力測試峰值 RSS 140,348 KiB。

每碼預熱一次再各跑 10,000 次，按最近秩（nearest rank）取完整排序結果就緒的 P99，不含輸出及結果釋放：`wirm` 2.445 µs、`zb` 43.441 µs、`bkzzf` 22.349 µs、`zz` 1.488 ms。另測 `zzzzz`（100 次，52,665 項）87.618 ms，超過暫定 50 ms 預算。不是按鍵至畫面延遲或常駐耐久測試。原始欄位為碼、可見數、次數、奈秒 P50／P95／P99／最大值。

分類 v1：固定 OpenCC ST 自含及需求確認的[共用字](research/shared.txt)視為共用；其餘 ST 鍵須有 TS 回證才算簡體專用。剩下 TS 鍵自含算共用，否則算繁體。漢字範圍內無證據者未知並保留。全表繁體 3,197、簡體 3,801、共用 1,147、範圍推定非漢字 5,241、未知 90,557。這是啟發式分類，不能保證所有字形均正確。未做反向生成。

## B2 重播

2026-12-28，A5 同機，備妥[七份固定資料](research/sources.tsv)。A5 數據是歷史紀錄，不代表新版排序器的預期輸出。格式及 Clippy 通過；離線 13 項、含全量共 20 項通過。[凍結案例](research/b2.tsv)依次為碼、目標、實測名次，按目標而非不重複輸入計數。召回 30/30，首選 23/30，首五 29/30。`bkzzg` 的 `≈ 鷄` 第十，需翻一頁。這是回歸樣本，不代表通用準確率。

[量測](research/b2-times.txt)依次為階段、碼、奈秒 P50／P95／P99／最大值。每碼預熱一次，完整替換組字 1,000 次，先停英文再測混排。11 種輸入中最高 P99 為純中文 0.279 ms、混排 0.728 ms。含同步等待英文回覆，不含繪製、啟動或 A5 五個 Z 壓力案例。不保證桌面延遲或逾時上限。

核對 `/usr/share/doc` 本機套件授權：GNU Aspell 0.60.8.1-1build1（LGPL-2.1+）、aspell-en 2020.12.07-0-1（SCOWL／Ispell 聲明）。以管線沿用 C++ 引擎，不新增原生綁定。SymSpell 詞頻源自 Google Books Ngram 及 SCOWL，僅本機測試，未核准再分發。香港詞彙來自 CanCLID 的 rime-cantonese（CC BY 4.0），只取詞面。見[資料說明](research/README.md#5-授權與維護)。不同詞典版本可能改變排名。全量重播需要上述工具，預設小樣本不需要。

```bash
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored --nocapture
cargo run --locked --offline --release --example mixed -- data
```

2026-12-28 · B2 長碼修正：上方指令重跑，離線 14、全量 21 項通過。`neccessay`、`neccessary`、`funciotnal` 首選依次為 necessary、necessary、functional，無倉頡單字。原 30 個凍結名次不變。上方量測為修正前紀錄。

## B2.1 可攜命令列

首次準備見[測試指南](TESTING.md)，離線 Cargo 指令前先 `cargo fetch --locked`。在 `codex/testing-b2` 重跑[工作流程](.github/workflows/portable.yml)可重現三個一次性工作。各用獨立解壓目錄、臨時家目錄及快取，路徑含中文和空格。`tests/download.py` 以各原生 PowerShell 的 `-NoProfile -NonInteractive -File` 測七檔下載、獨立核對 SHA-256、重跑不覆寫、損壞檔保留及下載失敗清理。`tests/portable.py` 驗證 13 組查詢及按鍵重播，Windows 另測缺檔時 `Start.cmd` 自動補回。三個工作均以無 Aspell 模式通過全量 21 項，本機 Linux 有／無 Aspell 也通過。已核對 ZIP 內容及 GitHub 摘要。未用 Wine，未測 TSF、桌面雙擊、SmartScreen 或受管理裝置政策。A5／B2 量測早於 RustCrypto 依賴與內建糾錯改動。

## D1 隔離測試

2026-12-29 · Ubuntu 24.04.5 amd64、IBus 1.5.29、GNOME Shell 46、GTK 3。備妥七份本機公開資料。若沒有開發標頭，可按下方指令只下載並解壓至 `target`，不安裝套件；若已安裝標頭則略過下載，使用 `SDK=/usr desktop/build.sh`。測試需要現有 GI、GNOME Shell、IBus、D-Bus 及開設私人通訊端權限。不要單獨執行腳本中的內層命令。

```bash
mkdir -p target/d1-sdk
(cd target/d1-sdk && apt download libibus-1.0-dev libglib2.0-dev)
for f in target/d1-sdk/*.deb; do dpkg-deb -x "$f" target/d1-sdk; done
desktop/build.sh
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored
desktop/isolated.sh /usr/bin/python3 desktop/test_bus.py
desktop/gtk-test.sh
desktop/isolated.sh /usr/bin/python3 desktop/test_recovery.py
```

- [IBus](desktop/test_bus.py)：13/13。第五個 `z` 的 P99 137.348 → 1.385 ms（各 100 輪；最終版同時預熱及停用 Aspell）。一般按鍵 P99 1.720 ms（118 次）、快速退格 1.139 ms（128 次），最高組別 P99 4.322 ms（`zz`）。含同步匯流排呼叫及待處理訊號，不含繪製。預熱後引擎 RSS／PSS 238252／231471 KiB，不含整個桌面。非長期耐久或大寫壓力結果。
- [GTK](desktop/test_gtk.py)：私人無頭 Wayland、虛擬按鍵及兩個真實輸入欄位。修正 `ab.` 和 `ab6` 順序，焦點、取消、五輪連打、編輯、快捷鍵及中英上屏通過。[故障復原](desktop/test_recovery.py)：組字期間終止隔離引擎，33.7 ms 後放行，明確重啟後共 1.14 秒內只提交一次「明」（單次樣本，並非自動重啟）。
- **未通過完整驗收**：仍需 24.04、26.04 實際 GNOME／Wayland，確認可見候選列四角、125%／150% 縮放、實體雙鍵盤、F13–F20 和桌面快捷鍵。未綁定鍵僅驗證匯流排直通。未修改系統輸入法，依方案 A 延後補驗。

## 2026-12-29 · 方案 A，D2 試用版

[安裝](DEVELOPMENT.md)。`desktop/test-install.sh` 和 `desktop/test-install.sh memory` 各用臨時家目錄、私有 IBus 及改道後的套件路徑。驗證發現引擎、自動啟動、D1 測試、公開接續、最近詞選取、私密欄位放行及清除；`cargo test --locked --offline --test recent` 測重啟及策略變更。沒有在日常桌面安裝。本次測試版預設不啟用記憶。公開接續用八股文詞尾及四組示範詞對，並非通用下一詞模型。跨語言校準、更廣泛品質測試及 D1 實機驗收仍待完成。

## D1.1 · 2026-12-29 · 僅自動驗收

- 0–1：重現首兩位倒置及合成高頻碰撞。`phqm` 現為性 946 > 心生 945（原 1007），只限制同碼倉頡切分路徑。`abmk`、`anmk`、別碼、覆寫、替身分數、P8 及 30 個 B2 目標均通過。
- 2–3：`cangjie Tab Backspace` 原為金門 + `gji`，現恢復 `cangjie`、游標 7。驗兩層撤銷、回呼次數、取消和過期回覆。`Zb` 原 84 項含明，現無中文；保留小寫萬用。取代舊大寫案例。
- 4：GTK 原重現 `hello ,`，現為 `hello, `；雙模式測連續標點、引號、括號、撇號、手動空格及中英接續。中文逗號經 IBus Unicode 按鍵及模擬周邊文字，其餘中文標點以 Rust 驗證。不支援者保留空格並放行原鍵，無法保證錯報上下文的客戶端。
- 5：格式、Clippy、離線 27 通過（9 略過）、有／無 Aspell 全量各 36 通過。封裝版 IBus 一般 15、記憶 3 項，兩種 GTK 測試均通過。隔離故障後 33.9 ms 放行、明確重啟共 1.136 秒。套件 `0.1.0~d2.2`，未安裝。D1 實機清單仍待驗，R4 和 F-pre 延後。
- 同機 release 桌面 Session、內建英文、固定字庫，各版本啟動一次（未清系統快取）：965 → 1000 ms，RSS 218948 → 218940 KiB。每串 100 輪，每鍵輸入／退格 P99（ms）：Q×128 0.446/0.448 → 0.446/0.445；`zzzzz` 1.681/1.694 → 1.974/2.139；`phqm` 0.115/0.103 → 0.101/0.087；`cangjie` 0.229/0.172 → 0.184/0.167。新版一般 IBus 大寫／退格 1.745/1.492 ms（各 128 次），不含繪製。單次比較不代表統計顯著。

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored
D=data KEYBOARD_NO_ASPELL=1 cargo test --release --locked --offline -- --include-ignored
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example d11
desktop/package.sh
desktop/test-install.sh
desktop/test-install.sh memory
desktop/gtk-test.sh
desktop/gtk-test.sh --memory
desktop/isolated.sh /usr/bin/python3 desktop/test_recovery.py
```

## 2026-12-30 · RC-v1、R3.1、R5.1、R6

使用者回報其他日常操作看來正常，不等於所有實機項目通過。Codex 空格失敗；F13–20 及 Ubuntu 26.04 未測。R3.1 GTK 通過 USB、STM32、FPGA、GPIO_PIN。Shift 互換下／my，同一引擎跨組字及失焦保留，未驗登出。隔離面板第二頁及預測第二格點擊通過。未針對應用程式寫死；延遲 GTK 重播四種回報操作通過，並非實際 Codex。仍須實機驗滑鼠移動與快捷鍵。RC1–3 保留使用者驗收與擴大校準，R4、F-pre 不變。

Rust 離線 33，有／無 Aspell 全量各 43。預設整碼首選覆蓋 110915/110915 個不含 z 的不同碼。[新基線](research/rc1.tsv)只互換 `anmk`，保留原 B2。套件 0.1.0~d2.3：隔離匯流排一般 17、記憶 4、延遲 1；GTK 一般／記憶／延遲及故障復原均通過。一般版 IBus P99 7.974 ms（196 一般鍵）、2.054 ms（128 大寫鍵），不含繪製。

RC-v1：E1 頻率至少 100 萬，C 在英優先下明確信任的詞至少 25 萬；E2 要求長度至少 4、log₂ 詞頻向下取整減編輯成本至少 18、成本不超過 2，與次佳不同詞差至少 3。E3–5 不保障，E6 原文。未推斷專業或私人詞庫。近期詞 +8、上詞與候選的相鄰詞對每次 +6（最多三次），僅限釋出位置。獨立小樣本：中文短碼 3、一般詞 3、技術詞 3、錯拼 4、多解 2、無結果 2。B／C／B+15：15 個有目標案例首選 13／14／13，首五各 15/15；17 個案例棄權 7／6／7；E2 首選 5/5，英文誤搶中文 0/3。C 明確信任 hi，非盲測增益。每碼替換 100 次，P99 0.174／0.182／0.172 ms。不代表普遍準確率。

```bash
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example coverage
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example intent
desktop/test-install.sh deferred
desktop/gtk-test.sh --deferred
```

2026-12-30 · R5.2 試用 `0.1.0~d2.4`：`cargo test --locked --offline` 34 通過、10 略過。格式、Clippy、`desktop/test-install.sh deferred`、`desktop/gtk-test.sh --deferred` 及一般 GTK 通過。空格組字游標為 1。新舊版 GTK 都未重現 `method BB`，仍待 Codex 實測。自動跨過右側空格及混合策略留待後續。

## 2026-12-30 · F-pre-A → F-pre-B

從共享 d2.4 工作樹而非 HEAD 起步。基線離線 34 過（10 略），有／無 Aspell 全量各 44。A 內建全量 45。最終離線 41 過（10 略）、兩種全量各 51，fmt、Clippy 通過。[38 組倉頡單開重播](examples/fusion.rs)在修改前、A 後、B 後的順序、證據、分數及消耗長度摘要一致：`1232be04e866dcc530adf9e63d6231b053da72c63611be9155ba185112a669a3`。非 z 整碼覆蓋 110915/110915。RC-v1 不變（𨳨、明天）。F2/F4/F5 及 F1/F3 可用小樣本部分通過，不代表真實第二方案、自選跨應用共用設定檔或 Windows 驗收。舊歷史原地保留，不讀取、不推測來源、不參與排序或最近詞。新檔 `recent.tsv.v2`，見[規則](DEVELOPMENT.md#f-pre-a--f-pre-b)。

同機 release、內建糾錯，各啟動一次，未清系統快取。d2.4／A／B：啟動 984／1097／1068 ms，RSS 218952／225884／225924 KiB。每鍵 P99 毫秒（輸入／退格，各 100 輪）：

| Input | d2.4 | A | B |
|---|---|---|---|
| Q × 128 | .00189/.00196 | .00196/.00196 | .00189/.00189 |
| zzzzz | 2.038/2.094 | 1.699/1.812 | 1.896/1.888 |
| phqm | .160/.121 | .093/.082 | .109/.094 |
| cangjie | .266/.210 | .184/.161 | .185/.168 |

隔離桌面：IBus 一般 17、記憶 4、延遲 1，GTK 三模式及復原通過（34.2 ms 放行，明確重啟共 1.195 秒）。一般 IBus 196 鍵 P99 7.658 ms，不含繪製。原 d2.4 套件未變。最後六行在測試建置印出的隔離目錄執行，不是在專案根目錄。下一步：本人驗 Codex `method BB`、滑鼠、縮放、雙鍵盤及 26.04。

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored
D=data KEYBOARD_NO_ASPELL=1 cargo test --release --locked --offline -- --include-ignored
for e in fusion coverage d11; do KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example "$e"; done
desktop/fusion-test.sh
```

```bash
desktop/test-install.sh
desktop/test-install.sh memory
desktop/test-install.sh deferred
desktop/gtk-test.sh && desktop/gtk-test.sh --memory
desktop/gtk-test.sh --deferred
desktop/isolated.sh /usr/bin/python3 desktop/test_recovery.py
```

## 初次使用測試 · 2026-12-30

四種模擬角色，不使用真實歷史。雙語重播 493 → 673/673（修正 172 組 Shift 手動導航及 8 組舊頁顯示）。純中文 24,000 組目標有重疊；每代 5,000 常用單字均進首五，生僻整碼壓過詞語仍屬設計。新手修正設定切換後顯示、當頁編號、說明、參數順序與按鍵整行驗證。純英文 Space 內建 1926 → 1932/1965，Aspell 1888 → 1931/1965。兩者 Enter 原文均 1965/1965。`printf`、`async`、`npm` 和多解漏字仍可能誤改。固定樣本不代表普遍準確率。

離線 44 過（11 略），全量兩模式各 55。隔離 d2.5 IBus 一般 17、記憶 4（含最近詞點擊）、延遲 1；GTK 三模式、復原及 Linux 可攜包冒煙測試通過。實體桌面、Codex、F13–20、Ubuntu 26.04 仍待驗。未安裝系統輸入法。

```bash
cargo build --locked --offline --release
KEYBOARD_NO_ASPELL=1 python3 tests/english_replay.py
python3 tests/english_replay.py
```

## R7

2026-12-31 · [英文接續需求](keyboard_requirements.md) · [R7a–p 驗收表](RANKING_FEEDBACK.md#r7)。已測只追加與降級；D1 實機項目保持開放。

- [x] **R7.0** 記錄目前基線，用固定欄位重現後綴碰撞，不能只用 CLI 單查片段。保留並行改動及現有 D2 試用功能。
- [x] **R7.1** 實作只追加的 Q1-C、Q2-C 及有證據才啟用的 Q2-B。重用 R5.2 上下文與失效機制、英文詞庫證據及全局策略。分開顯示、提交、學習文字，保留回呼身分。測 R7a–l、n–o，尤其 `update + d` 和 `word + s`。
- [x] **R7.2 / R7.3** 以 R7p 驗邊界，區分只插入及改寫詞幹。不可刪除已提交文字或自行推斷未確認的替換規則，列出待決事項。
- [x] **R7.4** 測 R7m 及未收錄詞對照，保留大小寫；小寫 `s` 不是通用英文觸發鍵。不為例字新增特例。
- [x] **R7.V** 逐例重播兩種確認鍵，核對最終文字、游標、組字、排名、消耗長度、單次上屏／回呼／學習及降級。跑離線、固定全量字庫有／無 Aspell、RC1、隔離 IBus 與 GTK Verified／Deferred，記憶開關只用臨時設定檔。分報失敗、缺詞、未測客戶端及效能。不改現用輸入法。

## 2026-12-31 · 預測快捷鍵方案 B

完成步驟 1–3 及 Linux 步驟 5。核對 fb77f8e、eb05237、1f53ec8，src/tests 僅四份共用 session/recent 及 intent/recent 測試檔有差異。未切分支，對齊 RAM 與延後確認。Shift 預設限中文後有效格，Tab 與滑鼠獨立，見[指南](DEVELOPMENT.md)。修改前離線 44 項；修改後離線 53 過、11 略，有／無 Aspell 全量各 64。格式及 Clippy 通過。六組私有 IBus（17/5/1/2/1/1）、GTK 一般、記憶、延遲及兩者合用、故障復原通過。首輪修正測試：Deferred 可處理 `!` 以提交符號，不代表選了預測。未安裝。實機提示、非美式佈局、Codex、F13–20、雙鍵盤及 Ubuntu 26.04 仍待驗。未執行步驟 4 TSF 或 R7。

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored
D=data KEYBOARD_NO_ASPELL=1 cargo test --release --locked --offline -- --include-ignored
desktop/package.sh
for mode in normal memory all none memory-deferred deferred; do desktop/test-install.sh "$mode" || break; done
desktop/gtk-test.sh && desktop/gtk-test.sh --memory && desktop/gtk-test.sh --deferred && desktop/gtk-test.sh --memory-deferred
desktop/isolated.sh /usr/bin/python3 desktop/test_recovery.py
```

### R7 驗證 · 2026-12-31

固定欄位重現「补」、`in`、「沐」及獨立 `ion`。GTK 初次在首鍵後才送來 `quick`，非敏感欄位取得焦點時先要求上下文後，隔離重播不再出現 `quick补`。[R7a–p 結果](RANKING_FEEDBACK.md#r7)；勾選代表已測邊界，不代表已開發通用詞形變化。待本人決定是否准許改寫已提交詞幹、補齊工程詞庫證據。不猜替換，不憑大寫認可縮寫。

離線 62 過（12 略），有／無 Aspell 全量各 74，fmt／Clippy 通過。Tab／Space × Verified／Deferred 四組合：固定樣本 184 次成功；固定字庫 164 次真接續、20 次缺詞對照。RC1 110915/110915，倉頡單開摘要不變。私有 IBus 六輪通過 18/6/2/2/2/2（一般／記憶／延遲／記憶延遲／none／all）。GTK 兩種間距各測臨時記憶開關，每輪 92 次表內及 4 次邊界操作。未安裝、未測 Windows、實體桌面或 Codex。

Release、內建英文：各一次啟動 1163 → 1332 ms，RSS 225884 → 225868 KiB，`phqm` 每鍵 P99 0.160 → 0.194 ms（100 輪）。IBus R7 確認 P99（每輪 82 次，不含繪製）：一般 1.783 ms、記憶 1.874、延遲 18.895（超過 16 ms；獨立重測 1.347／1.567）、兩者合用 2.643。故障放行 32.9 ms，明確重啟共 1.31 秒。非長期效能保證。

```bash
cargo test --locked --offline --test r7
D=data cargo test --release --locked --offline --test r7 -- --include-ignored --nocapture
D=data KEYBOARD_NO_ASPELL=1 cargo test --release --locked --offline -- --include-ignored
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example d11
desktop/fusion-test.sh
```

在最後印出的隔離目錄內，重跑前節六種 `test-install.sh` 與四種 `gtk-test.sh` 模式。

2026-12-31 · Ubuntu F13／F14：`desktop/fusion-test.sh` 後於隔離建置目錄跑 `desktop/test-install.sh memory`，6/6 通過。注入 `Tools` 183／191、放開、組合鍵、無關鍵碼、私密模式、F14 及 `Launch5` 184／192。仍待本人實體鍵盤回測。

2026-12-31 · d2.7：本人確認 Shift＋數字正常；已安裝 d2.6 與尚未處理 Tools 的早期建置相同。隔離 `desktop/test-install.sh memory` 6/6；`desktop/gtk-test.sh --memory` 和 `--memory-deferred` 均用 Mutter evdev 183 驗證 `ab Space F13 Enter` → 明明。F14 仍未綁定（未實作聽寫）。實體 F13 待本人重測，未安裝。

## 2027-01-01 · Linux d2.8 · Shift 放鍵交疊

修正前 GTK 在 `I`／`A` 尚為組字時插入第二格；不重設時 `Iam` 可能被選成 `Am`，在放行後明確重設輸入情境，Deferred 精確重現 `think  am`。普通 Space 快打偶見延後插入（`think Iam  `）。原應用及其重設行為未知。修正後 Linux 適配層一次提交原文與手動空格，不提前上屏。GTK 英文優先 128 組通過（I/A × 前詞 Space/Tab × 四種放鍵次序 × 分步含重設／快速連打 × 四模式），另測句首、600 ms 停頓、手動及右側空格、縮寫編輯、撇號、小寫倉頡、快捷鍵與組字游標。私有 IBus normal/memory/deferred/memory-deferred/all/none 通過 19/7/3/3/3/2。離線 62 過、12 略；有／無 Aspell 全量各 74，格式與 Clippy 通過。不是日常應用驗收。按前文在隔離副本建置，逐模式跑 `desktop/test-install.sh`，以及 `desktop/gtk-test.sh` 無旗標、`--memory`、`--deferred`、`--memory-deferred`。下一步請本人在原應用回測並註明應用與模式。

## 2027-01-01 · P1 字庫安裝（本機，未發布）

[操作及 Arch 驗收](DICTIONARY_INSTALLATION.md)。隔離 `418c1f5` d2.8 加 P1，非根目錄舊 d2.5。Ubuntu 24.04 x86-64：七份固定上游實際下載、摘要及試載通過；離線 64 過、12 略；完整內建及 Aspell 各 76 過，含 RC1、R7、Shift、D2。Linux ZIP 39 檔、deb `0.1.0~d2.8+p1` 40 檔，白名單及授權連結通過；直接 CLI 和 Start.sh 各 13 組。隔離 IBus normal/memory/deferred/memory-deferred/all/none 19/7/3/3/3/2 過，normal 另略 3；無頭 GTK 四模式共 128 組 Shift 交疊、384 次 R7。非實機驗收。

重跑：已快取依賴時 `cargo test --locked --offline`，以 `D` 指向已驗證公開資料，`cargo test --release --locked --offline -- --include-ignored`，另加 `KEYBOARD_NO_ASPELL=1` 對照。`packaging/linux.sh`、`desktop/package.sh` 各自重建；以下 `P` 為乾淨 Linux ZIP 解壓目錄，`B` 為 `dpkg-deb -x` 目錄：`python3 tests/package.py "$P"`、`python3 tests/package.py "$B"`、`python3 tests/setup.py "$P" "$D"`（模擬傳輸計數、損壞、失敗、保留個人測試資料），再 `"$P/Start.sh" import "$D"` 和 `python3 tests/portable.py "$P"`。桌面隔離指令同 d2.8。

下一步：Arch 只在 Ubuntu 以 SDK 模擬 build/package，待 Arch 原生 makepkg、pkg-config、KDE 和 GNOME 各自驗收及記錄工作階段。Windows PS5.1/7 原生 CI、磁碟耗盡及強制中止實測、授權餘項仍待驗。TSF 不在本次修改內。

2027-01-02 · P1 整合：共用 `a5f1cf7`，Linux 乾淨副本完整內建 76 過、兩種 CLI 各 13 過，匯入／修復及封裝檢查通過。備妥依賴後 `packaging/desktop.sh` 建置並核對 deb 和 Arch 原始碼包；原生 CI 以對應 GitHub Actions 紀錄為準。Windows 工程包另線接入，沒有合併 TSF。
