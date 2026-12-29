# 個人倉頡＋英文輸入法 · Personal Cangjie + English Input Method

**繁體中文** · [Full English README](README.en.md)

**試用 B2.1：[繁中測試指南](TESTING.md) · [English testing guide](TESTING.en.md)**

**Windows x64 免裝 Rust：**登入 GitHub，在 [B2.1 建置列表](https://github.com/Jeff-WHY/keyboard_Engine/actions/workflows/portable.yml?query=branch%3Acodex%2Ftesting-b2) 打開最近一次成功的執行紀錄，從 **Artifacts** 下載 `keyboard-Windows-x64`。完整解壓到可寫入的資料夾，雙擊 `Start.cmd` 核對及下載七份公用字庫（約 16 MB），之後可直接雙擊 `keyboard.exe` 離線使用。不安裝系統輸入法或 TSF。Linux 也可下載 `keyboard-Linux-x64` 或按下方建置。

目標是在同一候選列混打倉頡三代、五代和英文，不用切換語言。忘記字根時，用小寫 `z` 代替一個未知字根，例如 `zb` 查「明」。

Type Chinese and English without switching modes. The design combines Cangjie 3 and 5 with English suggestions in one candidate bar. Use lowercase `z` for one missing root, e.g. `zb` to find 明. This is an offline project, not an installed keyboard.

## Ubuntu 24.04 amd64 · 本機試用安裝

備妥七份固定資料和 `target/ibus-keyboard-test_amd64.deb`，在專案根目錄用普通帳戶執行下列首兩行其中一行。重建套件時先按 [D1](TODO.md#d1-隔離測試)準備標頭，再執行 `desktop/package.sh`。不要單獨安裝 deb，腳本先準備及驗證個人目錄中的字庫，只有 dpkg 使用 sudo。

```bash
./desktop/install.sh          # D1
./desktop/install.sh memory   # D2
```

登出再登入，於「設定 → 鍵盤 → 輸入來源 → 中文（香港）」新增 **Keyboard Test (倉頡 3/5 + English)**。保留後備鍵盤。試 `wirm Space`、`zb 3`、`functoin Tab`。引擎全系統註冊，各帳戶需自己準備 `~/.local/share/keyboard-test/` 的資料。保留既有設定，不自動切換或重啟服務。

D2 在 `recent.tsv.v2`（0600）以明文保存最多 100 個確認詞和 200 組相鄰詞對，不記錄原始按鍵。只用非敏感測試文字。`hello Space Tab` 測公開預測；閒置按 `F13` 開最近詞，方向鍵移動，Enter 選取，Esc 關閉。先切換至其他鍵盤，執行 `./desktop/install.sh clear` 停用並刪除記憶；移除時先在 GNOME 刪除測試輸入來源，再執行 `./desktop/install.sh remove`（保留使用者資料）。變更後登出再登入。

## 文件導覽 · Documentation

| 用途 / Purpose | 繁體中文 | English |
|---|---|---|
| 代理接手 / Agent instructions | [接手順序](AGENTS.md) | [Start here](AGENTS.en.md) |
| 開發進度 / Progress | [任務與驗收](TODO.md) | [Tasks and acceptance](TODO.en.md) |
| 行為規格 / Behavior | [正式需求](keyboard_requirements.md) | [Requirements](keyboard_requirements.en.md) |
| 系統設計 / Design | [架構與流程](#一先建索引再離線查詢) | [Architecture and flow](README.en.md) |
| 研究證據 / Evidence | [資料調研](research/README.md) | [Data research](research/README.en.md) |
| 部署取捨 / Deployment | [常駐核心評估](research/runtime.md) | [Runtime assessment](research/runtime.en.md) |
| 封存，勿執行 / Archive only | [舊版 Rime 指南](rime_cangjie_en_guide.md) | [Historical Rime guide](rime_cangjie_en_guide.en.md) |

[候選策略](keyboard_requirements.md#候選策略層candidate-policy-layer) · [策略驗收](TODO.md#候選策略驗收矩陣) · [Candidate policy](keyboard_requirements.en.md#candidate-policy-layer) · [Policy tests](TODO.en.md#policy-matrix)

## 離線命令列（CLI）· A1–B2.1

在專案根目錄使用 Rust 1.100 與 Cargo（摘要由 RustCrypto `sha2` 在程式內驗證），明確指定公開資料目錄。按 [sources.tsv](research/sources.tsv) 第一欄檔名及固定版本備妥兩份倉頡表、八股文及 OpenCC TS。預設 B2 另需粵語詞表；字形分類、禁簡及反向轉換用 OpenCC ST，英文用 SymSpell 詞頻檔。加 `--exact` 可只查 A5 的單字來源，不載入詞語或英文。本機 `data/` 不入 Git；新環境見[準備資料](research/README.md#重現及下一步)，下方換成自己的資料目錄。

```bash
cargo fetch --locked
cargo build --release --locked --offline
target/release/keyboard interactive --data data --config policy.conf
target/release/keyboard query wirm --explain --data data
```

每行輸入一碼，按 Enter 查詢，例如 `mwyl`、`mwsl`、`ab`、`wirm`、`wmgi`、`zb`、`azc`、`bkzzf`、`zz`。`:n`／`:p` 前後翻頁，每頁五項；`:e` 切換後續輸出的解說；`:q` 離開。`:convert`、`:ban`、`:reserve` 分別切換繁轉簡、禁簡、首選對應保留，下一次查詢生效。[文字設定](policy.conf) 用 `key=true` 或 `key=false`。單次 `query` 列出全部候選。解說中的排除路徑僅供診斷，不可選。

直接輸入碼會替換組字；`:keys` 接續目前組字，要重新開始可先加 `Esc`。以下是模擬按鍵，不是終端機快捷鍵。`commit` 是上屏文字，`pass` 表示放行按鍵，`learn` 只代表可學習事件，不儲存輸入。

```text
:keys Esc anmk 2 gi Space
:keys Esc functoin Tab
:keys Esc functoin Enter
:keys Esc hello Tab world Space
:keys Esc mlwkydhml Tab firmware Tab llhedm Tab
:keys Esc zb Down Down Tab
```

- `Chinese` 用完整倉頡別碼串接二至四字詞，索引八股文及香港詞面，不因多讀音加分。長組字可先選前綴，三至二十碼的詞可容許單一替換。Z 保留所有精確匹配，全局排序後一般補最多 12 個已知位錯一碼的 `≈` 項。
- `English` 用固定詞頻檔查原詞和前綴。Linux 可選用本機常駐 `aspell -a`（美式英文、空白家目錄）取糾錯建議，再按詞表及編輯距離篩選。超過五碼不列倉頡單字前綴。若 Aspell 缺失或無合適糾錯，六碼以上會在相同首兩字母的詞表內找最多兩步編輯的拼法。八碼起還可按糾正後的長詞前綴補最多四項；缺英文詞頻檔僅啟用中文。[版本及限制](TODO.md#b2-重播)。
- [設定範例](policy.conf)：觸發條件 `auto`／`manual`（`:trigger english`、`:trigger auto`），`:reverse` 切換唯一 ST 反向生成。校準分數為匹配基分加 log₂(1+頻率) 乘中文 10 或英文 5 後四捨五入，加來源偏移，衍生扣 100。五種 `weight` 及限碼 `boost` 用有符號整數分。`hide` 及硬性禁令先於評分。同文取最佳路徑並保留證據；`pin` 自第 1 位起算，先宣告優先。再用首五剩餘位置保障合資格對應字及英文。`--explain` 顯示路徑分數、排除及移位。[字形分類限制](TODO.md#a5-基線)仍適用。

## 一、先建索引，再離線查詢

```text
指定版本的公開資料 → 驗證來源與 SHA-256 → 按來源格式解析 → 合併及驗證 → 唯讀索引
                                              ├─ 碼 → 字形、來源、原序、註記
                                              ├─ 字形 → 各代完整碼
                                              ├─ 碼長及位置 → 萬用查詢
                                              └─ 公共字詞頻、繁轉簡對應
```

- 正式索引由 Rust 建立。只要求當階段的輸入檔；資料取得與按鍵查詢分離。預設測試用小型固定樣本（fixture），不靠網絡、`/tmp` 舊資料或任何使用者設定。完整資料另測，按[來源清單](research/sources.tsv)驗證；不得默默改用最新版。
- 兩代碼表以「編碼＋原字形」合併，保留兩代證據。三代用 ASCII 空白分隔，五代用 Tab；不要對字形做通用空白清理，`zxaa` 的字形是 U+3000。保留符號、字面 `z`、異體字與多組拆碼；遇不支援的格式須指出來源位置，不可靜默少字。
- 索引若落盤，帶格式版本及來源摘要；先建暫檔、驗證再替換。錯誤時保留可用舊版或明確失敗。個人資料絕不併入公用索引。發布前另核對授權。

## 二、每次按鍵只由一個工作階段處理

```mermaid
flowchart TD
    A[離線事件重播或平台前端] --> B[工作階段：焦點、私密狀態、按鍵映射]
    B -->|未接管| X[交還應用程式]
    B -->|組字改變| C[已啟用並符合觸發條件的來源]
    C --> D[中文：原碼、萬用、容錯、分詞]
    C --> E[英文：原詞、補全、糾錯]
    C --> F[其他已註冊來源]
    D --> G[共用候選策略：按場景生成、過濾、排序及補位]
    E --> G
    F --> G
    G -->|組字| H[可翻頁的候選快照]
    B -->|導航| H
    H -->|確認且版本有效| I[選中路徑與消耗長度]
    I -->|仍有餘碼| C
    I -->|完整選詞| T[核對焦點、策略版本及選取資格]
    T -->|有效| J[上屏決策]
    B -->|組字時 Enter 原文| J
    B -->|語音動作| V[獨立聽寫控制器]
    V -->|完成且焦點有效| J
    B -->|開最近詞且允許讀取| R[最近詞紀錄]
    R --> G
    G -->|最近詞| M[最近詞面板]
    M -->|選取| T
    J --> K[前端提交一次]
    K -->|僅合資格選詞| L[近期記憶與預測]
    L -->|預測結果| G
    G -->|有可信預測| P[下一詞候選]
    P -->|Tab 或 Alt 加數字| T
```

圖中各分支是邏輯選項，不要求多執行緒。1A 只查中文，1B 才有英文、模擬來源及離線按鍵重播。桌面、真實記憶及語音按 [TODO](TODO.md) 分期接入。

### 查詢與排序

1. **工作階段（session）** 持有原始輸入、查詢用副本、組字游標、已選片段、高亮索引及焦點／查詢序號。大小寫正規化不能破壞 Enter 原文。按鍵長度及大小寫不是強制語言開關。
2. **來源註冊表（provider registry）** 按設定選來源，再執行 `can_handle`、`query`。八個候選欄位及回呼見[需求](keyboard_requirements.md)。提供者不直接處理選字鍵、更新共用記憶或上屏。英文庫只批量回傳匹配資料；不要把每個來源先截成五項。
3. **中文** 同時保留字面碼和 `z` 等長通配兩條路。`=` 只看碼長和已知位；放寬已知位才算 `≈`。字面 `z` 不是未知碼，獨立記錄。後續容錯、分詞不因已有精確字而停止，例如 `anmk`。提供原始匹配及可用的字形對應資料，不在碼表中永久展開或刪除轉換結果。
4. **候選策略** 由共用核心套用同一版設定。按[覆寫及優先序](keyboard_requirements.md#覆寫及優先序)處理，只有合格項可進入可見列表。`--explain` 在公開測試樣本上應能追溯生成路徑、過濾原因、校準及調權、固定／保留衝突和最終位置，不持久記錄真實輸入。
5. **穩定分頁** 同一輸入與策略版本維持同一候選順序，移動高亮不重新學習或重排。全局第 8 項在第 2 頁第 3 格。新輸入、焦點或生效設定改變時，舊快照失效；選取前（包括部分選字）核對版本，不得讓舊索引選中新項，或在回呼後才發現候選已禁止。

### 策略與資料邊界

```text
方案／語言啟停 → 查詢 → 可選字形衍生 → 逐路徑過濾、輸出禁令及條件隱藏
→ 校準與軟權重 → 按輸出文字去重 → 有效固定位置 → 場景保留 → 遞補、分頁
```

- **路徑與文字分開。** 原始字形、來源、轉換方向和回呼識別資料附在匹配路徑，不靠 `comment` 推斷。只移除不合格路徑；文字禁令則封鎖所有同文字路徑。主路徑的來源、消耗長度、註釋及回呼須一致。路徑分數不因重複而相加；同分穩定排序，不依賴雜湊遍歷。保留位釋出後繼續取候選，合法但被擠出的仍可翻到。
- **字形分類不是轉換表反查。** `script` 描述候選的書寫系統，不足以斷定每個字是否簡體專用。分類資料須區分專用、共用、非漢字及未知，列明版本、覆蓋及歧義處理。例：「面」在 ST 表可對應「面、麪」，不能見到 ST 鍵就禁用。禁簡要檢查整個輸出，包括多字、混排和部分選字合成結果。資料不足時須報告限制，不能靜默退回無過濾模式或聲稱全面覆蓋。
- **設定與歷史分開。** 策略資料與公用索引、個人拆碼、學習資料分開。先驗證整份設定再生效，失敗要報錯，不局部套用。預測及最近詞在展示及選取時重查資格，不重新展開字形；保留必要的來源與衍生標記，不保存原始按鍵。組字 Enter 不經策略；最近詞面板 Enter 是選項確認，仍須檢查。

### 選字、取消及上屏

- 核心決定按鍵是否接管、更新哪個狀態、是否提交；前端只轉譯事件及執行結果。每個事件只處理一次，不能同時將同一按鍵傳給應用程式又代為輸出。
- 只對勝出的匹配路徑回呼一次。組字查詢由核心驗證 `0 < consumed_length ≤ 未確認輸入字元數`，只消耗一次；回呼不能再次切割共用字串。部分選字暫存已選片段，餘碼重新查詢而非直接進入預測。完整選詞才依語言套用空格規則，提交後才允許學習。1B 用測試接收器計數，不寫私人資料。預測與最近詞不是組字查詢，不套用正消耗長度的限制。
- 新輸入取代舊預測；確認整段、取消、停用或失去焦點時重置相應來源與過期快照。不要在部分選字時提早重置仍要處理餘碼的來源。
- Enter 原文及語音完成事件均繞過候選確認、不補空格、不學習。語音使用獨立控制器，僅共用動作及提交出口；焦點已變或取消時丟棄結果。私密或敏感輸入禁止讀寫或顯示歷史，不記錄原始按鍵。
- **候選狀態與按鍵表** 以[正式需求](keyboard_requirements.md)為準。只有組字才用上下鍵跨頁；預測不接管文件方向鍵，最近詞面板另有導航。面板關閉時不得把舊組字帶到新焦點。

## 三、平台邊界

Rust 核心可由命令列及測試直接呼叫，不依賴 IBus。日後先接 Linux IBus；前端與核心之間可比較同進程 C ABI 和跨進程 IPC。這與 Rust 是否調用 C/C++ 英文庫是兩個不同決定。IBus 未滿足需求才評估 Fcitx5；Windows 系統輸入法整合延後，不影響 CLI。詳見[部署評估](research/runtime.md)。

## 四、尚未定案的邊界行為

不阻塞 1A.1。下列事項在相應階段寫行為測試前必須標為暫定或取得確認，不應默認為已決定：

- **1A.2**：是否擴充多值映射的語境選擇；通配查詢衍生的簡體是否要佔保留位。1A.1 只補直接碼的唯一明確對應。
- **1B**：有組字但零候選時 Tab／Space、按下空白候選格的數字、部分選字後 Enter／Esc 的處理。不得靜默吞字或重複提交。
- **桌面階段**：何時顯示足以接管 Tab 的預測、最近詞面板確認時如何處理未完組字、焦點不變但插入位置改變時如何取消語音。先用模擬事件驗證，再測真實桌面。

### 1A.2／1B 暫定邊界

只生成唯一對應，不替萬用結果生成或保留轉換字。零候選 Tab／Space 或無效候選數字先送已選片段及餘碼原文，再放行該鍵；部分選字後 Enter 送已選片段及餘碼原文，不學習，Esc／失焦取消整段。左右鍵編輯餘碼，末端右鍵不導航。預測只用假資料重播。

## D1 隔離 IBus 原型

[建置腳本](desktop/build.sh)將 [Rust 適配層](desktop/bridge.rs)與 [IBus 類別](desktop/ibus.c)連結在同一進程。同步介面只傳當前橫排五項，完整匹配保留在核心。桌面建構時預熱小寫 `zzz`、`zzzz`、`zzzzz`，共用唯讀結果；來源或設定更改時失效。不快取私人輸入。[隔離腳本](desktop/isolated.sh)使用臨時家目錄、私人匯流排及內建糾錯，不註冊至系統。[進度及重跑](TODO.md#d1-隔離測試)。

D1.1：R1 只讓完整直接倉頡單字優先於同碼切分兩字詞。R2 餘碼仍為選字時的內容時，退格逐層撤銷部分選字；否則先編輯餘碼。Esc 整段取消，回呼延至最終確認。R3 未確認輸入含任一大寫字母（包括 Z）只允許英文。R5 只在可核實時調整標點旁的自動空格，保留手動空白及 Enter 原文。接收實際 Unicode 標點，不增鍵位；引號配對，詞內撇號保留。無法核實時不刪字。見[案例](RANKING_FEEDBACK.md)。

[空格控制](src/spacing.rs)只保留一次性預期上下文摘要，不保存文件內容。IBus 須在提交後回報周邊文字、焦點及游標未變、無選區且緊鄰自動空格，否則照常放行標點。CLI 不編輯外部文字。桌面接收 Unicode 標點，不把 ASCII 映成中文快捷鍵。實機驗收與[重播結果](TODO.md)分列。

## RC-v1 · 2026-12-30

R3.1：單字母起全大寫保留可編輯原文、不查候選。Space、Tab、Enter、數字及標點先送原文再放行一次，不學習。混合大小寫仍只查英文。RC1 取代舊 `anmk` 排名：𨳨第一、明天第二。單按 Shift 切換中英優先，保留至引擎結束。R6：左鍵點當頁格位或預測，移過不提交。R5.2 可選延遲模式預覽單一空格（游標 1）；英文標點緊貼，中文標點取消待定空格。退格取消待定空格；收到移動、切焦、快捷鍵或 Enter 時丟棄，不模擬刪字。

`desktop/install.sh memory deferred` 自選延遲模式，對**所有應用程式**生效；`desktop/install.sh memory verified` 恢復預設（不用歷史時以 `install` 代替 `memory`）。單詞立即上屏，未落實的尾空格不包含在複製或送出文字中。用單一空格組字預覽待定間距。第一次 Space 確認，第二次才另加空格。若已核實右側有空格，保留它，暫不跨過。若客戶端不通報滑鼠移動游標，待定空格可能殘留。Codex 仍需回測。CLI 用 `:shift` 切換，`query my --english-first --explain --data data` 看證據。`trusted_word.hi=true` 是 Q1-C 示例；`english_bias=0..20` 為實驗偏移，預設 0。

## F-pre-A / F-pre-B

[ZhResources](src/zh_lexicon.rs) 以參照共用唯讀詞面、詞頻、來源與 [Forms](src/policy.rs) 字形證據。[倉頡來源](src/chinese.rs) 只為合法詞建立方案專屬的碼 → 列號索引。`MethodFamily` 僅描述方案分類，不決定合法拆碼。

```ini
boost.cangjie.anmk.明天=100
hide.cangjie.wirm.国=true
pin.english.functoin.function=1
```

舊 `boost.碼.文字`、`hide.碼.文字`、`pin.碼.文字` 仍跨來源生效。在碼前插入方案 ID 即可限定來源。先停用不合格來源、衍生字形，再於評分前套用硬禁令及隱藏。限定隱藏只移除該來源路徑；全局及限定加權逐條路徑各加一次，不跨重複項累加。同文合併取合法最高分路徑，同分穩定。限定固定位置只認勝出路徑，不改回呼身分。全局與限定固定共用宣告次序，先合法佔位者優先，衝突及越界忽略。最近詞與預測不套用碼限定規則。

啟用記憶後另存 `recent.tsv.v2`（明文，Linux 0600）；舊 `recent.tsv` 缺乏來源證據，原樣保留、不用於建議，不匯入或猜測。無法辨識的 v2 格式停用記憶而不覆寫。只有明確執行 `clear` 才移除兩檔。`W`、`P` 列記錄已選文字和各片段勝出的語言／來源，不存輸入碼。同文可保留多條來源，先核對每個片段再合併可見文字。公開 `zh:*`／`en:*` 需該語言有啟用來源。學習對組字的加權只匹配相同語言與方案。私密模式略過查詢與學習。僅支援單寫入者，未實作跨應用共用設定檔。
