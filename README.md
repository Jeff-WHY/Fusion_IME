# Fusion IME

**繁體中文** · [English](README.en.md)

在同一列候選混打倉頡三代、五代和英文，不必切換語言。試 `wirm` 找「國／国」、`zb` 用 `z` 代替一個忘記的字根，或試 `functoin` 找 `function`。

## 選擇 x86-64 測試包

`main` 是公開測試基線，**不是穩定發行版**。只想試打，請選命令列（CLI）；它不會改動系統輸入法。

登入 GitHub，開啟 [main 的建置紀錄](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml?query=branch%3Amain)，選擇成功的執行紀錄，在 **Artifacts** 下載下表的附件並完整解壓。附件保留 30 天。**Code → Download ZIP** 只有原始碼。

| 環境 | 附件 | 下一步 |
|---|---|---|
| Windows 終端機 | `keyboard-Windows-x64` | 雙擊 `Start.cmd`，見[試打指南](TESTING.md) |
| Linux 終端機 | `keyboard-Linux-x64` | 在解壓目錄執行 `chmod +x keyboard Start.sh && ./Start.sh` |
| Ubuntu 24.04 GNOME + IBus | `Fusion-Linux-x64-IBus-test` | 用內附 `.deb`，見[安裝及移除](UBUNTU.md) |
| Arch KDE Plasma 或 GNOME + IBus | 同一個 Linux IBus 附件 | 用內附 `.tar.gz` [在 Arch 建置](arch/SETUP.md)，不是 Ubuntu 套件；兩個桌面均待原生驗收 |

**首次設定**：測試包不附字庫。選 `y` 從固定上游補缺檔（七份共 15.32 MiB），或 `i` 從有權使用的同版原檔[離線匯入](DICTIONARY_INSTALLATION.md)。按 Enter 取消。設定成功後可離線輸入。IBus 每個帳戶各跑一次 `fusion-setup`，不要用 `sudo`；成功前不要切換鍵盤。

**Windows 系統輸入法**：另見 [TSF 工程分支](https://github.com/Jeff-WHY/Fusion_IME/tree/codex/windows-tsf-preview)。工程包供免註冊測試，並非可在 Win+Space 選取的正式安裝器。

## 開發及授權

- [目前進度與待驗項目](TODO.md) · [歷史驗收紀錄](docs/history/validation.md) · [回報排名案例](RANKING_FEEDBACK.md)
- [建置與模組](DEVELOPMENT.md) · [分支及交接](GIT_WORKFLOW.md) · [維護規則](AGENTS.md) · [需求](keyboard_requirements.md) · [架構提案](FUSION_ARCHITECTURE.md) · [研究](research/README.md)
- 自有程式碼採 [MIT](LICENSE)。字庫及其他依賴各有條款：[字庫來源](DICTIONARY_SOURCES.md) · [第三方聲明](THIRD_PARTY_NOTICES.md) · [授權檢查表](LICENSING.md)。
