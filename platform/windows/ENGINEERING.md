# Alpha 1 · 工程驗收紀錄

[English](ENGINEERING.en.md) · [復原指南](RECOVERY.md) · 2026-12-30。原型基線 `4017687`，D2 核心 `eb05237`。[舊原生紀錄](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52610335383)不包含本輪變更。Windows 自動化證據見驗收矩陣，桌面及發放仍待驗。

目前基線 `e3b4d6d`，`shift-v2` 與八種政策。最新結果見[Windows 筆電交接](../../WINDOWS_HANDOFF.md)，以下保留歷史紀錄。

[Microsoft IME 要求](https://learn.microsoft.com/en-us/windows/apps/develop/input/input-method-editors)列出數位簽署等限制。尚無簽章及已核實的普通權限部署路徑。停用所有註冊寫入。復原僅針對 Alpha 1 檔案暫存，不會移除任何已註冊輸入法。新 CLSID 與管線命名空間不同於預覽版；尚未配置正式語言設定檔。只允許傳統記事本和明確安全輸入範圍，沒有開放瀏覽器。程序路徑核對不等同可信簽署。正式雙端驗證尚缺。

## 證據（所有 S 項均待 Windows 互動驗收）

| ID | 本輪證據或阻塞 |
|---|---|
| S01、S02、S03 | 暫存、重複、故障步驟僅 C++ 記憶體模型；未驗註冊或原預設 |
| S04、S05 | Linux 子進程終止、失焦重播；掛起、真宿主崩潰待測 |
| S06、S07、S08 | 檔案移除、重複、中斷重試模型；非系統解除 |
| S09、S10、S11、S12 | 模型拒絕跨版、舊工具，先解除後換版，保留 Stable 哨兵；無就地升降級 |
| S13、S14 | 模型涵蓋目錄消失、鎖檔及記錄損壞；原生暫存測試已通過 |
| S15、S16、S17 | 缺重登入、私人記憶、帳戶隔離驗收 |

早期 Linux：核心 44 項、完整 55 項、適配 Rust 2 項、重播 10 項、G++ 三組通過。release 固定樣本一萬鍵 P50/P95/P99/最大 0.185/0.293/0.322/0.569 ms，超過 50 ms 為 0；非 Windows 延遲。實體 Shift、鍵序、跨應用、冷啟動、重啟、CPU、記憶體、1/5/10 宿主未驗。需在批准 VM 比對前後鍵盤、預設、登錄、檔案、程序、排程及無關哨兵；快照回復不算解除通過。

```bash
cargo test --locked --offline && cargo build --release --locked --offline
python3 tests/replay.py --public --bench --idle
for x in lifecycle keys vectors; do g++ -std=c++17 -Wall -Wextra -Werror tests/$x.cpp -o target/$x && target/$x protocol/vectors.txt || exit 1; done
```

從本目錄執行，`--public` 需根 `data/` 七份公開資料。原生 CI 已獲准，僅限免註冊；`tests/native.cmd`、`tests/pipe.cmd`、`packaging/package.ps1` 僅工程檢查。`tests/lifecycle.py` 在空白測試資料夾用測試專用編譯版本，不改系統。真實清理、損壞記錄、檔案競態及資料保留仍需審查。

D2：已實作選用的 prepare_edit／confirm_edit／abort_edit 及純 RAM 記憶，舊呼叫端維持即時模式。Shift 前的 Linux 回歸：48 離線、59 完整、11 重播。預測使用獨立確認後回覆及租約內版本選取。`--memory-off` 可關閉；持久化及實體桌面仍未驗收。

[驗收矩陣](README.md)。主包的 `recovery.exe verify` 只讀取同目錄引擎和 DLL，先比對內嵌摘要，再用 Windows Authenticode 快取離線檢查。結束碼 10 表示缺檔或不相符、11 表示不受信任；0 也不代表發行者已核准或已註冊。依 [Microsoft IME 要求](https://learn.microsoft.com/en-us/windows/apps/develop/input/input-method-editors)，未簽署包不得當成一般可安裝輸入法。

## 2026-12-31 · 乾淨 Windows 11 虛擬機

`d518b97` 在 Windows 11 家用版 26300.9457 的免註冊測試：`service.dll` 可直接載入，復原預覽回傳 0，未簽署檢查回傳 11。`engine.exe` 則在握手前退出 `0xC0000135`，缺少 `MSVCP140.dll`、`VCRUNTIME140.dll`、`VCRUNTIME140_1.dll`。打包改用 Rust `+crt-static` 配合 MSVC `/MT`，解壓後檢查每個 PE 的匯入表。此測試不代表能以 Win+Space 選用鍵盤。

`433f13e` 已在同一部無 VC++ 套件的 VM 驗證引擎、獨立檔案復原及重複引擎拒絕。`fa840d7` 在自有 RichEdit 實驗視窗，以 QEMU 虛擬鍵盤經真實 TSF edit session 驗證 `ab` 候選、Space、Esc、`wirm 2`、英文 Tab／Enter 及 `hello Space Tab`。停留超過 30 秒會遺失選字，本輪改為等失焦或斷線，保留未確認交易 250 ms 限制。實驗程式只處理自己的兩個公開欄位，使用同源編譯的編輯邏輯、獨立端點，不是已註冊的系統 DLL。
