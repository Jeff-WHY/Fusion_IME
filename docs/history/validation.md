# 歷史驗收紀錄：R0 至 Linux d2.8

**繁體中文** · [English](validation.en.md)

以下結果、指令和「下一步」只對應當時版本。操作前請先看[目前進度](../development/TODO.md)和[安裝入口](../../README.md)。

2026-12-31｜核心 `6c88c16`：乾淨副本離線 62 過、12 略，`D=data` 完整內建及 Aspell 各 74 過。下方為各階段歷史；桌面指令只在 Linux 線執行。
2026-12-31｜Linux `7db37c4`：乾淨副本離線 62 過、12 略，內建完整 74 過，可攜 CLI 13 組通過。`desktop/package.sh` 建立 d2.6；依下方方案 B 指令跑六組隔離 IBus（18／6／2／2／2／2，普通模式另略 3）、四組 GTK（含 384 次 R7 操作）及故障復原均通過。未安裝；未重跑缺少元件的 fmt／Clippy。下一步：Ubuntu 日常桌面驗收。



| 項目 | 驗證及限制 |
|---|---|
| R0 | 2026-12-28：`python3 research/probe.py "$D"` 與 [results.txt](../../research/results.txt) 比對；修正 U+3000 後兩表合併為 139,221 組。僅限七份指定資料。 |
| 文件 | 2026-12-28：7 組雙語文件，143 個本機連結及章節錨點通過檢查；`git diff --check` 通過。僅文件驗證，不變更開發進度。 |
| A1 | 下方離線測試：註冊、重置及命令列入口；7 通過，4 項全量測試略過。 |
| A2 | 全量：三代 116455/102544/524/0、五代 132441/103602/1524/0、合併 139221/103943/1949/0（碼字組／字形／含字面 z 組／超長）。逐欄符合 R0，逐組核對反查。 |
| A3 | C1–C3、P1–P3 的 1A 分支、設定及解說通過；無落盤索引。 |
| A4 | C4 萬用去重 62/7/9，`zb` 另有 10 個字面符號。C5 四筆樣本、P3 萬用及全未知逐組比對通過。 |
| A5 | 全量共 11 通過，含 CLI；格式與 Clippy 通過。[量測原始值](../../research/a5.txt)。停在 A6 前。 |
| A6 | C6、短碼、香港詞、部分選字、C4 精確集合及已知位錯一碼。純中文召回 9/9，首五 8/9。 |
| B1 | 模擬方向鍵、跨頁、提交、失焦、回呼、舊版失效、P9／P11 組字及假預測按鍵通過。無歷史或語音。 |
| B2 | P1 反向、P4–P7、P9、中英重播及缺英文詞頻檔通過。停在 B3 前。 |
| B2.1 | 2026-12-29 · [2e48932 原生 CI](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52346289901)：Ubuntu 24.04 pwsh 7.6.10、Windows Server 2022 PowerShell 5.1.20348.6016 及 pwsh 7.6.11 分別通過。詳見下方。 |
| B3 | 2026-12-29：[第三來源](../../tests/third.rs) 4/4 含 P8，只新增測試替身與註冊設定，不需改 B2。停用後 30 組 B2 快照、目標排名與 Tab 事件一致。 |
| D1 | 進行中。下方隔離測試不能取代雙版本實機及硬件驗收；方案 A 已允許 D2 並行。 |

## A5 基線

2026-12-28 · Ubuntu 24.04.5 x86_64，Ryzen 5 5500U，Rust 1.100.0，最佳化建置（release），零 Cargo 外部依賴。從根目錄以 Bash 執行，備妥 [CLI](../development/DEVELOPMENT.md) 的五檔。本機使用現有本地版 rustfmt 及 Clippy（與 Rust 1.100 配套），重跑需相同工具在 PATH。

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

分類 v1：固定 OpenCC ST 自含及需求確認的[共用字](../../research/shared.txt)視為共用；其餘 ST 鍵須有 TS 回證才算簡體專用。剩下 TS 鍵自含算共用，否則算繁體。漢字範圍內無證據者未知並保留。全表繁體 3,197、簡體 3,801、共用 1,147、範圍推定非漢字 5,241、未知 90,557。這是啟發式分類，不能保證所有字形均正確。未做反向生成。

## B2 重播

2026-12-28，A5 同機，備妥[七份固定資料](../../research/sources.tsv)。A5 數據是歷史紀錄，不代表新版排序器的預期輸出。格式及 Clippy 通過；離線 13 項、含全量共 20 項通過。[凍結案例](../../research/b2.tsv)依次為碼、目標、實測名次，按目標而非不重複輸入計數。召回 30/30，首選 23/30，首五 29/30。`bkzzg` 的 `≈ 鷄` 第十，需翻一頁。這是回歸樣本，不代表通用準確率。

[量測](../../research/b2-times.txt)依次為階段、碼、奈秒 P50／P95／P99／最大值。每碼預熱一次，完整替換組字 1,000 次，先停英文再測混排。11 種輸入中最高 P99 為純中文 0.279 ms、混排 0.728 ms。含同步等待英文回覆，不含繪製、啟動或 A5 五個 Z 壓力案例。不保證桌面延遲或逾時上限。

核對 `/usr/share/doc` 本機套件授權：GNU Aspell 0.60.8.1-1build1（LGPL-2.1+）、aspell-en 2020.12.07-0-1（SCOWL／Ispell 聲明）。以管線沿用 C++ 引擎，不新增原生綁定。SymSpell 詞頻源自 Google Books Ngram 及 SCOWL，僅本機測試，未核准再分發。香港詞彙來自 CanCLID 的 rime-cantonese（CC BY 4.0），只取詞面。見[資料說明](../../research/README.md#5-授權與維護)。不同詞典版本可能改變排名。全量重播需要上述工具，預設小樣本不需要。

```bash
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored --nocapture
cargo run --locked --offline --release --example mixed -- data
```

2026-12-28 · B2 長碼修正：上方指令重跑，離線 14、全量 21 項通過。`neccessay`、`neccessary`、`funciotnal` 首選依次為 necessary、necessary、functional，無倉頡單字。原 30 個凍結名次不變。上方量測為修正前紀錄。

## B2.1 可攜命令列

首次準備見[測試指南](../install/TESTING.md)，離線 Cargo 指令前先 `cargo fetch --locked`。在 `codex/testing-b2` 重跑[工作流程](../../.github/workflows/portable.yml)可重現三個一次性工作。各用獨立解壓目錄、臨時家目錄及快取，路徑含中文和空格。`tests/download.py` 以各原生 PowerShell 的 `-NoProfile -NonInteractive -File` 測七檔下載、獨立核對 SHA-256、重跑不覆寫、損壞檔保留及下載失敗清理。`tests/portable.py` 驗證 13 組查詢及按鍵重播，Windows 另測缺檔時 `Start.cmd` 自動補回。三個工作均以無 Aspell 模式通過全量 21 項，本機 Linux 有／無 Aspell 也通過。已核對 ZIP 內容及 GitHub 摘要。未用 Wine，未測 TSF、桌面雙擊、SmartScreen 或受管理裝置政策。A5／B2 量測早於 RustCrypto 依賴與內建糾錯改動。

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

- [IBus](../../desktop/test_bus.py)：13/13。第五個 `z` 的 P99 137.348 → 1.385 ms（各 100 輪；最終版同時預熱及停用 Aspell）。一般按鍵 P99 1.720 ms（118 次）、快速退格 1.139 ms（128 次），最高組別 P99 4.322 ms（`zz`）。含同步匯流排呼叫及待處理訊號，不含繪製。預熱後引擎 RSS／PSS 238252／231471 KiB，不含整個桌面。非長期耐久或大寫壓力結果。
- [GTK](../../desktop/test_gtk.py)：私人無頭 Wayland、虛擬按鍵及兩個真實輸入欄位。修正 `ab.` 和 `ab6` 順序，焦點、取消、五輪連打、編輯、快捷鍵及中英上屏通過。[故障復原](../../desktop/test_recovery.py)：組字期間終止隔離引擎，33.7 ms 後放行，明確重啟後共 1.14 秒內只提交一次「明」（單次樣本，並非自動重啟）。
- **未通過完整驗收**：仍需 24.04、26.04 實際 GNOME／Wayland，確認可見候選列四角、125%／150% 縮放、實體雙鍵盤、F13–F20 和桌面快捷鍵。未綁定鍵僅驗證匯流排直通。未修改系統輸入法，依方案 A 延後補驗。

## 2026-12-29 · 方案 A，D2 試用版

[安裝](../development/DEVELOPMENT.md)。`desktop/test-install.sh` 和 `desktop/test-install.sh memory` 各用臨時家目錄、私有 IBus 及改道後的套件路徑。驗證發現引擎、自動啟動、D1 測試、公開接續、最近詞選取、私密欄位放行及清除；`cargo test --locked --offline --test recent` 測重啟及策略變更。沒有在日常桌面安裝。本次測試版預設不啟用記憶。公開接續用八股文詞尾及四組示範詞對，並非通用下一詞模型。跨語言校準、更廣泛品質測試及 D1 實機驗收仍待完成。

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

Rust 離線 33，有／無 Aspell 全量各 43。預設整碼首選覆蓋 110915/110915 個不含 z 的不同碼。[新基線](../../research/rc1.tsv)只互換 `anmk`，保留原 B2。套件 0.1.0~d2.3：隔離匯流排一般 17、記憶 4、延遲 1；GTK 一般／記憶／延遲及故障復原均通過。一般版 IBus P99 7.974 ms（196 一般鍵）、2.054 ms（128 大寫鍵），不含繪製。

RC-v1：E1 頻率至少 100 萬，C 在英優先下明確信任的詞至少 25 萬；E2 要求長度至少 4、log₂ 詞頻向下取整減編輯成本至少 18、成本不超過 2，與次佳不同詞差至少 3。E3–5 不保障，E6 原文。未推斷專業或私人詞庫。近期詞 +8、上詞與候選的相鄰詞對每次 +6（最多三次），僅限釋出位置。獨立小樣本：中文短碼 3、一般詞 3、技術詞 3、錯拼 4、多解 2、無結果 2。B／C／B+15：15 個有目標案例首選 13／14／13，首五各 15/15；17 個案例棄權 7／6／7；E2 首選 5/5，英文誤搶中文 0/3。C 明確信任 hi，非盲測增益。每碼替換 100 次，P99 0.174／0.182／0.172 ms。不代表普遍準確率。

```bash
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example coverage
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example intent
desktop/test-install.sh deferred
desktop/gtk-test.sh --deferred
```

2026-12-30 · R5.2 試用 `0.1.0~d2.4`：`cargo test --locked --offline` 34 通過、10 略過。格式、Clippy、`desktop/test-install.sh deferred`、`desktop/gtk-test.sh --deferred` 及一般 GTK 通過。空格組字游標為 1。新舊版 GTK 都未重現 `method BB`，仍待 Codex 實測。自動跨過右側空格及混合策略留待後續。

## 2026-12-30 · F-pre-A → F-pre-B

從共享 d2.4 工作樹而非 HEAD 起步。基線離線 34 過（10 略），有／無 Aspell 全量各 44。A 內建全量 45。最終離線 41 過（10 略）、兩種全量各 51，fmt、Clippy 通過。[38 組倉頡單開重播](../../examples/fusion.rs)在修改前、A 後、B 後的順序、證據、分數及消耗長度摘要一致：`1232be04e866dcc530adf9e63d6231b053da72c63611be9155ba185112a669a3`。非 z 整碼覆蓋 110915/110915。RC-v1 不變（𨳨、明天）。F2/F4/F5 及 F1/F3 可用小樣本部分通過，不代表真實第二方案、自選跨應用共用設定檔或 Windows 驗收。舊歷史原地保留，不讀取、不推測來源、不參與排序或最近詞。新檔 `recent.tsv.v2`，見[規則](../development/DEVELOPMENT.md#f-pre-a--f-pre-b)。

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

2026-12-31 · [英文接續需求](../development/keyboard_requirements.md) · [R7a–p 驗收表](../feedback/RANKING_FEEDBACK.md#r7)。已測只追加與降級；D1 實機項目保持開放。

- [x] **R7.0** 記錄目前基線，用固定欄位重現後綴碰撞，不能只用 CLI 單查片段。保留並行改動及現有 D2 試用功能。
- [x] **R7.1** 實作只追加的 Q1-C、Q2-C 及有證據才啟用的 Q2-B。重用 R5.2 上下文與失效機制、英文詞庫證據及全局策略。分開顯示、提交、學習文字，保留回呼身分。測 R7a–l、n–o，尤其 `update + d` 和 `word + s`。
- [x] **R7.2 / R7.3** 以 R7p 驗邊界，區分只插入及改寫詞幹。不可刪除已提交文字或自行推斷未確認的替換規則，列出待決事項。
- [x] **R7.4** 測 R7m 及未收錄詞對照，保留大小寫；小寫 `s` 不是通用英文觸發鍵。不為例字新增特例。
- [x] **R7.V** 逐例重播兩種確認鍵，核對最終文字、游標、組字、排名、消耗長度、單次上屏／回呼／學習及降級。跑離線、固定全量字庫有／無 Aspell、RC1、隔離 IBus 與 GTK Verified／Deferred，記憶開關只用臨時設定檔。分報失敗、缺詞、未測客戶端及效能。不改現用輸入法。

## 2026-12-31 · 預測快捷鍵方案 B

完成步驟 1–3 及 Linux 步驟 5。核對 fb77f8e、eb05237、1f53ec8，src/tests 僅四份共用 session/recent 及 intent/recent 測試檔有差異。未切分支，對齊 RAM 與延後確認。Shift 預設限中文後有效格，Tab 與滑鼠獨立，見[指南](../development/DEVELOPMENT.md)。修改前離線 44 項；修改後離線 53 過、11 略，有／無 Aspell 全量各 64。格式及 Clippy 通過。六組私有 IBus（17/5/1/2/1/1）、GTK 一般、記憶、延遲及兩者合用、故障復原通過。首輪修正測試：Deferred 可處理 `!` 以提交符號，不代表選了預測。未安裝。實機提示、非美式佈局、Codex、F13–20、雙鍵盤及 Ubuntu 26.04 仍待驗。未執行步驟 4 TSF 或 R7。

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

固定欄位重現「补」、`in`、「沐」及獨立 `ion`。GTK 初次在首鍵後才送來 `quick`，非敏感欄位取得焦點時先要求上下文後，隔離重播不再出現 `quick补`。[R7a–p 結果](../feedback/RANKING_FEEDBACK.md#r7)；勾選代表已測邊界，不代表已開發通用詞形變化。待本人決定是否准許改寫已提交詞幹、補齊工程詞庫證據。不猜替換，不憑大寫認可縮寫。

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
