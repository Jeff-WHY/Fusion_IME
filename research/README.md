# 個人鍵盤技術調研｜2026-12-28

**繁體中文** · [English](README.en.md)

[任務清單](../docs/development/TODO.md) · [架構](../README.md) · [需求基線](../docs/development/keyboard_requirements.md) · [實測輸出](results.txt) · [資料版本及 SHA-256](sources.tsv) · [離線測試](probe.py)

**決策建議：先做不依賴桌面的候選核心，再用薄前端接現有 IBus；Fcitx 5 是需要更細緻候選控制時的對照方案。** 不必先換輸入框架，也不必從零寫候選視窗。保留 Rime 作比較基準，不先投資完整 Lua 配置。這是設計建議，不是已跑通的鍵盤。

證據範圍：本機為 Ubuntu 24.04.5、GNOME、Wayland，已安裝 IBus 1.5.29，未見 Fcitx 5 或 librime 套件。後續以運行中的 `table:cangjie3` 確認 IBus，見[當日平台紀錄](runtime.md)。本機套件索引列出 Fcitx 5.1.7、librime 1.10.0。以下數字來自下載的文字資料，不是 Gboard 對照、UI 實測或效能測量。未安裝套件或改動系統輸入設定。

## 1. 倉頡：合併碼表，但不合併字形

選 [Cangjie3-Plus](https://github.com/Arthurmcarthur/Cangjie3-Plus) 的 `cj3.txt` 及 [Cangjie5](https://github.com/Jackchows/Cangjie5) 的 `Cangjie5_HK.txt`。前者提供三代補完，後者有香港排序和字形標註，較適合做同分時的偏好。兩表欄位次序相反。保留來源、版本、原始順序、標註及所有別碼，按「碼＋字形」去重。對比 [Rime 五代](https://github.com/rime/rime-cangjie/blob/master/cangjie5.dict.yaml)：其內建構詞規則取部分字根，不能直接假定等於使用者想要的逐字完整碼串接。

| 實測 | 唯一碼字對 | 不同單碼位字元 | 含字面 z 的碼字對 |
|---|---:|---:|---:|
| 三代 | 116,455 | 102,544 | 524 |
| 五代香港版 | 132,441 | 103,602 | 1,524 |
| 合集 | 139,221 | 103,943 | 1,949 |

校正：舊探測腳本以通用空白切欄，漏掉兩表共有的 `zxaa` → 全形空格（U+3000）。改按來源格式解析後，三代、五代與合集的三欄分別各增加 1；下方萬用及近似數字不變。另驗證「面」在三代為 `mwyl`、五代為 `mwsl`。

這是小寫字母碼、單一 Unicode 碼位的統計，包含符號，不代表全部都是漢字。多碼位字形、異體選擇符及字型能否顯示需另測。加入三代只多 341 個不同字元，卻多 **6,780 組碼字對**，價值主要在兼容拆法。兩表均有 `ab` 明、`mk` 天、`gi` 去、`bkhaf` 鷄、`bkog` 雞、`wirm` 國、`wmgi` 国。不可把「鷄」直接改寫為「雞」。

### 萬用字元的實際成本

下表只對不含字面 z 的碼做等長匹配，結果按字形去重。「放寬」含精確集合，另容許至多一個已知位置不同，不限鄰鍵。排序基準只用八股文字頻，無資料時按碼位排，不是成品預測。

| 查詢 | 精確 | 放寬 | 精確結果的觀察 |
|---|---:|---:|---|
| `zb` | 62 | 1,475 | 有、內、明、冇、肖 |
| `azc` | 7 | 690 | 罕字多，字頻不足以可靠區分 |
| `bkzzf` | 9 | 424 | 鷄排第一，完整碼月大竹日火（BKHAF） |
| `wirm` | 2 | 19 | 國、㽣，国須由繁簡對應補入 |
| `wmgi` | 1 | 50 | 国；新版需求不反向補國 |
| `abmk` | 0 | 27 | 應分為 `ab` + `mk` |
| `anmk` | 1 | 49 | 𨳨，故精確命中不能關閉分詞及糾錯 |

`zb` 另有十個字面碼符號（ⅰ 至 ⅹ），不計入上述 62 個萬用匹配。這些數字是分支集合，不是最終候選列長度。「放寬」是寬鬆的研究上限，不要求引擎全部展開。

建議把原碼、萬用查詢、英文分路處理。原碼中的 `z` 也對應真實字或符號，如 `za` 的引號及 `izi` 的「𰒥」，不要在編譯時刪掉。用碼長及位置倒排索引（inverted index）交集找 `=`，只對已知位逐一放寬，先考慮鄰鍵，再按需取得其他 `≈`。首屏只給有充分依據的近似項，不截掉後續精確頁；以當前匹配碼顯示完整字根。`z` 不作輸入語言切換。

[OpenCC](https://github.com/BYVoid/OpenCC/tree/master/data/dictionary) 的 `STCharacters`、`TSCharacters` 適合生成對應候選，不是整句強制轉換器。實測 `国→國`，但 `发→發／髮`、`后→後／后`。目前預設只用繁轉簡補候選；本次反向表僅供研究，日後生成與過濾須遵循[候選策略](../docs/development/keyboard_requirements.md#候選策略層candidate-policy-layer)。繁轉簡也有 `儘→尽／侭` 等多值，保留原字，避免無條件展開。不能用字典第一項覆蓋原文。

## 2. 英文：把找候選和評分分開

| 路線 | 優點 | 限制及取捨 |
|---|---|---|
| 原指南預生成錯拼 | 少數固定例外容易測試 | 多處錯誤膨脹，短詞及多種編輯操作漏判；僅保留小量例外表 |
| [SymSpell](https://github.com/wolfgarbe/SymSpell) 刪除索引 | 以共同刪除形式縮窄候選，不必枚舉全部錯拼 | 索引佔用記憶體；先試距離 1，長詞低信心才擴至 2 |
| [Hunspell](https://github.com/hunspell/hunspell) | 適合詞形變化、詞綴規則、拼字檢查 | 並非本項目的跨語種排序器；語言檔另有授權 |
| [RapidFuzz C++](https://github.com/rapidfuzz/rapidfuzz-cpp) | 可作少量候選的距離計算基準 | 不自帶英文詞頻及鍵位偏好；不建議每鍵掃整庫 |

**實測的是 SymSpell 英文詞表，不是執行其引擎。** 用自寫單步增刪改及相鄰交換、按詞頻降序：

| 輸入 | 靜態基準 | 設計含義 |
|---|---|---|
| `wirm` | firm、wire、warm、worm、wiry | `wire` 合理但不是詞頻第一，別硬編為唯一英文結果 |
| `wmgi` | 無 | 不湊英文位置 |
| `teh`、`functoin`、`algorethm` | 首選分別為 the、function、algorithm | 三碼也要能糾錯，但限制短碼干擾 |
| `keybord` | keyword、keyboard | 單靠詞頻會把常見漏字排錯 |
| `firmwera` | 無 | 測二階編輯或非相鄰交換，之後還原大小寫 |

Phase 1B 把原詞、字首補全（prefix completion）、錯拼分開召回。英文前綴和倉頡碼分開建索引。用按鍵距離、相鄰換位、形近字、漏字和詞頻重排；切勿僅憑詞頻自動更正文句。Enter 保留原文，確認英文候選才加空格。不將完整變體直接灌入共用碼表。

## 3. 語言模型：先建立無歷史基準

- [八股文](https://github.com/rime/rime-essay) 有字詞權重，實測「明天」58,948、「鷄」513、「雞」5,361。是靜態權重，不是條件概率。適合測基礎排序，但不能把「雞」的高權重借給「鷄」取代字形。
- [粵拼詞庫](https://github.com/rime/rime-cantonese) 的 `jyut6ping3.words.dict.yaml` 含八股文樣本未收的「聽日、返學、唔該」。取詞面補香港詞彙，不需加入粵拼操作。讀音重複不代表更高詞頻。詞表不等於句子語料。
- [wordfreq](https://github.com/rspeer/wordfreq) 可作獨立交叉比較，但資料再分發限制較多，暫不抽出裸詞頻表。[Octagram](https://github.com/lotem/rime-octagram-data) 是 Rime 可對照的語言模型，依賴插件；[KenLM](https://github.com/kpu/kenlm) 可在取得授權語料後測試壓縮字詞序列模型，並非現成香港中英混合資料。先不引入大型模型。

**分詞：** 以每個輸入位置為節點，並行考慮單字碼、兩至四字詞及英文整詞；只對有詞庫支持的字串保留有限高分路徑（beam search）。例如 `anmk` 既可精確命中罕字，又可由 N/B 鄰鍵修正為 `ab|mk`。避免把所有字的所有別碼排列組合預先展開。單字查詢的完整翻頁不應被分詞剪枝截掉。

**排序：** 先在每個來源把詞頻轉成分位或標準化對數分數，再加匹配度與上下文、扣錯碼成本；不能把英文數千萬次的計數與中文數千的權重直接比較。按顯示文字去重，保留來源和最佳拆碼。組字首五項給直接字形及合理繁轉簡對應、可信英文留位，餘位依分數；下一詞不強留位置。無足夠信心時不顯示預測，以免 Tab 攔截一般操作。

**下一詞：** 無個人資料時可從詞典提取「前綴 → 詞尾」作低成本補全，例如已選「明」提示「天」，但不能把它當真正跨詞預測。真正的冷啟動下一詞需有授權的詞對語料或現成模型，這仍是缺口。先獨立測試英文詞對及香港口語場景，再決定是否引入模型。短期另存最近 100 詞、200 詞對，預設本機持久化，普通組字僅適度加分；最近詞面板顯示時過濾。敏感欄位不讀寫、不顯示；不靠這份資料通過冷啟動驗收。

## 4. 輸入框架：不要將 UI 和排序綁死

| 方案 | 已核對的能力 | 本項目的代價 |
|---|---|---|
| [librime](https://github.com/rime/librime/blob/master/src/rime_api.h) + 方案／Lua | 上游 API 有按鍵、候選遍歷、選字等；可利用現有 Rime 前端 | 需驗證本機版本、插件、動態跨頁及無組字預測。原指南的 Lua 遍歷全部候選，`zb` 放寬時尤其值得警惕 |
| Rime 自訂組件 + [fcitx5-rime](https://github.com/fcitx/fcitx5-rime/blob/master/src/rimestate.cpp) | 能讓 Rime 結果進入 Fcitx 候選列 | 多一層狀態轉換；若日後重用小狼毫比自訂鍵位優先，再評估 |
| [IBus 引擎](https://github.com/ibus/ibus/blob/main/src/ibusengine.h) + [LookupTable](https://github.com/ibus/ibus/blob/main/src/ibuslookuptable.h) | 有候選方向、移動、翻頁、提交接口；本機已裝 IBus | 優先用於 GNOME 原型；桌面是否尊重橫排、定位及 Shift 預測提示須實機測，不能只看 API |
| [Fcitx 5.1.7 原生引擎](https://github.com/fcitx/fcitx5/blob/5.1.7/src/lib/fcitx/inputmethodengine.h) | [候選表](https://github.com/fcitx/fcitx5/blob/5.1.7/src/lib/fcitx/candidatelist.h) 有頁長、全局游標、排列提示；[Classic UI](https://github.com/fcitx/fcitx5/blob/5.1.7/src/ui/classic/classicui.h) 有縱向開關；[輸入上下文](https://github.com/fcitx/fcitx5/blob/5.1.7/src/lib/fcitx/inputcontext.h) 可提交完整字串 | 適合 C++ 前端及細緻導航，但本機未裝，切換桌面框架有額外成本 |

**建議邊界：** 核心只收按鍵動作與允許使用的上下文，回傳組字、候選頁、高亮索引和要上屏的字串。先用命令列重播，前端只負責按鍵轉譯、呈現和提交。Python 僅用於測試腳本；核心先用 Rust，必要時才接原生組件。不要同時寫兩個 Linux 前端。Windows 仍需平台適配，不承諾直接複製檔案可用。

**未來前端驗收（非 Phase 1）：** `↓` 按住跨 5→6→7→8，`↑` 可回頁；`→` 預設編輯，末端轉選候選非必要。測 Tab、Space、Enter、中文確認後 Shift+1–5 選預測及 Alt+數字放行，橫排及四角避讓、瀏覽器／終端／編輯器、雙鍵盤 F13–F20 及焦點切換。第二鍵盤只發鍵碼時不依賴裝置識別。聲音走獨立動作及整句提交，不經候選。若 IBus 前端無法達標才試 Fcitx 5；旋鈕不影響選型。

### 選型補充：AI 維護成本及英文獨立接入

決定自研共用核心。以能否單獨重播一次查詢、追蹤排序、用小樣本回歸及避免多套組字狀態作為維護成本指標。Phase 1A 建議先用 Rust 離線驗證中文，C／C++ 按需要接入。詳見[常駐核心選型、故障隔離及量測計劃](runtime.md)。Phase 1B 採方案 C：直接使用英文詞庫及現成糾錯函式庫，優先 C／C++，由 Rust 統一排序。未採用的備選是封裝 [librime 公開 API](https://github.com/rime/librime/blob/master/src/rime_api.h)：可用獨立 session 選英文方案、取候選；標準 `RimeCandidate` 不直接提供分數及消耗長度，須額外校準及驗證。不要讓兩套引擎同時處理選字鍵或上屏。尚未實測此整合。

## 5. 授權與維護

以下是上游標示及工程風險清單，不是整包已獲再分發許可的結論。

| 資產 | 已查標示與分享前處理 |
|---|---|
| [三代](https://github.com/Arthurmcarthur/Cangjie3-Plus/blob/master/LICENSE)、[五代](https://github.com/Jackchows/Cangjie5/blob/master/LICENSE) | 各自 MIT，分別保留原作者及許可文字；不把這兩份許可推及其他倉頡表 |
| [OpenCC](https://github.com/BYVoid/OpenCC/blob/master/LICENSE) | 兩個字典檔頭標 Apache-2.0，保留授權、適用的通知及修改紀錄 |
| [Rime 粵語](https://github.com/rime/rime-cantonese/blob/main/LICENSE) | CC BY 4.0，記錄 CanCLID、來源、版本、修改、授權連結 |
| [八股文](https://github.com/rime/rime-essay/blob/master/LICENSE)、[Octagram 資料](https://github.com/lotem/rime-octagram-data/blob/master/LICENSE) | 倉庫附 LGPL v3 文本，獨立保存及評估衍生索引與來源供應責任。Rime 五代的字典檔頭另寫 GPL，與其倉庫根目錄 LGPL 不同，暫不打包 |
| [SymSpell](https://github.com/wolfgarbe/SymSpell#license) | 程式 MIT；詞頻檔來自 Google Books Ngram 及 SCOWL，需另核對署名和詞表各來源條款。在釐清前只用作本機對照 |
| 框架及工具 | [librime](https://github.com/rime/librime/blob/master/LICENSE) 為 BSD 三條款；所查 Fcitx 引擎標頭及 fcitx5-rime 原始碼標 LGPL-2.1-or-later。使用系統套件、複製原碼、靜態連結不是同一交付方式，發布前按實際依賴複核 |

每份資料獨立保存原始版本、授權、轉換腳本和差異報告；不要只發布無來源的合併大字典。更新先檢查消失的碼、字形、重碼、Top-5 變化，再切換索引，保留回退版本。個人別碼、最近歷史與公用資產分離。這次工作區只放探測腳本、索引清單及少量結果，不放整套上游詞庫。

## 重現及下一步

下列是研究對照，不是鍵盤的建置或安裝步驟。從專案根目錄用 Bash 執行。已有七份固定檔案時，將 `D` 設為資料夾，跳過下載。沒有時才使用網絡；只下載到新暫存目錄。

```bash
D=$(mktemp -d) && (
  set -eu
  while IFS=$'\t' read -r file sha url; do
    curl -fLsS "$url" -o "$D/$file"
  done < research/sources.tsv
)
```

```bash
# 同一個 shell，D 指向資料目錄。成功時 diff 無輸出；不可覆蓋預期結果。
(
  set -eu -o pipefail
  python3 research/probe.py "${D:?請先指定資料目錄}" | diff -u research/results.txt -
)
```

腳本先核對七份檔案的 SHA-256；上游網址已固定至具體提交。此掃描式對照不實作分詞、跨來源排序、按鍵事件或 UI，不能用其耗時或記憶體代表成品。Rust 開發分期、資料子集及測試證據以 [TODO](../docs/development/TODO.md) 為準。
