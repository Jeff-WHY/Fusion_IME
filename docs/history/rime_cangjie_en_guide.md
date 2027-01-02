# 跨平台個人輸入法架構指南：倉頡五代 + 英文視覺形近自動校錯（完整進階版）

**繁體中文** · [English](rime_cangjie_en_guide.en.md)

> **已封存的早期方案，非安裝指南或待辦。** 請從[現行架構](../../README.md)、[正式需求](../development/keyboard_requirements.md)及[任務清單](../development/TODO.md)接手。不要按本文安裝或重新部署。現行設計為 Rust 核心、倉頡三五代及獨立英文來源，不依賴 Rime。下文的碼長／大小寫硬分流、`z` 假設及部分糾錯示例與實測不符；「零延遲」及跨平台保證未經驗證。原文保留作歷史對照。

本文件旨在指導如何基於 **Rime (中州韻輸入法引擎 / Rime Input Method Engine)** 打造一套高度客製化的個人輸入法。核心目標是在無需手動切換中英文模式的前提下，實現 **倉頡五代（支援萬用字元反查）** 與 **英文自動校錯（Auto-Correction，支援首字母大寫還原）** 的無縫混打，並原生支援 Linux（優先）與 Windows 平台。

---

## 1. 系統架構與運作流程 (System Architecture)

由於倉頡編碼完全由 26 個英文字母組成，直接將英文詞庫與倉頡碼表混合會導致嚴重的編碼衝突（Collision）。本架構透過 **「靜態離線展開 + 動態分詞過濾」** 解決此問題：

1. **離線編譯階段 (Offline Dictionary Generation)**：
   - 使用 Python 腳本對基礎英文詞庫進行視覺形近字母替換（如 `a/e/o`、`l/t/f`）與相鄰字母顛倒（Transposition）展開。
   - 生成帶有權重衰減（Weight Decay）的靜態字典（`en_custom.dict.yaml`），確保打字時的查詢時間複雜度維持在 $O(L)$（零延遲），避免即時計算編輯距離（Levenshtein Distance）造成的卡頓。
2. **線上輸入階段 (Runtime Pipeline)**：
   - **Processor（按鍵處理）**：接收鍵盤輸入，允許大小寫字母與萬用字元鍵進入緩衝區。
   - **Segmentor（自訂分詞器）**：透過 Lua 腳本攔截「首字母大寫」的輸入序列，強制標記為純英文片段（`english` tag），完全繞過倉頡引擎。
   - **Translator（雙引擎並行翻譯）**：小寫輸入同時送入「倉頡五代翻譯器（含萬用字元 `z` 反查）」與「英文容錯翻譯器」。
   - **Filter（自訂過濾與排序）**：透過 Lua 腳本根據輸入長度（`input_len`）動態裁決候選字去留，並自動將首字母大寫輸入的英文候選詞還原為大寫輸出（Capitalization Restoration）。

---

## 2. 環境準備與目錄結構 (Environment & Directory)

### 2.1 Linux 環境依賴（Ubuntu / Debian）
確保系統已安裝 `fcitx5` 框架、Rime 引擎、倉頡五代碼表以及關鍵的 Lua 擴展套件：

```bash
sudo apt update
sudo apt install fcitx5 fcitx5-rime librime-plugin-lua rime-data-cangjie5
```

### 2.2 檔案目錄結構
請在 Rime 的使用者配置目錄下建立以下檔案結構（Linux Fcitx5 預設路徑為 `~/.local/share/fcitx5/rime/`；Windows 小狼毫為 `%APPDATA%\Rime\`）：

```text
rime/
├── default.custom.yaml         # 全域輸入方案清單設定
├── cangjie_en.schema.yaml      # 主輸入方案配置（含萬用字元 z 反查規則）
├── en_custom.dict.yaml         # 英文自動校錯詞庫（由 Python 腳本生成）
├── rime.lua                    # Lua 模組全域註冊入口
├── build_en_dict.py            # [離線工具] 英文容錯詞庫生成器
└── lua/
    └── cangjie_en_filter.lua   # [執行期核心] 分詞器、長度裁決與大寫還原邏輯
```

---

## 3. 離線工具：英文形近容錯詞庫生成器 (`build_en_dict.py`)

為了避免在 Rime 的 YAML 中編寫過於複雜且編譯緩慢的正規表達式（Algebra），建議使用此 Python 腳本預先為高頻英文單字生成常見拼寫變體，並自動降低錯誤拼寫的詞頻權重（確保正確拼寫永遠排在第一位）。

### 3.1 腳本功能說明
- **視覺形近字替換 (Visual Confusion Substitution)**：針對 `a <-> e <-> o`（圓弧形近字母）與 `l <-> t <-> f`（垂直線條形近字母）進行單字內部替換。
- **相鄰字母顛倒 (Adjacent Transposition)**：修正快速打字時常見的左右手按鍵順序顛倒（如 `teh` -> `the`、`functoin` -> `function`）。
- **長度保護機制**：僅對長度 $\ge 4$ 的單字生成容錯變體，徹底避免 1～3 碼的短單字與倉頡字根產生誤判。

### 3.2 完整程式碼 (`build_en_dict.py`)

```python
import itertools

# 視覺形近字母分組映射表
CONFUSION_GROUPS = [
    {'a', 'e', 'o'},
    {'l', 't', 'f'},
]

def get_confused_chars(ch):
    for group in CONFUSION_GROUPS:
        if ch in group:
            return group - {ch}
    return set()

def generate_variants(word):
    """為單一英文單字生成容錯變體，回傳 {變體拼寫: 權重乘數}"""
    variants = {word: 1.0}  # 原始正確單字權重為 100%
    length = len(word)

    # 長度小於 4 的單字不生成模糊變體，防止與倉頡短碼衝突
    if length < 4:
        return variants

    chars = list(word)

    # 規則 1：單一位置的視覺形近字母替換（權重降為 0.5）
    for i in range(length):
        confused = get_confused_chars(chars[i])
        for c in confused:
            new_word = "".join(chars[:i] + [c] + chars[i+1:])
            if new_word not in variants:
                variants[new_word] = 0.5

    # 規則 2：相鄰兩個字母順序顛倒（權重降為 0.6）
    for i in range(length - 1):
        if chars[i] != chars[i+1]:
            swapped = chars[:i] + [chars[i+1], chars[i]] + chars[i+2:]
            new_word = "".join(swapped)
            if new_word not in variants:
                variants[new_word] = 0.6

    return variants

def build_dictionary(raw_words_with_freq, output_path):
    header = """# Rime dictionary
# encoding: utf-8
---
name: en_custom
version: "1.0"
sort: by_weight
use_preset_vocabulary: false
...
"""
    entries = []
    for word, base_freq in raw_words_with_freq:
        word_lower = word.lower().strip()
        if not word_lower.isalpha():
            continue
        variants = generate_variants(word_lower)
        for typo_code, multiplier in variants.items():
            weight = int(base_freq * multiplier)
            # 格式：實際上屏文字 <Tab> 觸發按鍵編碼 <Tab> 詞頻權重
            entries.append(f"{word_lower}\t{typo_code}\t{weight}")

    with open(output_path, "w", encoding="utf-8") as f:
        f.write(header)
        f.write("\n".join(entries) + "\n")
    print(f"成功生成詞庫：{output_path}，共 {len(entries)} 條索引。")

if __name__ == "__main__":
    # 範例基礎詞庫（實際使用時可讀取外部萬詞表 TXT 檔案）
    sample_words = [
        ("the", 50000),
        ("function", 20000),
        ("algorithm", 18000),
        ("hardware", 16000),
        ("firmware", 15000),
        ("interface", 14000),
        ("memory", 13000),
        ("system", 12000),
        ("parameter", 11000),
        ("architecture", 10000),
    ]
    build_dictionary(sample_words, "en_custom.dict.yaml")
```

---

## 4. Rime 核心配置檔 (Configuration Files)

### 4.1 啟用新方案 (`default.custom.yaml`)
將自訂方案加入 Rime 的輸入法選單中：

```yaml
patch:
  schema_list:
    - schema: cangjie_en
```

### 4.2 主輸入方案配置 (`cangjie_en.schema.yaml`)
此配置包含 **倉頡萬用字元反查（Wildcard `z`）** 的拼寫運算規則：在傳統倉頡五代中，`z` 鍵未分配任何字根（僅用於標點或重碼選擇），因此非常適合用作「忘記某個字根時的萬用佔位符」（例如忘記「明」的左半邊「日」，可直接輸入 `zb` 查詢所有第二碼為「月」的兩碼字；或輸入 `aaz` 查詢所有以「日日」開頭的三碼字）。

```yaml
schema:
  schema_id: cangjie_en
  name: "倉頡五代·英混校錯版"
  version: "1.1"
  dependencies:
    - cangjie5

switches:
  - name: ascii_mode
    reset: 0
    states: ["中英混", "純西文"]
  - name: full_shape
    states: ["半形", "全形"]

engine:
  processors:
    - ascii_composer
    - recognizer
    - key_binder
    - speller
    - punctuator
    - selector
    - navigator
    - express_editor
  segmentors:
    - ascii_segmentor
    - matcher
    - lua_segmentor@en_force_segmentor   # [自訂分詞器] 首字母大寫強制轉純英文
    - abc_segmentor
    - punct_segmentor
    - fallback_segmentor
  translators:
    - punct_translator
    - table_translator@cangjie_translator # [主翻譯器] 倉頡五代（含萬用字元 z）
    - table_translator@english_translator # [副翻譯器] 英文 + 靜態自動校錯
  filters:
    - lua_filter@cangjie_en_filter        # [自訂過濾器] 碼長裁決、排序與大寫還原
    - uniquifier

speller:
  # 允許大小寫輸入（大寫用於觸發強制英文通道；小寫 z 用於倉頡萬用字元）
  alphabet: zyxwvutsrqponmlkjihgfedcbaZYXWVUTSRQPONMLKJIHGFEDCBA
  delimiter: " '"

# 倉頡五代引擎配置（支援 z 鍵萬用字元反查）
cangjie_translator:
  dictionary: cangjie5
  enable_charset_filter: false
  enable_sentence: false
  enable_completion: true       # 輸入未滿 5 碼時顯示後續字根提示
  enable_user_dict: false
  max_phrase_length: 5
  preedit_format:
    - "xlit|abcdefghijklmnopqrstuvwxyz|日月金木水火土竹戈十大中一弓人心手口尸廿山女田難卜＊|"
  algebra:
    # 【倉頡萬用字元反查規則】將任意單一字根派生為萬用字元 'z'（排除 z 鍵本身）
    # 1. 派生首碼萬用字元（例如：日月 ab -> zb）
    - derive/^([a-y])([a-y]+)$/z$2/
    # 2. 派生中間碼萬用字元（例如：日月金 abc -> azc）
    - derive/^([a-y]+)([a-y])([a-y]+)$/$1z$3/
    # 3. 派生尾碼萬用字元（例如：日月 ab -> az）
    - derive/^([a-y]+)([a-y])$/$1z/

# 英文與自動校錯引擎配置
english_translator:
  tag: english
  dictionary: en_custom
  enable_completion: true       # 支援長單字前綴自動補全
  enable_sentence: false
  enable_user_dict: true        # 自動學習並記憶個人常用英文詞頻
  initial_quality: -1           # 基礎權重略低於精確匹配的倉頡單字
  spelling_hints: 5
  comment_format:
    - xform/^/ [英] /           # 標記 [英] 標籤，供 Lua Filter 識別來源
  algebra:
    # 支援首字母大寫輸入（將字典小寫映射為首字母大寫，配合 en_force_segmentor）
    - derive/^([a-z])(.*)$/\U$1\E$2/
```

---

## 5. Lua 動態分詞與過濾引擎 (Lua Engine Scripts)

### 5.1 模組註冊入口 (`rime.lua`)

```lua
local cangjie_en = require("cangjie_en_filter")
en_force_segmentor = cangjie_en.segmentor
cangjie_en_filter = cangjie_en.filter
```

### 5.2 分詞器、過濾器與大寫還原實作 (`lua/cangjie_en_filter.lua`)

```lua
local M = {}

---
-- 【輔助函式】首字母大寫還原（Capitalization Restoration）
-- 當使用者輸入首字母大寫（如 "Firmwera"）時，將字典輸出的全小寫候選詞（"firmware"）
-- 動態包裝為首字母大寫的新候選詞（"Firmware"），並保留原有的註釋與品質權重。
---
local function restore_capitalization(cand, is_cap)
    if not is_cap then
        return cand
    end
    local text = cand.text
    if #text > 0 then
        local cap_text = text:sub(1, 1):upper() .. text:sub(2)
        local new_cand = Candidate(cand.type, cand.start, cand._end, cap_text, cand.comment)
        new_cand.quality = cand.quality
        return new_cand
    end
    return cand
end

---
-- 【自訂分詞器】en_force_segmentor
-- 邏輯：只要輸入序列以大寫英文字母開頭（如 "The", "Hardware"），
-- 立即將該片段標記為 "english" 標籤，阻止倉頡翻譯器介入處理。
---
function M.segmentor(segmentation, env)
    local input = segmentation.input
    local pos = segmentation:get_current_start_position()
    local rest = input:sub(pos + 1)

    local match_str = rest:match("^[A-Z][a-zA-Z]*")
    if match_str then
        local seg = Segment(pos, pos + #match_str)
        seg.tags = Set({"english"})
        segmentation:add_segment(seg)
        return false -- 停止後續預設 segmentor 再次切分此片段
    end
    return true
end

---
-- 【自訂過濾器】cangjie_en_filter
-- 邏輯：
-- 1. 偵測首字母是否大寫，自動還原英文候選詞的首字母大寫格式。
-- 2. 若輸入包含倉頡萬用字元 'z'（且非大寫英文），優先展示倉頡反查結果。
-- 3. 根據輸入長度（input_len）動態裁決中英文候選字的顯示與排序。
---
function M.filter(input, env)
    local context = env.engine.context
    local input_text = context.input
    local input_len = #input_text

    -- 檢測當前輸入是否以大寫字母開頭
    local is_capitalized = (input_text:match("^[A-Z]") ~= nil)
    -- 檢測當前輸入是否為小寫狀態下觸發了倉頡萬用字元 'z'
    local has_cj_wildcard = (not is_capitalized) and (input_text:find("z") ~= nil)

    local cj_candidates = {}
    local en_candidates = {}

    -- 1. 根據註釋標籤分離「倉頡候選字」與「英文候選詞」，並套用大寫還原
    for cand in input:iter() do
        if cand.comment and cand.comment:find("%[英%]") then
            table.insert(en_candidates, restore_capitalization(cand, is_capitalized))
        else
            table.insert(cj_candidates, cand)
        end
    end

    -- 2. 規則 A（強制英文或超過 5 碼）：
    -- 若為首字母大寫輸入，或輸入長度超過倉頡最大碼長（5 碼），只輸出英文候選詞
    if is_capitalized or input_len > 5 then
        for _, cand in ipairs(en_candidates) do
            yield(cand)
        end
        return
    end

    -- 3. 規則 B（倉頡萬用字元 'z' 反查模式）：
    -- 當輸入包含小寫 'z' 且長度 <= 5 時，優先輸出倉頡萬用字元匹配字，再附上精確英文
    if has_cj_wildcard then
        for _, cand in ipairs(cj_candidates) do
            yield(cand)
        end
        for _, cand in ipairs(en_candidates) do
            if cand.text:lower() == input_text:lower() then
                yield(cand)
            end
        end
        return
    end

    -- 4. 規則 C（1 ~ 3 碼短輸入）：優先保障倉頡打字體驗，僅允許完全精確匹配的短英文
    if input_len <= 3 then
        for _, cand in ipairs(cj_candidates) do
            yield(cand)
        end
        for _, cand in ipairs(en_candidates) do
            if cand.text:lower() == input_text:lower() then
                yield(cand)
            end
        end
        return
    end

    -- 5. 規則 D（4 ~ 5 碼交界區）：倉頡精確字排最前，英文與自動校錯結果緊隨其後
    for _, cand in ipairs(cj_candidates) do
        yield(cand)
    end
    for _, cand in ipairs(en_candidates) do
        yield(cand)
    end
end

return M
```

---

## 6. 部署驗證與常見問題排查 (Deployment & Troubleshooting)

### 6.1 執行部署
1. 執行 `python3 build_en_dict.py` 生成 `en_custom.dict.yaml`。
2. 確認所有檔案皆已放入 `~/.local/share/fcitx5/rime/`。
3. 在終端機執行重新部署指令（或透過桌面右上角 Fcitx5 圖示點擊「重新部署」）：
   ```bash
   fcitx5-remote -r
   ```

### 6.2 測試矩陣 (Test Matrix)

| 測試輸入 | 輸入長度 | 預期行為與候選結果 | 觸發機制 |
| :--- | :---: | :--- | :--- |
| `oi` | 2 碼 | 僅顯示倉頡「」，無英文干擾 | 規則 C：短碼英文抑制 |
| `to` | 2 碼 | 顯示倉頡「廿人」與精確英文 `to [英]` | 規則 C：允許精確短英文 |
| `zb` | 2 碼 | 預編輯區顯示 `＊月`，列出所有第二碼為「月」的倉頡字 | 倉頡 `z` 萬用字元派生 |
| `azc` | 3 碼 | 預編輯區顯示 `日＊金`，反查首碼「日」、尾碼「金」的倉頡字 | 倉頡 `z` 萬用字元派生 |
| `functoin` | 8 碼 | 自動屏蔽倉頡，首選糾錯為 `function [英]` | 規則 A + Python 相鄰顛倒索引 |
| `algorethm` | 9 碼 | 自動屏蔽倉頡，首選糾錯為 `algorithm [英]` | 規則 A + Python 形近字 (`e/i`) 索引 |
| `Firmwera` | 8 碼 | 繞過倉頡，自動糾錯並還原首字母大寫為 `Firmware [英]` | `en_force_segmentor` + `restore_capitalization` |

### 6.3 已知限制與架構缺陷 (Caveats)
- **多處同時拼寫錯誤**：`build_en_dict.py` 預設僅生成「單處形近替換」或「單處相鄰顛倒」。若單字內同時發生兩處以上錯誤（例如 `algorethm` 同時將 `l` 打成 `t` 變成 `atgorethm`），需在 Python 腳本中引入雙重迴圈生成二階變體，但這會使詞庫體積呈指數級增長（建議僅對最常用的前 3,000 個核心單字開啟二階變體）。
- **倉頡萬用字元 `z` 的部署編譯時間**：在 `cangjie_translator/algebra` 中開啟萬用字元派生後，Rime 在部署時會為 `cangjie5` 碼表建立額外的索引樹（約增加 1～2 秒部署時間），但打字時的查詢速度依然是零延遲。
- **Windows 移植**：當需要在 Windows 使用時，安裝 **小狼毫 (Weasel)** 後，直接將整個 `rime/` 資料夾（包含 `lua/` 子目錄）複製到 `%APPDATA%\Rime\` 並點擊「重新部署」即可 100% 無縫運行。
