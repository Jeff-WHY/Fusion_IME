# P1 測試指南：倉頡＋英文

**繁體中文** · [English](TESTING.en.md)

這是終端機內的離線原型，不會取代系統輸入法。只想試用？完成第 1 步，然後把自己的例子打在 `輸入>` 後面。只用可公開的測試文字，勿輸入密碼或私人內容。

## 1. P1 x86-64 ZIP

在 [GitHub Releases](https://github.com/Jeff-WHY/Fusion_IME/releases) 展開 **Assets**，選 `keyboard-Linux-x64.zip` 或 `keyboard-Windows-x64.zip`，不要選 **Source code**。

完整解壓至可信且可寫的本機目錄。Windows 雙擊 `Start.cmd`；Linux 執行 `chmod +x keyboard Start.sh && ./Start.sh`。先讀`THIRD_PARTY_NOTICES.md`，輸入 `y` 只下載缺檔（最多 15.32 MiB），`i` 後輸入目錄純離線匯入，Enter 取消。執行 `./keyboard dictionaries check`（Windows 用 `./keyboard.exe`）核對；把 `check` 換成 `import DIR` 可匯入，損壞時另用 `repair [DIR]` 修復並備份。無需 Rust 或 Linux PowerShell。這是 CLI 測試包，不是桌面安裝程式。

## 2. 自行從原始碼建置（選用）

Linux 使用 Bash、Git、curl、Rust 1.100 含 Cargo 及連結器。Windows 使用 PowerShell、x64 MSVC Rust 工具鏈及 C++ 建置工具。首次需連網取得依賴，小樣本測試不需字庫。

```bash
# P1 source directory
cargo fetch --locked
cargo test --locked --offline
cargo build --release --locked --offline
```

在含 P1 的原始碼目錄執行 `packaging/linux.sh` 建立 Linux ZIP。

## 3. 試打

以下每次輸入一個例子，按 Enter 查詢。這裡的 Enter 只送出命令，不會把候選寫進其他應用程式。

| 輸入 | 預設設定下要觀察的結果 |
|---|---|
| `mwyl`、`mwsl` | 三代、五代均找到「面」 |
| `wirm`、`wmgi` | 前者有「國、国」；後者首選「国」，不反補「國」 |
| `zb`、`bkzzf` | `z` 代表一個未知字根；首五可見 `= 明 日月 (AB)`、`= 鷄 月大竹日火 (BKHAF)` |
| `abmk`、`anmk` | 新版 `abmk` 首選明天；`anmk` 首選𨳨，第二項明天（舊 B2.1 首選明天） |
| `abmkgi` | 可選「明天去」及「明天」；超過五碼不列倉頡單字 |
| `neccessay`、`neccessary`、`funciotnal` | 前兩個首選 `necessary`，第三個 `functional` |

`:n` 下一頁、`:p` 上一頁、`:e` 開關後續查詢解說、`:q` 離開。`:convert` 切換繁轉簡，`:ban` 切換禁簡（未知字保留）。重開程式會重新讀取 `policy.conf`。

新版 CLI 輸入 `:help` 看說明。忘碼用小寫 `z`；大寫 `Z` 限英文。輸入 `1`–`5` 選當頁格位，不是總排名。`:shift` 或設定改動後請看更新的頁面。`:keys` 的鍵名區分大小寫（`Down` 而非 `down`）；含無效鍵的整行不執行。`printf` 等未收錄的識別字請用 `Enter` 保留原文。

## 4. 模擬按鍵（選用）

在 `輸入>` 逐行貼上，**輸入文字 `Tab` 等名稱，不是按實體 Tab**。`Esc` 先清除上一筆組字。若看到 `commit: ""`，代表沒有輸出，可略過。`commit` 是模擬上屏文字，`learn` 只代表可學習事件，不寫入歷史。

```text
:keys Esc abmk Tab gi Space
:keys Esc hello Tab world Space
:keys Esc functoin Tab
:keys Esc functoin Enter
:keys Esc zb Down Down Tab
```

依次應得到「明天去」、`hello world `、`function `、原文 `functoin`、「明」。前兩行各有兩次提交；確認英文會附一個空格。

## 5. 回報問題

ZIP 使用者請附上發行標籤或建置編號、系統及測試輸入，無須 Git。以下只適用原始碼版 Bash；先用 `:q` 回到 Bash。第一行可把 `wirm` 換成出問題的碼；第二行是選用的全量驗證（最新數量見 TODO）。

```bash
./target/release/keyboard query wirm --data data --config policy.conf --explain
D=data cargo test --release --locked --offline -- --include-ignored
git rev-parse --short HEAD
```

請把以下資料交給維護者：作業系統、最後一行的版本號、是否改過設定、可公開的輸入碼或 `:keys` 序列、預期文字、實際前五項及目標所在頁。若使用 Aspell，附上 `aspell --version` 和 `aspell dump dicts` 的結果。不要提交字庫、私人歷史或整份終端機紀錄。

## 僅 Ubuntu 桌面版（非 CLI）

要試預測請用 `./desktop/install.sh memory`（預覽空格用 `memory deferred`）。安裝版啟動時讀 **`~/.local/share/keyboard-test/policy.conf`**，不是專案副本。舊設定不用改；缺鍵可新增，已有則直接改值，不接受錯誤值或重複鍵。移除三行即恢復預設，登出再登入生效。降回 d2.5 前亦需移除三行，舊解析器不認識它們。`all_languages` 讓英文後也可用數字快捷鍵；`none` 只關數字預測鍵；`false` 只關預測 Tab。Verified 可試 `ab Space Shift+1` → 明天、`mlwkydhml Space Shift+1` → 更新firmware␠、`hello Space Shift+1` → hello!␠（相容美式客戶端）、`hello Space Tab` → hello world␠。若學習已調整次序，按畫面實際格位。

```ini
prediction.shortcut_scope=chinese_only
prediction.shortcut=shift
prediction.tab=true
```
