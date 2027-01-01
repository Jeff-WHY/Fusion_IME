# Fusion IME：基礎字庫與安裝流程

**繁體中文** · [English](DICTIONARY_INSTALLATION.en.md) · 2027-01-01 · 本機 P1 測試版；第 3–4 節為歷史提案，並非發行或法律核准

**首版建議：安裝包附引擎、授權文件及下載工具，不附七份完整第三方字庫。** 使用者按一次「安裝並下載」，從原作者處取得標準組合，驗證成功後即可離線輸入。無網絡時可匯入用戶已合法取得的同版本檔案。不要為了讓程式採 MIT 而刪除八股文或降低現有排名品質。

這裏的「隨包」包括 Git、Release、ZIP、`.deb`、安裝器內嵌檔、專案鏡像及預建索引。「下載」指使用者直接向固定上游取得，不是從 Fusion 的伺服器下載副本。**是否允許隨包分發，與引擎是否需要該檔，是兩個問題。** 下表是保守的發行政策，不是宣告某份資料禁止分發。依據：[固定來源與摘要](research/sources.tsv)、[逐檔來源](DICTIONARY_SOURCES.md)、[第三方證據](THIRD_PARTY_NOTICES.md)、[發行檢查表](LICENSING.md)。

## 1. 哪些可以放入 Basic？

| 字庫或內容 | 建議 | 理由與放行條件 |
|---|---|---|
| 獨立編寫的基本詞、例句、工程詞、縮寫及自定權重 | **可優先納入** | 先確認權利、作者、來源與資料授權。可考慮自行授權 CC0 或 CC BY 4.0；不自動套用引擎的 MIT。不可把外部詞表改名、切出高頻詞或重新排序便聲稱原創。 |
| 有明確 CC0 聲明或已核實適用公有領域的外部資料 | **可評估納入** | 確認聲明涵蓋實際版本、編排與資料庫權利；留存來源證據。這是未來選材準則，不是現有七檔的標籤。 |
| OpenCC `TSCharacters.txt`、`STCharacters.txt` | **最先考慮隨包的兩檔** | 兩檔明示 Apache-2.0。附[授權全文](LICENSES/OpenCC-LICENSE.txt)、原檔頭、適用通知及[作者資料](LICENSES/OpenCC-AUTHORS.txt)，如有修改需標示。固定版查核未見 `NOTICE`，更新時重查。兩檔只是繁簡輔助，不能獨立輸入倉頡。 |
| CanCLID `jyut6ping3.words.dict.yaml` | **有條件，首版下載** | CC BY 4.0 並非禁止分發。補齊指定署名、作品、來源、[授權](LICENSES/rime-cantonese-LICENSE.txt)、修改與免責資料，核對原庫版本及例外。以香港詞彙擴充包定位；目前載入器仍必讀。 |
| `Cangjie3-Plus/cj3.txt` | **首版下載，待核** | [三代 MIT](LICENSES/Cangjie3-Plus-LICENSE.txt) 是有利證據；仍須確認早期「五倉世紀」表的來源和修改、再分發權。 |
| `Cangjie5/Cangjie5_HK.txt` | **首版下載，待核** | [五代 MIT](LICENSES/Cangjie5-LICENSE.txt) 另行保留，核對原表、香港排序與註記。不能以三代許可代替。兩份碼表都是基本倉頡功能所需。 |
| Rime Essay `essay.txt` | **保留，首版下載** | [AUTHORS](LICENSES/rime-essay-AUTHORS.txt) 列多個來源，附 [LGPL v3](LICENSES/rime-essay-LICENSE.txt)。不是因 LGPL 而禁用。直接附原檔或衍生索引前，核對版本、通知、修改標示及適用的對應來源／重建要求。目前是中文排序、詞語及記憶試用的依賴。 |
| SymSpell `frequency_dictionary_en_82_765.txt` | **保留，首版下載** | 不是 C# 引擎。Google Books Ngram 與 SCOWL 的版本及組件通知待確認；不能只附 SymSpell 程式的 MIT。未釐清前不鏡像、不分發摘錄詞頻或合併表。 |
| 未獲許可的商業字典、抓取的受限資料、私人歷史及個人設定 | **不納入** | 按來源逐一審核；不把私人詞頻、最近詞或按鍵放進發行物。對商用友善的 Basic 亦排除僅限非商用的資料。 |

**未來真正的離線 Basic** 至少需要：已核權的倉頡三／五代碼表、獨立中文詞頻及詞語、英文詞頻，以及需要的繁簡映射。可另加自行整理的工程詞，例如 `printf`、`microcontroller`、`GPIOs`。目前沒有一套已核准、可直接取代七檔的完整 Basic。自行整理少量工程詞也不能代替通用英文詞頻。若更換詞頻來源，重新校準英文可信度及中文排名。

## 2. P1 實際操作（x86-64 本機測試版）

七檔合計 **16,067,705 bytes（15.32 MiB）**。只用可信的程式包；內嵌清單比對能發現外部清單改動，不能認證整個安裝包。只在自己控制的可寫本機目錄操作，不用網絡磁碟或連結。首次選 `y` 從固定上游補缺檔，`i` 輸入有權使用的原檔目錄，Enter 取消。先看 [第三方聲明](THIRD_PARTY_NOTICES.md)。檔名按清單第一欄，不轉換換行。

| 入口 | 開始 | 管理範例 |
|---|---|---|
| Windows 可攜 CLI | 解壓後雙擊 `Start.cmd` | `./keyboard.exe dictionaries check`、`./Download.ps1 import "D:\字庫 備份"` |
| Linux 可攜 CLI | `chmod +x keyboard Start.sh && ./Start.sh` | `./Start.sh check`、`./Start.sh import "/本機/字庫 備份"` |
| Ubuntu / Arch IBus | 安裝對應包後，普通帳戶執行 `fusion-setup` | `fusion-setup check`、`fusion-setup repair /本機/字庫` |

`check` 唯讀；`setup` 先檢查，只有缺檔才詢問；`import DIR` 絕不下載；壞檔需另執行 `repair`（詢問下載）或 `repair DIR`（離線），原件留在 `dictionary-backup-*`。只有自動測試等已明確同意的情況才用 `setup --yes` 或 `repair --yes`。Linux 線上用 curl，Windows 用系統 PowerShell；ZIP 內的 Download.ps1 是 [可攜入口](packaging/Download.ps1)，與 Windows TSF 工程包的同名入口不同。CLI 不是桌面輸入法。

可攜版保留旁邊的 `data/`，IBus 保留 `~/.local/share/keyboard-test/data/`。若有舊設定不覆寫；設定工具不讀個人歷史。鎖定寫入、同磁碟暫存、逐檔驗證並試載 `anmk` 後，首次整目錄改名；已有目錄只發布缺檔或明確修復的檔案，失敗逆序還原。此時不是整目錄原子切換；需支援硬連結。強制中止後重跑 `check`，再補檔或修復；未完成的 `.stage-*` 不會用作有效字庫。失敗時不要新增或切換輸入來源。

### Arch：一份本機 PKGBUILD，兩個桌面分開驗收

**已下載 Arch 建置包**：解開內層 `.tar.gz`，核對 `PKGBUILD` 和 `fusion-src.tar`，備妥建置依賴後在同目錄執行 `makepkg`。不用 clone，亦毋須執行 `arch/prepare.sh`。下段準備命令只供完整原始碼副本。


在已備妥建置依賴的 Arch x86-64 上以普通帳戶執行 `out=$(./arch/prepare.sh) && cd "$out" && makepkg`。腳本只收錄指定來源並填入本機 SHA-256，勿直接用模板。建置的 `cargo fetch --locked` 需要網絡或已填好的快取；不同於使用者下載字庫。檢查 `pacman -Qlp ./*.pkg.tar.zst`，確認後 `sudo pacman -U ./*.pkg.tar.zst`，再以普通帳戶執行 `fusion-setup`。移除前先切回原鍵盤並移除該輸入來源，再 `sudo pacman -R ibus-keyboard-test`，保留家目錄資料。

- **KDE Plasma + IBus（待實測）**：先確認目前 IBus 可用；在 `ibus-setup` 的輸入法清單新增 `Keyboard Test (倉頡 3/5 + English)`，按現有 IBus 切換鍵測試。若桌面沒有載入 IBus，先記錄工作階段，不直接改全域環境。
- **GNOME + IBus（待實測）**：重新登入後在設定 → 鍵盤 → 輸入來源新增該引擎，用桌面切換鍵測試。Ubuntu GNOME 沿用此入口。
- 兩端各記錄 `echo "$XDG_SESSION_TYPE"`、引擎是否列出、候選視窗、`anmk`、Shift、`think I am`、焦點及移除結果。Wayland／X11 未確認，不互相代替。

## 3. 建議的安裝畫面與流程（未實作）

```text
Fusion IME — 字庫設定
● 標準中英配置（推薦）：缺少 7 份，需下載約 15.32 MiB
○ 從本機資料夾匯入：選擇已取得的原檔
[來源、署名及授權]  [檢查檔案]  [安裝並下載]  [取消]
```

1. **先檢查，後連網。** 讀取隨可信版本附帶的清單，先查目的目錄及使用者指定的舊檔。列出每個檔案的用途、上游主機、版本、大小、授權及目前狀態。已齊全時顯示「離線啟用」，不發網絡請求。
2. **只取缺少的資料。** 用普通帳戶，在用戶確認後，以 HTTPS 從允許的固定上游下載。禁止任意檔名、路徑跳出、符號連結及未核准重新導向；限制大小、逾時和重試。不可執行下載資料。離線模式不得偷偷連網。
3. **先暫存整組。** 逐檔驗 SHA-256，並以目標版本的引擎檢查格式及試查。摘要必須來自可信安裝包，不可只信來自相同下載位置的新摘要。[Rust 載入器](src/dictionary.rs) 亦固定了預期值；首版資料版本應與引擎配套。
4. **成功才切換。** 在同一檔案系統建立版本目錄，驗證全部依賴後一次切換啟用版本；中止、磁碟滿、摘要錯誤或離線缺檔時保留原可用版本。新安裝未完成時，明列缺檔並提供重試或匯入，不將半套引擎設為預設鍵盤。
5. **平台分工。** Windows 可攜包沿用 PowerShell，加入共用狀態與修復流程；正式安裝版使用可寫入的用戶資料目錄，不寫入 `Program Files`。Linux 新增普通用戶的首次設定工具，不在 `.deb` 的 root 安裝腳本內下載。系統安裝與每個帳戶的字庫準備分開。
6. **安裝完成後離線使用。** 不在按鍵路徑連網。提供「檢查、修復、更新、回退、匯入、移除字庫」。移除時顯示受影響的功能，勿移除仍被使用的必要資料；保留設定、個人詞及記憶，另設明確清除操作。只報檔名和錯誤，不傳輸輸入或私人歷史。

## 4. 讓其他字庫真正變成選用包

| 階段 | 工作與放行門檻 |
|---|---|
| P1：先保留品質 | 保留七份固定原檔、現有分數及驗證。發行包加入 [MIT](LICENSE)、[第三方通知](THIRD_PARTY_NOTICES.md)及需要的全文。Linux 補下載入口，Windows 共用來源與離線匯入。**不需改解碼算法。** |
| P2：獨立語言包 | 新增版本化描述資料：`id`、`version`、`files`、`requires`、`features`、`bytes`、`license_ref`、`delivery`、`engine_compat`。沿用現有 TSV 作檔案真值；未知或不相容的包拒絕啟用。修改七檔硬性檢查、[中文載入器](src/zh_lexicon.rs)、Session 及記憶入口。按已選功能載入；沒有八股文時必須有替代詞頻或明示功能降級。 |
| P3：離線 Basic | 完成資料權利審查和品質回歸後，才打包核准資料。優先支援工程詞擴充；只有真的能在無網絡下查字，才顯示「離線基本版」。換字庫不能覆寫自訂詞或盲目累加重複詞頻。 |

**驗收清單**：乾淨機完整下載；已有七檔時零下載；單一缺檔只補一檔；損壞檔不覆寫並可明確修復；中斷及驗證失敗可回退；離線匯入無網絡；含中文與空格的路徑；私人檔不變；檢查 ZIP、`.deb` 和 CI 附件無未批准資料且授權可離線閱讀。P1 保留 [RC1 排名](research/rc1.tsv) 及 `my`、`anmk`、`zb`、`functoin` 等案例；P2 才驗少裝語言包及移除依賴。持續整合（CI）可先使用固定小樣本，完整測試再直接取得上游檔案，不把下載後的工作目錄當成發行附件。
