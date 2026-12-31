# Windows Alpha 1 · 驗收狀態

[English](README.en.md) · [使用指南](USER_GUIDE.md) · [復原測試](RECOVERY.md) · [開發細節](ENGINEERING.md)

[Windows 筆電交接](../../WINDOWS_HANDOFF.md)

**不能日用。** 本頁對應 `codex/windows-tsf-preview`，不是 Linux checkout。下表的 Windows 證據來自 [e3b4d6d 原生測試](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52927763767)，不是實體試打。

| 範圍 | 已實作 | 自動測試 | 真實 Windows 應用 | 可日用發放 |
|---|---|---|---|---|
| TypingLab.exe | 專用 RichEdit 兩欄 | 獨立端點 | Windows 11 26300.9457 僅自有視窗；單按 Shift 仍有衝突 | 否 |
| DLL、引擎、管線 | 是 | Windows Server 2022 免註冊載入及隔離端點通過 | 未驗 | 否 |
| Shift、組字、選字、候選 | 部分 | 按鍵判斷及重播通過 | 未驗 | 否 |
| D2 | RAM、關閉、確認後預測 | Windows 公開樣本及回呼通過 | 未驗 | 否 |
| 獨立復原 | 只管暫存檔 | 隔離檔案測試通過 | 未驗系統解除 | 否 |
| 簽署、安裝、升降級 | 未開放 | 不執行註冊 | 未驗 | 否 |

應用清單：傳統記事本只設有候選測試路徑，封裝記事本、Chrome、Edge、辦公與聊天欄位均未通過。未能核實安全性就放行。沒有已驗收的桌面版本。

下一關：在另獲准的 Windows 環境重現問題，核對簽署與部署權限，另獲准後才測實際註冊、輸入、停止、獨立解除、重登入與復裝。不得用快照回復取代解除測試。
