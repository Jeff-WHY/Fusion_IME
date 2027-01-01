# Fusion IME — 第三方聲明

**繁體中文** · [English](THIRD_PARTY_NOTICES.en.md) · 2027-01-01 · [LICENSING](LICENSING.md) · [DICTIONARY_SOURCES](DICTIONARY_SOURCES.md) · [SHA-256](research/sources.tsv)

本清單涵蓋外部資料、連結程式及查核用參考，並非每個包都附帶它們。原始授權文字優先；作者不代表認可本產品。

## 1. 使用者從上游取得的資料

七個原檔均未修改；本機命名、用途、固定提交和原檔連結見 [DICTIONARY_SOURCES](DICTIONARY_SOURCES.md)。下述處理只用於本機查詢，不提供鏡像、擷取表或索引。所附聲明取自同一提交根目錄的 LICENSE 或 AUTHORS。作者名單不等於完整權利鏈。

### cj3.txt · Cangjie5_HK.txt

- [Cangjie3-Plus README](https://github.com/Arthurmcarthur/Cangjie3-Plus/blob/26a3e71f6328ab3aa0505304803bb8d8092ee785/README.md) · [Cangjie3-Plus-LICENSE](LICENSES/Cangjie3-Plus-LICENSE.txt) · © 2025 朱邦復（發明）/倉頡之友·馬來西亞（修訂）/倉頡三代補完計劃（修訂）
- [Cangjie5 README](https://github.com/Jackchows/Cangjie5/blob/7c9662407709050ba4e403a9f689793c5d16b299/README.md) · [Cangjie5-LICENSE](LICENSES/Cangjie5-LICENSE.txt) · © 2025 朱邦復（發明）/倉頡之友·馬來西亞（修訂）/倉頡五代補完計劃（修訂）

兩庫各標 MIT，合併查詢、去重不合併兩份聲明。兩者均改自[倉頡平台 2012](https://chinesecj.com/forum/forum.php?mod=viewthread&tid=2596)「五倉世紀」。免費及歡迎複製使用不等於明示允許修改後再授權。另查原表、香港表排序及字形註記；未釐清前不附帶。

### essay.txt · 八股文

[rime-essay README](https://github.com/rime/rime-essay/blob/231c194e114d0cdd33cb8efb436d31faac55b8bc/README.md) · [rime-essay-AUTHORS](LICENSES/rime-essay-AUTHORS.txt) · [rime-essay-LICENSE](LICENSES/rime-essay-LICENSE.txt) + [GPL-3](LICENSES/GPL-3.txt)

Gong Chen、Kunki Chiu、ksqsf 整理。AUTHORS 明列 essay.txt 為 LGPL，來源有新酷音（LGPL）、OpenCC 及 Android Pinyin IME（Apache-2.0）、萌典（CC0 1.0）；rime-ice、rime-frost 列作靈感。README 指向 LGPLv3；資料首行為詞頻，未見 only 或 or-later 聲明。不自行補版本後綴，亦不把 FSF 的條款版權當資料版權。

讀取詞頻不等於分發詞庫。原檔、詞頻子集及預建索引均暫不附帶；先確認各原料版本與通知、LGPL 適用方式和索引是否衍生。若適用，保留通知及兩份全文、標示修改和日期、按條款提供相應授權的可修改來源、生成工具與重建步驟；不可只交二進位索引。

### jyut6ping3.words · 2026.12.28

粵拼詞庫 — 粵語計算語言學基礎建設組 CanCLID、貢獻者 / Cantonese lexicon — CanCLID and contributors · [CanCLID](https://github.com/CanCLID/rime-cantonese-upstream) → [rime-cantonese README](https://github.com/rime/rime-cantonese/blob/7c38d08310ffafe8d408942cc3d1bd6719e7a9d1/README.md) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [rime-cantonese-LICENSE](LICENSES/rime-cantonese-LICENSE.txt)

Fusion 取詞面、去重，不按讀音數加權。分享時依 §3 保留指定署名、來源連結、適用版權與免責聲明、授權連結及先前修改紀錄，標明本次處理，不加限制。檔頭未鎖定 CanCLID 原庫提交；另核例外，不包含其他模型。

### OpenCC · STCharacters.txt / TSCharacters.txt

[OpenCC README](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/README.md) · Carbo Kuo / [OpenCC-AUTHORS](LICENSES/OpenCC-AUTHORS.txt) · [OpenCC-LICENSE](LICENSES/OpenCC-LICENSE.txt)

兩檔檔頭各標 Apache-2.0。ST 簡轉繁、TS 繁轉簡，亦作分類；保留 TS 罕字審核註記。固定版[完整樹](https://api.github.com/repos/BYVoid/OpenCC/git/trees/a5180266ceec7881fa10e487d4c49f513ba80d9f?recursive=1)未見 NOTICE。依 §4 隨附授權、保留適用聲明、顯著標明改檔；若新版本附 NOTICE，傳遞相關內容。沒有連結 OpenCC 引擎。

### SymSpell · frequency_dictionary_en_82_765.txt

[SymSpell README](https://github.com/wolfgarbe/SymSpell/blob/91fe939e9c1259813ee817e95239629c5badf8ec/README.md) · [SymSpell-LICENSE](LICENSES/SymSpell-LICENSE.txt)

程式 LICENSE © 2018 Wolf Garbe，README 另列 2025；未附 C# 程式。資料無授權檔頭。README 說以 Google Books Ngram 頻率與 SCOWL 詞表取交集，連向 datasetsv2，未指定確切語料包和 SCOWL 版次。

[Google Books Ngram](https://books.google.com/ngrams/datasets) · [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/legalcode) · [SCOWL v1](https://wordlist.aspell.net/scowl_v1-readme) · [ESDB](https://github.com/en-wl/wordlist/blob/v2/Copyright)

先核 Google 版次、作品及指定署名、連結和改編說明，取得相符的 Kevin Atkinson 及各詞表權利人聲明、許可與免責全文。不可拿現版或系統字典代替；不附帶詞頻及衍生表。

## 2. Rust

根 Cargo.lock 的十份原始套件已逐一比對壓縮檔摘要，未套補丁；均可選 MIT 或 Apache-2.0，這裏選 MIT，隨副本保留以下各自的 LICENSE-MIT。Linux GNU 和 Windows MSVC 的 x86_64 根目標皆直接用 sha2，另八個間接套件；libc 僅在鎖檔，不在這兩棵樹。這不代表沒有系統 C 函式庫。

| Crate | MIT |
|---|---|
| [block-buffer 0.12.3](https://crates.io/crates/block-buffer/0.12.3) | [Copyright (c) 2018-2025 The RustCrypto Project Developers](LICENSES/block-buffer-0.12.3.txt) |
| [cfg-if 1.0.5](https://crates.io/crates/cfg-if/1.0.5) | [Copyright (c) 2014 Alex Crichton](LICENSES/cfg-if-1.0.5.txt) |
| [const-oid 0.10.3](https://crates.io/crates/const-oid/0.10.3) | [Copyright (c) 2020-2026 The RustCrypto Project Developers](LICENSES/const-oid-0.10.3.txt) |
| [cpufeatures 0.3.2](https://crates.io/crates/cpufeatures/0.3.2) | [Copyright (c) 2020-2026 The RustCrypto Project Developers](LICENSES/cpufeatures-0.3.2.txt) |
| [crypto-common 0.2.2](https://crates.io/crates/crypto-common/0.2.2) | [Copyright (c) 2021-2026 RustCrypto Developers](LICENSES/crypto-common-0.2.2.txt) |
| [digest 0.11.3](https://crates.io/crates/digest/0.11.3) | [Copyright (c) 2017-2025 RustCrypto Developers](LICENSES/digest-0.11.3.txt) |
| [hybrid-array 0.4.16](https://crates.io/crates/hybrid-array/0.4.16) | [Copyright (c) 2022-2026 The RustCrypto Project Developers](LICENSES/hybrid-array-0.4.16.txt) |
| [libc 0.2.192](https://crates.io/crates/libc/0.2.192) | [Copyright (c) The Rust Project Developers](LICENSES/libc-0.2.192.txt) |
| [sha2 0.11.3](https://crates.io/crates/sha2/0.11.3) | [Copyright (c) 2016-2026 The RustCrypto Project Developers](LICENSES/sha2-0.11.3.txt) |
| [typenum 1.20.1](https://crates.io/crates/typenum/1.20.1) | [Copyright (c) 2014 Paho Lurie-Gregg](LICENSES/typenum-1.20.1.txt) |

本機 rustc 1.100.0（0ef1bc386）標準庫：The Rust Project Developers 及貢獻者。一般部分選 [Apache-2.0](LICENSES/Apache-2.0.txt)；另附[工具鏈原始聲明](LICENSES/Rust-1.100.0-library.html)，含例外及建置依賴，並非精確連結清單。stable 可變，發版須比對實際工具鏈、內建函式、啟動物件及例外全文。

工具鏈補充全文（按適用範圍）：[Unicode-3.0](LICENSES/Unicode-3.0.txt) · [LLVM-exception](LICENSES/LLVM-exception.txt) · [GCC-exception-3.1](LICENSES/GCC-exception-3.1.txt)

## 3. Linux · Ubuntu amd64

本機兩個執行檔均動態使用 glibc（libc、libm、載入器；libc6 2.39-0ubuntu8.14）及 libgcc_s（libgcc-s1 14.2.0-4ubuntu2~24.04.2）。前者主要 LGPL-2.1+，後者查 [GCC 執行階段例外](https://www.gnu.org/licenses/gcc-exception-3.1.html)及適用條件，不能推及全部檔案。

只有 IBus 引擎另用 libibus-1.0-5 1.5.29-2（Peng Huang、Red Hat, Inc.、Takao Fujiwara）、GLib/GObject（libglib2.0-0t64 2.80.0-6ubuntu3.10，多位作者）。這些系統庫未改、未捆綁；主要依 [LGPL-2.1](LICENSES/LGPL-2.1.txt) 或更新版本。依 §6 顯著告知使用及授權、附全文、允許為自己使用而修改及為除錯而逆向工程；採 §6(b) 須可換用介面相容的修改庫。顯示版權時加庫版權和授權入口。

可選外部程序 GNU Aspell 0.60.8.1-1build1（Kevin Atkinson，主要 LGPL-2.1+），Ubuntu 啟動器停用。aspell-en 2020.12.07-0-1 的聲明另列 SCOWL 2016.11.20 和 Ispell 詞綴；兩者均不附帶。逐檔作者、例外與許可見本機各 `/usr/share/doc/<package>/copyright`。如改成捆綁，先核對實際版本、全文、對應來源與替換方式。

## 4. Windows TSF · 639d40a

[Cargo.lock](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/Cargo.lock) · [engine lock](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/platform/windows/Cargo.lock) · [CI](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/.github/workflows/tsf-native.yml) · [native](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/platform/windows/tests/native.cmd) · [package](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/platform/windows/packaging/package.ps1)

固定提交兩鎖檔的外部套件與上表相同，CI 指定 Rust 1.100.0。主包含 engine.exe、service.dll、TypingLab.exe 及復原工具；獨立復原包只含 recovery.exe 及配套檔，勿按 Rust 主包列依賴。TypingLab 及 recovery 使用 /MT，檢查 DLL 匯入不足以排除靜態執行階段。待核每個成品的 Microsoft 工具版本、SDK 範例、CRT 及再分發權，不附未確認元件。未檢驗實際 ZIP。
