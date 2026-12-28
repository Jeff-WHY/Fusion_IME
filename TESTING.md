# B2 測試指南：倉頡＋英文

**繁體中文** · [English](TESTING.en.md) · [專案首頁](README.md)

這是終端機內的離線原型，不會取代系統輸入法。只想試用？完成第 1–3 步，然後把自己的例子打在 `輸入>` 後面。只用可公開的測試文字，勿輸入密碼或私人內容。

## 1. 取得測試分支

以 Ubuntu 24.04 的 Bash 為例。需要 Git、curl、`sha256sum`、Rust 1.100 及 Cargo、系統連結器（如 `cc`）。要重現英文糾錯，另需 GNU Aspell 和美式英文字典（Ubuntu 套件 `aspell`、`aspell-en`）。無需 Rime、IBus 設定或 Python。

```bash
git clone --branch codex/testing-b2 --single-branch https://github.com/Jeff-WHY/keyboard_Engine.git keyboard-b2
cd keyboard-b2
rustc --version
cargo test --locked --offline
```

預期 14 項通過、7 項全量測試略過。以下指令都在 `keyboard-b2` 內執行。若已有這個測試分支的獨立副本，可略過複製步驟。

## 2. 首次下載七份公開字庫

Git 不包含完整字庫。把以下整段貼進 Bash，依[固定清單](research/sources.tsv)下載約 16 MB，並驗證 SHA-256 摘要。只在首次準備時需要網絡。已有檔案只核對，不覆寫。

```bash
(
  set -euo pipefail
  mkdir -p data
  while IFS=$'\t' read -r name sha url; do
    if [[ ! -f "data/$name" ]]; then
      curl -fLsS --retry 2 "$url" -o "data/$name.part"
      printf '%s  %s\n' "$sha" "data/$name.part" | sha256sum -c -
      mv "data/$name.part" "data/$name"
    else
      printf '%s  %s\n' "$sha" "data/$name" | sha256sum -c -
    fi
  done < research/sources.tsv
)
```

確認七項均為 `OK` 才繼續。遇到下載錯誤可重跑；若摘要不符，先把出錯檔案移出 `data/` 備份再重跑，不要修改清單。缺英文詞頻檔時只查中文；缺 Aspell 時英文糾錯有限，排名可能不同。

## 3. 啟動並試打

```bash
cargo build --release --locked --offline
./target/release/keyboard interactive --data data --config policy.conf
```

以下每次輸入一個例子，按 Enter 查詢。這裡的 Enter 只送出命令，不會把候選寫進其他應用程式。

| 輸入 | 預設設定下要觀察的結果 |
|---|---|
| `mwyl`、`mwsl` | 三代、五代均找到「面」 |
| `wirm`、`wmgi` | 前者有「國、国」；後者首選「国」，不反補「國」 |
| `zb`、`bkzzf` | `z` 代表一個未知字根；首五可見 `= 明 日月 (AB)`、`= 鷄 月大竹日火 (BKHAF)` |
| `abmk`、`anmk` | 首選「明天」，後者仍保留「𨳨」 |
| `abmkgi` | 可選「明天去」及「明天」；超過五碼不列倉頡單字 |
| `neccessay`、`neccessary`、`funciotnal` | 前兩個首選 `necessary`，第三個 `functional` |

`:n` 下一頁、`:p` 上一頁、`:e` 開關後續查詢解說、`:q` 離開。`:convert` 切換繁轉簡，`:ban` 切換禁簡（未知字保留）。重開程式會重新讀取 [policy.conf](policy.conf)。

## 4. 模擬按鍵（選用）

在 `輸入>` 逐行貼上，**輸入文字 `Tab` 等名稱，不是按實體 Tab**。`Esc` 先清除上一筆組字。若看到 `commit: ""`，代表沒有輸出，可略過。`commit` 是模擬上屏文字，`learn` 只代表可學習事件，不寫入歷史。

```text
:keys Esc anmk Tab gi Space
:keys Esc hello Tab world Space
:keys Esc functoin Tab
:keys Esc functoin Enter
:keys Esc zb Down Down Tab
```

依次應得到「明天去」、`hello world `、`function `、原文 `functoin`、「明」。前兩行各有兩次提交；確認英文會附一個空格。

## 5. 回報問題

先用 `:q` 回到 Bash。第一行可把 `wirm` 換成出問題的碼；第二行是選用的全量驗證（本機基線共 21 項）。

```bash
./target/release/keyboard query wirm --data data --config policy.conf --explain
D=data cargo test --release --locked --offline -- --include-ignored
git rev-parse --short HEAD
```

請把以下資料交給維護者：作業系統、最後一行的版本號、是否改過設定、可公開的輸入碼或 `:keys` 序列、預期文字、實際前五項及目標所在頁。若是英文問題，附上 `aspell --version` 和 `aspell dump dicts` 的結果。不要提交字庫、私人歷史或整份終端機紀錄。
