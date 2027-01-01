# Ubuntu 24.04 · IBus d2.8

**繁體中文** · [English](UBUNTU.en.md) · [Fusion IME](README.md)

P1 測試包：在解壓目錄用 `sha256sum -c SHA256SUMS` 核對，確認後執行 `sudo apt install ./ibus-keyboard-test_amd64.deb`，再以**普通帳戶**執行 `fusion-setup`，成功後才新增輸入來源。見[離線匯入及修復](DICTIONARY_INSTALLATION.md)。日常使用仍待驗。下方另列原始碼安裝方式。

## Ubuntu 24.04 amd64 · 本機試用安裝

備妥七份固定資料和 `target/ibus-keyboard-test_amd64.deb`，在專案根目錄用普通帳戶執行下列首兩行其中一行。重建套件時先按 [D1](TODO.md#d1-隔離測試)準備標頭，再執行 `desktop/package.sh`。此腳本先準備及驗證個人目錄中的字庫，只有 dpkg 使用 sudo。

```bash
./desktop/install.sh          # D1
./desktop/install.sh memory   # D2
```

登出再登入，於「設定 → 鍵盤 → 輸入來源 → 中文（香港）」新增 **Keyboard Test (倉頡 3/5 + English)**。保留後備鍵盤。試 `wirm Space`、`zb 3`、`functoin Tab`。引擎全系統註冊，各帳戶需自己準備 `~/.local/share/keyboard-test/` 的資料。保留既有設定，不自動切換或重啟服務。

D2 在 `recent.tsv.v2`（0600）以明文保存最多 100 個確認詞和 200 組相鄰詞對，不記錄原始按鍵。只用非敏感測試文字。`hello Space Tab` 測公開預測；閒置按 `F13` 開最近詞，方向鍵移動，Enter 選取，Esc 關閉。先切換至其他鍵盤，執行 `./desktop/install.sh clear` 停用並刪除記憶；移除時先在 GNOME 刪除測試輸入來源，再執行 `./desktop/install.sh remove`（保留使用者資料）。變更後登出再登入。

**Ubuntu F13／F14：** 使用者的 GTK 測試器顯示 `Tools`（191）及 `Launch5`（192）。Linux IBus 接受原生 F13，或只在 F13 位置（evdev 183／XKB 191）接受 `Tools`。啟用記憶後，先確認一個詞，再於閒置時按 F13 開最近已確認詞語，並非按鍵歷史。F14／`Launch5` 仍未綁定。

**d2.8 回測：** 英文優先下輸入 `think I am`，在 `I` 後仍按住同一次 Shift 時按 Space，再換 `A` 重測。確認前大寫字母仍可編輯，確認後緊接一個手動空格。請在原應用回測；隔離 GTK 通過不等於應用驗收。升級前先跑 `desktop/package.sh`，用 `dpkg-deb -f target/ibus-keyboard-test_amd64.deb Version` 核對 `0.1.0~d2.8`；安裝腳本會沿用已有套件。
