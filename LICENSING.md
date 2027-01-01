# Fusion IME 授權與署名指南

**繁體中文** · [English](LICENSING.en.md) · 2027-01-01 · 發行檢查表，非正式授權書或法律意見

**決定：自有程式碼採 MIT，保留現有字庫。** MIT 只適用於本專案有權授權的內容。字庫、依賴及引用材料保留各自條款。署名（attribution）是說明誰提供了甚麼，不表示對方推薦或認可 Fusion。無須為每個字或每次選字顯示授權。

本頁回答「哪一份聲明放在哪裏」。[字庫來源清單](DICTIONARY_SOURCES.md)記錄原始檔與固定版本；[下載清單](research/sources.tsv)記錄網址及 SHA-256。下列為交接與審核清單，**不代表所有授權已核實或所有發行物已補齊文件**。版本依據是本機工作樹，不代表所有遠端分支。

## 1. 自有部分：MIT 放在哪裏？

| 部分 | 建議落點與內容 |
|---|---|
| Rust 核心、各自製輸入來源、CLI、Linux 前端、自製工具及測試 | 根目錄 `LICENSE` 放[標準 MIT 英文全文](https://opensource.org/license/mit)，包含確認後的年份、版權持有人及免責條款。可在自有檔標 `SPDX-License-Identifier: MIT`；不能用標識取代隨附全文。先排除抄錄程式、第三方素材及未獲授權的貢獻。 |
| 專案說明、範例、設定、研究與測試資料 | `README.md`、`README.en.md` 明列適用範圍、第三方例外及聲明入口。原創說明文件是否也用 MIT 需明說；外來段落、截圖及取自字庫的樣本另核來源。不要把歷史草案視作可直接授權的原創程式。 |
| Rust 套件 | `Cargo.toml` 的 `[package]` 可標 `license = "MIT"`。`publish = false` 不是授權。工作區成員需分別核對，勿把第三方字庫授權加入自有套件的 SPDX 表達式。 |
| Windows TSF 前端與工程包 | 自有部分可採相同政策。另查實際發行分支、SDK 範例、執行階段及 DLL；根目錄聲明不會自動進入獨立 ZIP。不可假設本機未追蹤的 Windows 檔已在發行分支。 |
| 第三方 | 雙語 `THIRD_PARTY_NOTICES.md`／`THIRD_PARTY_NOTICES.en.md` 列組件、版本、作者、來源、修改、是否附帶及全文位置。`LICENSES/` 依組件保存原始授權與適用的 `NOTICE`。不同作者的 MIT 聲明不能用 Fusion 自己的一份替代。 |

MIT 允許商用、修改及閉源再分發，不要求公開改動。分發副本或重要部分時保留版權與許可聲明。

[LICENSE](LICENSE) · `Copyright (c) 2026-2027 Fusion IME contributors`

此授權僅涵蓋專案自有且有權授權的程式碼。第三方條款見 [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)。

## 2. 交付清單

**條款**：分發 MIT 副本或重要部分保留各自版權、許可和免責全文。Rust 成品另附標準庫授權、適用例外、連結庫所需通知和全文。**專案做法**：以下位置、雙語、附上整個 `LICENSES/` 供查閱是建議，不是每項授權都要求的格式。每包獨立可讀；若不附原始碼，另製無失效連結的隨包清單。

| 發行物 | 所需內容及建議位置 |
|---|---|
| 原始碼 | 根 MIT、雙語 README、第三方聲明、來源表和引用全文；只引用未附帶的套件不當成已分發。另核貢獻和樣本。 |
| CLI ZIP (`.github/workflows/portable.yml`) | 解壓根目錄加 MIT、第三方聲明、Rust 及目標執行階段全文，Linux 含 LGPL 2.1；保留下載說明及清單。P1 已加入複製清單。 |
| Ubuntu deb (`desktop/package.sh`) | `/usr/share/doc/ibus-keyboard-test/copyright` 放 MIT 和連結庫告知，同目錄附第三方聲明、Rust、LGPL 2.1 等全文；P1 已加入封裝腳本。另驗相容庫可替換。 |
| Windows TSF | 主包根目錄放 MIT、Rust、原生元件通知和必要全文；獨立復原包另放 MIT 及其原生元件所需通知。兩者都要更新白名單及摘要。日後安裝器另驗。 |
| 使用者下載 (`Download.ps1`) | 下載前建議顯示來源、條款和處理說明，保留原檔頭；Ubuntu 安裝 (`desktop/install.sh`)只複製已備妥的本機資料。自行下載不是再分發許可。 |
| 離線包 | 目前不做。逐檔按第三方聲明核權，`licenses/` 附原文和適用通知、修改日期、來源及必要重建材料；條款不明的原檔、摘錄、快取和合併索引不包。 |

## 3. 證據與發布前待辦

- 已核：七檔摘要、六庫固定版本、十份 crate 壓縮檔及兩個根目標依賴樹、本機 Linux 動態依賴、Windows 固定版鎖檔及封裝清單。P1 已在本機重建 Linux 測試包，未發布。
- policy.rs (`src/policy.rs`) 嵌入 shared.txt (`research/shared.txt`) 的「明」，dictionary.rs (`src/dictionary.rs`) 嵌入來源清單。探測結果 (`research/results.txt`)有實際碼表及排名摘錄。逐項核對 `research/{b2,rc1,r7}.tsv`、測試、範例、歷史指南、引文和圖示，未證明原創或獲許可的部分先排除；勿附私人資料。
- P1 已更新 Cargo 授權欄位、封裝及 CI；Windows CLI 原生自動測試已通過；TSF 日常桌面待驗。發行前解壓每包核對檔案、相對連結、原文摘要及實際連結，補齊例外或停止交付。

```sh
awk '{print $2 "  data/" $1}' research/sources.tsv | sha256sum -c -
for t in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do cargo tree --offline --locked --target "$t"; done
rustc -Vv
readelf -d target/release/keyboard target/release/keyboard-ibus | grep NEEDED
```
