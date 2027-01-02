# P1 字庫設定 · x86-64

**繁體中文** · [English](DICTIONARY_INSTALLATION.en.md)

先選[測試包](../../README.md)。包內不附字庫，[固定清單](../../research/sources.tsv)列明檔名、摘要及網址。另見[逐檔來源](../../DICTIONARY_SOURCES.md)及[早期設計](../history/dictionary-design.md)。

七檔合計 **16,067,705 bytes（15.32 MiB）**。只用可信的程式包；內嵌清單比對能發現外部清單改動，不能認證整個安裝包。只在自己控制的可寫本機目錄操作，不用網絡磁碟或連結。首次選 `y` 從固定上游補缺檔，`i` 輸入有權使用的原檔目錄，Enter 取消。先看 [第三方聲明](../../THIRD_PARTY_NOTICES.md)。檔名按清單第一欄，不轉換換行。

| 入口 | 開始 | 管理範例 |
|---|---|---|
| Windows 可攜 CLI | 解壓後雙擊 `Start.cmd` | `./keyboard.exe dictionaries check`、`./Download.ps1 import "D:\字庫 備份"` |
| Linux 可攜 CLI | `chmod +x keyboard Start.sh && ./Start.sh` | `./Start.sh check`、`./Start.sh import "/本機/字庫 備份"` |
| Ubuntu / Arch IBus | 安裝對應包後，普通帳戶執行 `fusion-setup` | `fusion-setup check`、`fusion-setup repair /本機/字庫` |

`check` 唯讀；`setup` 先檢查，只有缺檔才詢問；`import DIR` 絕不下載；壞檔需另執行 `repair`（詢問下載）或 `repair DIR`（離線），原件留在 `dictionary-backup-*`。只有自動測試等已明確同意的情況才用 `setup --yes` 或 `repair --yes`。Linux 線上用 curl，Windows 用系統 PowerShell；ZIP 內的 Download.ps1 是 [可攜入口](../../packaging/Download.ps1)，與 Windows TSF 工程包的同名入口不同。CLI 不是桌面輸入法。

可攜版保留旁邊的 `data/`，IBus 保留 `~/.local/share/keyboard-test/data/`。若有舊設定不覆寫；設定工具不讀個人歷史。鎖定寫入、同磁碟暫存、逐檔驗證並試載 `anmk` 後，首次整目錄改名；已有目錄只發布缺檔或明確修復的檔案，失敗逆序還原。此時不是整目錄原子切換；需支援硬連結。強制中止後重跑 `check`，再補檔或修復；未完成的 `.stage-*` 不會用作有效字庫。失敗時不要新增或切換輸入來源。

## IBus 套件

[Ubuntu deb](UBUNTU.md) · [Arch 建置包](../../arch/SETUP.md)。只有完整 Arch 原始碼副本才需要 `out=$(./arch/prepare.sh) && cd "$out" && makepkg`。下載的建置包已有產生好的 PKGBUILD，略過準備步驟。即使離線匯入字庫，建置時仍可能需連網取得依賴。
