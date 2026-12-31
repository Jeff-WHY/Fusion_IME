# CLI 測試指南：倉頡＋英文

**繁體中文** · [English](TESTING.en.md) · [專案首頁](https://github.com/Jeff-WHY/Fusion_IME/tree/codex/testing-b2)

這是終端機內的離線原型，不會取代系統輸入法。只想試用？完成第 1 步，然後把自己的例子打在 `輸入>` 後面。只用可公開的測試文字，勿輸入密碼或私人內容。

測試包有期限，找不到時用第 2 節。CLI 不測桌面預測或 R7 欄位上下文。

## 1. 下載已編譯 ZIP（不用安裝 Rust）

登入 GitHub，開啟 [B2.1 工作流程](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml?query=branch%3Acodex%2Ftesting-b2)，選擇 `codex/testing-b2` 上**成功**的紀錄，在下方 **Artifacts** 下載 `keyboard-Windows-x64` 或 `keyboard-Linux-x64`。測試包最多保留 30 天。**Code → Download ZIP** 只有原始碼，不是執行檔。

### Windows x64

1. 把 ZIP **全部解壓**到可寫入的資料夾。保留 `policy.conf`、`Download.ps1`、`research/sources.tsv` 和 `keyboard.exe` 的相對位置。
2. 雙擊 `Start.cmd`。Windows PowerShell 5.1 會下載缺少的公開檔案（約 16 MB）並核對七份 SHA-256 摘要。等到出現 `輸入>`。也可以在該目錄開啟 PowerShell，依次輸入 `./Download.ps1` 和 `./keyboard.exe`。
3. 日後直接雙擊 `keyboard.exe` 離線啟動。免安裝、免管理員權限，不需 Aspell、Python 或切換鍵盤。Windows 使用內建英文糾錯。若電腦政策禁止腳本，請勿修改系統政策，可在獲准的環境準備相同的 `data` 資料夾再複製到執行檔旁。測試版未簽署，只執行可信的版本。

### Linux x64

解壓後在該目錄執行下方 Bash 下載區塊，再執行 `chmod +x keyboard` 和 `./keyboard`。下載亦可用 `pwsh -File ./Download.ps1`。Linux 可搭配已安裝的 GNU Aspell 和 en_US；`KEYBOARD_NO_ASPELL=1 ./keyboard` 可選用與 Windows 相同的後備糾錯。

## 2. 自行從原始碼建置（選用）

Linux 使用 Bash、Git、curl、Rust 1.100 含 Cargo 及連結器。Windows 使用 PowerShell、x64 MSVC Rust 工具鏈及 C++ 建置工具。首次需連網取得依賴，小樣本測試不需字庫。

```bash
git clone --branch codex/testing-b2 --single-branch https://github.com/Jeff-WHY/Fusion_IME.git keyboard-b2
cd keyboard-b2
cargo fetch --locked
cargo test --locked --offline
cargo build --release --locked --offline
```

**Windows 原始碼版：**執行 `./Download.ps1`，再執行 `./target/release/keyboard.exe interactive --data data --config policy.conf`。

**Linux Bash 下載**（適用原始碼及解壓後的 ZIP）：

```bash
(
  set -eu
  mkdir -p data
  while IFS=$'\t' read -r name sha url; do
    if [[ ! -f "data/$name" ]]; then
      curl -fLsS --retry 2 "$url" -o "data/$name.part"
      mv "data/$name.part" "data/$name"
    fi
  done < research/sources.tsv
)
```

Linux 原始碼版執行 `./target/release/keyboard interactive --data data --config policy.conf`。兩平台的 CLI 均以 Rust SHA-256 按[清單](research/sources.tsv)驗證所用檔案。若摘要不符，移走出錯檔案再重新下載，不要修改預期摘要。缺英文詞表仍可查中文；內建糾錯支援短詞及長詞，排名可能與 Aspell 不同。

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

`:n` 下一頁、`:p` 上一頁、`:e` 開關後續查詢解說、`:q` 離開。`:convert` 切換繁轉簡，`:ban` 切換禁簡（未知字保留）。重開程式會重新讀取 [policy.conf](policy.conf)。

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

ZIP 使用者請附上下載頁的執行編號、系統及測試輸入，無須 Git。以下只適用原始碼版 Bash；先用 `:q` 回到 Bash。第一行可把 `wirm` 換成出問題的碼；第二行是選用的全量驗證（最新數量見 TODO）。

```bash
./target/release/keyboard query wirm --data data --config policy.conf --explain
D=data cargo test --release --locked --offline -- --include-ignored
git rev-parse --short HEAD
```

請把以下資料交給維護者：作業系統、最後一行的版本號、是否改過設定、可公開的輸入碼或 `:keys` 序列、預期文字、實際前五項及目標所在頁。若使用 Aspell，附上 `aspell --version` 和 `aspell dump dicts` 的結果。不要提交字庫、私人歷史或整份終端機紀錄。
