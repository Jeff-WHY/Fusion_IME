# Fusion IME

**繁體中文** · [English](README.en.md) · [文件導覽](GUIDE.md)

倉頡三代、五代和英文共用一列候選，不必切換語言。試 `wirm` 找「國／国」、`zb` 找「明」，或輸入 `functoin` 找 `function`。

## [下載 Ubuntu 24.04 安裝包（.deb）](https://github.com/Jeff-WHY/Fusion_IME/releases/download/v0.1.0-p1/ibus-keyboard-test_amd64.deb)

**首選：Ubuntu 24.04 LTS · x86-64 · GNOME + IBus。** P1 是預發行版，可直接安裝 `.deb`，不必解壓或編譯。[核對、安裝及啟用指南](docs/install/UBUNTU.md) · [所有 GitHub Releases](https://github.com/Jeff-WHY/Fusion_IME/releases)

核對檔案後，在下載目錄逐行執行。只有安裝套件需要 `sudo`。

```bash
sudo apt install ./ibus-keyboard-test_amd64.deb
fusion-setup
fusion-setup check
```

確認七份字庫就緒後，登出再登入。在「**設定 → 鍵盤 → 輸入來源 → 中文（香港）**」新增 **Keyboard Test (倉頡 3/5 + English)**。保留原有鍵盤。

## 其他 x86-64 下載

直接點選下表的 ZIP，或到 [P1 發行頁](https://github.com/Jeff-WHY/Fusion_IME/releases/tag/v0.1.0-p1) 展開 **Assets**。下載後請完整解壓；**Source code** 不是安裝包。

| 用途 | 直接下載 | 解壓後第一步 |
|---|---|---|
| Arch KDE Plasma／GNOME + IBus | [Linux IBus ZIP](https://github.com/Jeff-WHY/Fusion_IME/releases/download/v0.1.0-p1/Fusion-Linux-x64-IBus-test.zip) | 依 [Arch 指南](arch/SETUP.md) 用 `.tar.gz` 建置，不用 Ubuntu 的 `.deb`。兩個桌面均待原生驗收。 |
| Linux 終端機試打 | [Linux CLI ZIP](https://github.com/Jeff-WHY/Fusion_IME/releases/download/v0.1.0-p1/keyboard-Linux-x64.zip) | 執行 `chmod +x keyboard Start.sh && ./Start.sh` |
| Windows 終端機試打 | [Windows CLI ZIP](https://github.com/Jeff-WHY/Fusion_IME/releases/download/v0.1.0-p1/keyboard-Windows-x64.zip) | 雙擊 `Start.cmd`；不是 Windows 系統輸入法安裝器。 |

**只想試打？** 選終端機版（CLI），它不會更改系統輸入法。[試打範例](docs/install/TESTING.md) · [Windows TSF 工程版](https://github.com/Jeff-WHY/Fusion_IME/tree/codex/windows-tsf-preview)

**首次設定**：CLI 啟動時會提示；IBus 安裝後每個帳戶各執行一次 `fusion-setup`，不要加 `sudo`。按 `y` 從固定上游補缺檔（七份共 15.32 MiB）、`i` [離線匯入](docs/install/DICTIONARY_INSTALLATION.md)，或 Enter 取消。成功後才切換輸入法，日後可離線使用。

## 授權及署名

[MIT](LICENSE) 僅涵蓋 Fusion 有權授權的自有程式碼。字庫不隨包附送，字庫與依賴各有條款；列出作者不代表他們推薦或認可 Fusion IME。

[第三方聲明](THIRD_PARTY_NOTICES.md) · [字庫來源](DICTIONARY_SOURCES.md) · [授權說明](LICENSING.md) · [回報問題](docs/feedback/RANKING_FEEDBACK.md)
