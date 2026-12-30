# Alpha 1 · 工程驗收紀錄

[English](README.en.md) · [復原指南](USER_GUIDE.md) · 2026-12-30。基線 `4017687`，核心 `fb77f8e`。[舊原生紀錄](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52610335383)不包含本輪變更。Alpha 1 沒有通過 Windows 建置、桌面或發放關卡。

[Microsoft IME 要求](https://learn.microsoft.com/en-us/windows/apps/develop/input/input-method-editors)列出數位簽署等限制。尚無簽章及已核實的普通權限部署路徑。停用所有註冊寫入。復原僅針對 Alpha 1 檔案暫存，不會移除任何已註冊輸入法。新 CLSID 與管線命名空間不同於預覽版；尚未配置正式語言設定檔。只允許傳統記事本和明確安全輸入範圍，沒有開放瀏覽器。程序路徑核對不等同可信簽署。正式雙端驗證尚缺。

## 證據（所有 S 項均待 Windows 互動驗收）

| ID | 本輪證據或阻塞 |
|---|---|
| S01、S02、S03 | 暫存、重複、故障步驟僅 C++ 記憶體模型；未驗註冊或原預設 |
| S04、S05 | Linux 子進程終止、失焦重播；掛起、真宿主崩潰待測 |
| S06、S07、S08 | 檔案移除、重複、中斷重試模型；非系統解除 |
| S09、S10、S11、S12 | 模型拒絕跨版、舊工具，先解除後換版，保留 Stable 哨兵；無就地升降級 |
| S13、S14 | 模型涵蓋目錄消失、鎖檔及記錄損壞；原生暫存測試待跑 |
| S15、S16、S17 | 缺重登入、私人記憶、帳戶隔離驗收 |

Linux：核心 44 項、完整 55 項、適配 Rust 2 項、重播 10 項、G++ 三組通過。release 固定樣本一萬鍵 P50/P95/P99/最大 0.185/0.293/0.322/0.569 ms，超過 50 ms 為 0；非 Windows 延遲。實體 Shift、鍵序、跨應用、冷啟動、重啟、CPU、記憶體、1/5/10 宿主未驗。需在批准 VM 比對前後鍵盤、預設、登錄、檔案、程序、排程及無關哨兵；快照回復不算解除通過。

```bash
cargo test --locked --offline && cargo build --release --locked --offline
python3 tests/replay.py --public --bench --idle
for x in lifecycle keys vectors; do g++ -std=c++17 -Wall -Wextra -Werror tests/$x.cpp -o target/$x && target/$x protocol/vectors.txt || exit 1; done
```

從本目錄執行，`--public` 需根 `data/` 七份公開資料。原生 CI 待授權；`tests/native.cmd`、`tests/pipe.cmd`、`packaging/package.ps1` 僅工程檢查。`tests/lifecycle.py` 在空白測試資料夾用測試專用編譯版本，不改系統。真實清理、損壞記錄、檔案競態及資料保留仍需審查。

D2 提案待批准：`src/recent.rs` 分離 RAM 與持久儲存，重用既有公開續詞、示例及 100 詞／200 對上限。`src/session.rs` 新增可選延後交易，保留候選路徑、回呼、學習及預測至一次成功 ACK；失敗、逾時、原文或切焦捨棄。`tests/recent.rs`、`tests/intent.rs` 驗證重複 ACK、拒絕、過濾、清除、重啟、上下文隔離及原有即時模式。預設現有 API 不變，回復時關閉新模式並撤回獨立核心提交。未核准前預測維持關閉，不以暫存歷史模擬。
