# Fusion IME 字庫來源清單

**繁體中文** · [English](DICTIONARY_SOURCES.en.md) · 2027-01-01

本機六個上游專案的七份檔案均符合[來源清單（manifest）](research/sources.tsv)。下載網址、完整提交版本及 SHA-256 以該檔為準。本文只記錄來源，不是授權書、完整第三方聲明或再分發許可。下列標示來自上游專案或檔頭；固定版本證據及未定事項見下方聲明。

## 公開輸入資料

| `data/` 本機檔名 | 固定版本上游原檔 | 用途 | 授權標示／來源 |
|---|---|---|---|
| `Cangjie3-Plus_cj3.txt` | [Arthurmcarthur/Cangjie3-Plus · `cj3.txt` · `26a3e71f`](https://github.com/Arthurmcarthur/Cangjie3-Plus/blob/26a3e71f6328ab3aa0505304803bb8d8092ee785/cj3.txt) | 三代倉頡、別碼及符號 | [MIT](https://github.com/Arthurmcarthur/Cangjie3-Plus/blob/26a3e71f6328ab3aa0505304803bb8d8092ee785/LICENSE) |
| `Cangjie5_Cangjie5_HK.txt` | [Jackchows/Cangjie5 · `Cangjie5_HK.txt` · `7c966240`](https://github.com/Jackchows/Cangjie5/blob/7c9662407709050ba4e403a9f689793c5d16b299/Cangjie5_HK.txt) | 五代倉頡、香港字形及註記 | [MIT](https://github.com/Jackchows/Cangjie5/blob/7c9662407709050ba4e403a9f689793c5d16b299/LICENSE) |
| `SymSpell_frequency_dictionary_en_82_765.txt` | [wolfgarbe/SymSpell · `SymSpell/frequency_dictionary_en_82_765.txt` · `91fe939e`](https://github.com/wolfgarbe/SymSpell/blob/91fe939e9c1259813ee817e95239629c5badf8ec/SymSpell/frequency_dictionary_en_82_765.txt) | 英文原詞、詞頻、補全及糾錯 | Google Books Ngram + SCOWL |
| `rime-essay_essay.txt` | [rime/rime-essay · `essay.txt` · `231c194e`](https://github.com/rime/rime-essay/blob/231c194e114d0cdd33cb8efb436d31faac55b8bc/essay.txt) | 中文單字及詞頻、詞語索引、公開接續詞 | [LGPL（附 v3，版本選項未定）](https://github.com/rime/rime-essay/blob/231c194e114d0cdd33cb8efb436d31faac55b8bc/LICENSE) |
| `rime-cantonese_jyut6ping3.words.dict.yaml` | [rime/rime-cantonese · `jyut6ping3.words.dict.yaml` · `7c38d083`](https://github.com/rime/rime-cantonese/blob/7c38d08310ffafe8d408942cc3d1bd6719e7a9d1/jyut6ping3.words.dict.yaml) | 香港詞彙；取詞面，不以讀音數加權 | [CC BY 4.0](https://github.com/rime/rime-cantonese/blob/7c38d08310ffafe8d408942cc3d1bd6719e7a9d1/LICENSE) |
| `OpenCC_STCharacters.txt` | [BYVoid/OpenCC · `data/dictionary/STCharacters.txt` · `a5180266`](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/data/dictionary/STCharacters.txt) | 簡轉繁及禁簡分類證據 | [Apache-2.0](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/LICENSE) |
| `OpenCC_TSCharacters.txt` | [BYVoid/OpenCC · `data/dictionary/TSCharacters.txt` · `a5180266`](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/data/dictionary/TSCharacters.txt) | 繁轉簡及分類證據 | [Apache-2.0](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/LICENSE) |

## 載入與分發

- 一般工作階段 (`src/session.rs`)載入倉頡碼表 (`src/dictionary.rs`)、含八股文及粵語詞面的中文詞庫 (`src/zh_lexicon.rs`)與 OpenCC TS。反向生成或禁簡另需 ST。缺英文資料仍可只用中文。安裝腳本要求七檔，比核心載入條件嚴格。
- Download.ps1 (`Download.ps1`) 從上游下載。Ubuntu 封裝 (`desktop/package.sh`)不含完整字庫；安裝腳本 (`desktop/install.sh`)首次設定時複製本機檔案。可攜版 (`.github/workflows/portable.yml`)附清單及下載工具。Rust 嵌入清單和少量共用字樣本 (`research/shared.txt`)，不是整套碼表。回歸資料 (`research/rc1.tsv`)及私人歷史不屬公開字庫輸入。
- 英文模組 (`src/english.rs`)實際讀取 82,834 個不同詞條（1,332,881 位元組），與檔名數字不同。使用詞頻資料，不是 SymSpell 的 C# 函式庫。Linux 命令列可選用系統 GNU Aspell 和 en_US 字典；Ubuntu 啟動器停用它。若要附帶分發，須另核授權。

[THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md) · [LICENSING](LICENSING.md)
