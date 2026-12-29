# Windows x64 TSF · W2 工程原型

**繁體中文** · [English](README.en.md) · [隔離桌面驗收指南](USER_GUIDE.md)

2026-12-30。已推送獨立測試分支 `codex/windows-tsf-preview`，基線 `fb77f8e1375bec0dbff529f3033e42d9aaf30ac4`。`632bc6d` 的 [Windows x64 原生檢查](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52609725406)已通過 DLL 免註冊載入、隔離具名管線、解壓後公開字庫引擎及註冊工具預覽。已下載並核實十個檔案。尚無實體桌面驗收或日用包。

## 實作及限制

- `engine` 直接使用根 `keyboard`。`tsf-pipe` 在 MSVC 連結 `server.cpp`，手動 `engine.exe --public data --pipe`。一次一個本機訊息管線實例和一個活動連線，登入 SID 限定存取、拒遠端、首實例保護，雙方比對程序路徑、登入 SID、工作階段和完整性。非簽章驗證，不能防止同帳戶替換未保護的檔案；限可信 VM。`ci-pipe` 使用另一端點，只接受相鄰 `pipe_test.exe`，放寬執行器工作階段和完整性門檻，不可打包。
- `protocol` 採 4 位元組小端序長度、1–65536 位元組 UTF-8、最多 32 個 Tab 分隔欄位。Hello/Ready → Focus → Key/Frame → Applied/Aborted。世代、租約、序號、設定版及編輯 ID 關聯；每頁五項。單一引擎執行緒持有 Session。斷線清空組字；首次訊息 2 秒、未確認 250 ms、閒置 30 秒。DLL 每鍵 50 ms 總預算，非阻塞模式輪詢，不在編輯鎖內等待 IPC。這不是宿主硬時限，Win32／COM 呼叫和核心計算本身尚未量測。
- `tsf` 僅允許傳統系統記事本、普通完整性、明確 `IS_DEFAULT`、空選區、同步可寫環境。缺輸入範圍資訊也放行；現代封裝記事本可能完全不工作。使用兩次同步編輯工作階段（edit session），讀取資格再請求寫入，重驗原文件、焦點、游標及自有範圍。未知寫入結果不重送；失焦嘗試結束原組字，可能保留原碼。候選為不取焦點的單行視窗，未驗 DPI、UI-less、定位、重入、鍵序及失敗回復。私人記憶停用；ACK 不能回滾已發生的核心回呼。

## 重跑與關卡

於 `platform/windows` 執行：

```bash
cargo test --locked --offline
cargo build --release --locked --offline
python3 tests/replay.py --public --bench --idle
for x in keys vectors; do g++ -std=c++17 -Wall -Wextra -Werror tests/$x.cpp -o target/$x && target/$x protocol/vectors.txt || exit 1; done
```

`--public` 需要根 `data/` 的七份指定公開檔。Linux 僅測 Rust 封包、回呼與斷線、按鍵判斷、UTF-16 及合成雙進程重播。先前 A/B 審查限 W0/W1，未涵蓋本輪原生實作。

Windows x64 Native Tools 命令提示字元，Rust 1.100.0、MSVC、SDK、Python，首次取鎖檔依賴需連網：

```bat
cargo test --locked
tests\native.cmd
tests\pipe.cmd
pwsh -File packaging\package.ps1
```

原生流程只直接載入 DLL、用隔離端點測管線、解壓重驗 SHA-256、引擎和 `profile.exe` 無參數預覽，不註冊、不切換。只從乾淨目錄產出標明未驗收的工程包。實際註冊、停用、解除、還原與兩個應用的實體按鍵另需獲准 VM。失敗或不可判斷不得發放日用 ZIP。

### 2026-12-30 · 本機實測

獨立 `fb77f8e` 副本：Rust 2/2、G++ 按鍵及 UTF-16／封包測試、雙進程重播 9/9（包括 61 秒閒置）通過。以 Linux 執行檔另驗工程包測試腳本中的公開字庫 `ab`、Esc、Tab、Enter 斷言。並未在 Linux 執行 Windows DLL、具名管線、登錄或 PowerShell 打包；不可把這些數據當成實機結果。正式宿主管線、未完成寫入和回復仍屬阻塞項。
