# Ubuntu 24.04 x86-64 · GNOME + IBus

**繁體中文** · [English](UBUNTU.en.md) · [Fusion IME](../../README.md)

## 從測試包安裝

從 [GitHub Releases](https://github.com/Jeff-WHY/Fusion_IME/releases/tag/v0.1.0-p1) 直接下載 [ibus-keyboard-test_amd64.deb](https://github.com/Jeff-WHY/Fusion_IME/releases/download/v0.1.0-p1/ibus-keyboard-test_amd64.deb)，不必解壓或編譯。保留原有鍵盤。在下載目錄逐行執行，任何一步失敗就停止。

```bash
echo 'df7f534a4d82437fe582ec63678a64460d6609d0a1fc7d484aebb194e65df1ae  ibus-keyboard-test_amd64.deb' | sha256sum -c -
dpkg-deb -f ./ibus-keyboard-test_amd64.deb Version Architecture
```

應顯示 `OK`、版本 `0.1.0~d2.8+p1` 和架構 `amd64`。Linux IBus ZIP 內的 `.deb` 與直接下載的檔案相同。以下只有第一行需要管理員權限；其餘兩行由每位使用者以普通帳戶執行，**不要加 sudo**。

```bash
sudo apt install ./ibus-keyboard-test_amd64.deb
fusion-setup
fusion-setup check
```

選 `y` 下載缺檔或 `i` 離線匯入，見[字庫設定及修復](DICTIONARY_INSTALLATION.md)。確認七檔就緒後登出再登入，在「設定 → 鍵盤 → 輸入來源 → 中文（香港）」新增 **Keyboard Test (倉頡 3/5 + English)**。用空白欄位試 `wirm Space`、`zb 3`、`functoin Tab`。

## 移除

先切回原鍵盤，從 GNOME 輸入來源移除 Keyboard Test，再執行 `sudo apt remove ibus-keyboard-test`。此操作保留 `~/.local/share/keyboard-test/` 中的設定、字庫和已啟用的記憶資料。

## 原始碼試用與記憶模式（選用）

已安裝上述測試包的使用者無須再跑以下腳本。完整副本須先備妥 `data/` 七檔、Rust 依賴和 IBus 開發標頭（[D1 環境紀錄](../history/validation.md#d1-隔離測試)）。先用 `desktop/package.sh` 重建，再選一種安裝方式：

```bash
./desktop/install.sh          # D1，不啟用記憶
./desktop/install.sh memory   # D2，啟用本機記憶
```

D2 在 `recent.tsv.v2`（0600）以明文保存最多 100 個確認詞和 200 組相鄰詞對，不記錄原始按鍵。只用非敏感測試文字。`hello Space Tab` 測公開預測；閒置按 `F13` 開最近詞，方向鍵移動，Enter 選取，Esc 關閉。先切換至其他鍵盤，執行 `./desktop/install.sh clear` 停用並刪除記憶；移除時先在 GNOME 刪除測試輸入來源，再執行 `./desktop/install.sh remove`（保留使用者資料）。變更後登出再登入。

**Ubuntu F13／F14：** 使用者的 GTK 測試器顯示 `Tools`（191）及 `Launch5`（192）。Linux IBus 接受原生 F13，或只在 F13 位置（evdev 183／XKB 191）接受 `Tools`。啟用記憶後，先確認一個詞，再於閒置時按 F13 開最近已確認詞語，並非按鍵歷史。F14／`Launch5` 仍未綁定。

**d2.8 回測：** 英文優先下輸入 `think I am`，在 `I` 後仍按住同一次 Shift 時按 Space，再換 `A` 重測。確認前大寫字母仍可編輯，確認後緊接一個手動空格。請在原應用回測；隔離 GTK 通過不等於應用驗收。
