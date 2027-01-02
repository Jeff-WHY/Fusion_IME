# Fusion IME 文件導覽

**繁體中文** · [English](GUIDE.en.md) · [首頁](README.md) · [GitHub Releases](https://github.com/Jeff-WHY/Fusion_IME/releases)

## 安裝、試打與回饋

| 我想…… | 請看 |
|---|---|
| 選對下載檔、不改系統鍵盤就試打 | [下載對照表](README.md) · [Windows／Linux CLI 指令與例子](docs/install/TESTING.md) |
| 安裝或移除 Linux 桌面輸入法 | [Ubuntu GNOME](docs/install/UBUNTU.md) · [Arch KDE Plasma／GNOME](arch/SETUP.md) |
| 下載、檢查、離線匯入或修復七份字庫 | [P1 字庫設定](docs/install/DICTIONARY_INSTALLATION.md) |
| 回報候選順序或輸入問題 | [排名回饋與重現案例](docs/feedback/RANKING_FEEDBACK.md)；只用可公開的例子，不附私人輸入紀錄 |
| 確認版本進度及哪些環境仍待驗收 | [目前進度](docs/development/TODO.md) · [Windows TSF 工程指南](https://github.com/Jeff-WHY/Fusion_IME/blob/codex/windows-tsf-preview/platform/windows/USER_GUIDE.md) |

### 備用下載

若 [Releases](https://github.com/Jeff-WHY/Fusion_IME/releases) 還沒有需要的版本，登入 GitHub，開啟 [main 建置紀錄](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml?query=branch%3Amain)，選最近一次成功的建置。在 **Artifacts** 選 `Fusion-Linux-x64-IBus-test`（內含 Ubuntu `.deb` 和 Arch 建置包），或 `keyboard-Linux-x64`／`keyboard-Windows-x64`（終端機試打）。這些是保留 30 天的測試附件，不是 Releases 的 **Assets**。

## 授權與來源

[自有程式 MIT](LICENSE) · [第三方聲明與署名](THIRD_PARTY_NOTICES.md) · [七份字庫來源](DICTIONARY_SOURCES.md) · [授權與發行檢查表](LICENSING.md) · [授權全文](LICENSES/)

## 開發與維護

- [需求與驗收條件](docs/development/keyboard_requirements.md) 定義行為；[開發與模組](docs/development/DEVELOPMENT.md) 說明建置、測試與模組邊界；[架構提案](docs/development/FUSION_ARCHITECTURE.md) 不代表已實作。
- [Git 分工及跨機交接](docs/development/GIT_WORKFLOW.md) · [工作區維護規則](AGENTS.md)
- [公開資料研究](research/README.md) · [部署評估](research/runtime.md)

## 歷史資料（不作安裝指引）

[歷次驗收](docs/history/validation.md) · [字庫設計原案](docs/history/dictionary-design.md) · [停用的 Rime 方案](docs/history/rime_cangjie_en_guide.md)
