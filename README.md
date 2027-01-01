# Fusion IME

**繁體中文** · [English](README.en.md)

離線混打倉頡三代、五代與英文。試 `wirm` 找「國／国」，或用小寫 `z` 代替一個未知字根，輸入 `zb` 找「明」。

**P1 x86-64 測試包**：開啟成功的[建置紀錄](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml)，下載 `Fusion-Linux-x64-IBus-test`（Ubuntu deb 和 Arch 原始碼包），或 `keyboard-Linux-x64`／`keyboard-Windows-x64` 試用終端機版。[字庫及設定](DICTIONARY_INSTALLATION.md) · [自有程式 MIT](LICENSE) · [第三方聲明](THIRD_PARTY_NOTICES.md)。不附字庫，Arch KDE 和 GNOME 均待原生驗收。

**試用**：[命令列](TESTING.md)不會改變系統輸入法。Ubuntu 請看[安裝與移除](UBUNTU.md)。Windows 請看 [TSF 工程分支](https://github.com/Jeff-WHY/Fusion_IME/tree/codex/windows-tsf-preview)。兩端均未完成日常桌面驗收。

**開發**：[Git 分工與跨機交接](GIT_WORKFLOW.md) · [接手順序](AGENTS.md) · [進度](TODO.md) · [需求](keyboard_requirements.md) · [模組邊界](DEVELOPMENT.md) · [架構提案](FUSION_ARCHITECTURE.md) · [研究與授權](research/README.md)

`codex/core` 是共用核心，不是安裝分支。預設在中文確認後以 `Shift+1`–`Shift+5` 選有效預測，英文後保留符號；兩者均可用 `Tab` 選第一項。R7 只插入新片段，不改寫詞幹。
