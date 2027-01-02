# Git 分工與跨機交接

**繁體中文** · [English](GIT_WORKFLOW.en.md) · [首頁](../../README.md)

| 分支 | 唯一寫入者與範圍 |
|---|---|
| `main` | 維護者審查後才合入穩定成果。預設分支，不直推。 |
| `codex/core` | 核心負責人：`src/`、共用測試、`policy.conf` 預設、公開資料清單與固定案例。繼承 `fb77f8e` 的平台檔不在此開發。 |
| `codex/testing-b2` | Linux 負責人：`desktop/`、IBus 測試及 Ubuntu 套件。保留分支名供現有可攜命令列 CI 使用。 |
| `codex/windows-tsf-preview` | Windows 主聊天：`platform/windows/`、原生測試、工程包和該線文件。筆電接手前先讓原機停止寫入。 |

[PR #1](https://github.com/Jeff-WHY/Fusion_IME/pull/1) 在 `a3dd1dd` 將 `main` 更新為 Linux 及 CLI 的公開測試基線，並非穩定發行版。Windows TSF 線已共用 P1（`a5f1cf7`），沒有合併 Linux 桌面，勿重複套用此提交。

## 每日開始

每個分支用獨立副本。同一分支不可兩機或兩個聊天同時寫入。先看下列輸出；分支不對、沒有正確上游或有任何變更就停，保留原件另建副本。只有乾淨且上游相符才執行 `git merge --ff-only @{u}`（PowerShell 將 `@{u}` 加單引號）。分叉時不強推、不重設。

```sh
git fetch --prune origin
git status --short --branch
git branch -vv
```

只暫存已檢查的路徑，核對 `git diff --cached`。不推字庫、私人記憶、個人設定、轉錄、建置輸出或虛擬機。交班記下完整 SHA、測試及未驗收項目。

## Windows 新機

```sh
git clone --branch codex/windows-tsf-preview https://github.com/Jeff-WHY/Fusion_IME.git Fusion-Windows
cd Fusion-Windows
git status --short --branch
git log -1 --oneline
```

先讀該線 `AGENTS.md` 及 `WINDOWS_HANDOFF.md`／`WINDOWS_HANDOFF.en.md`。交接檔若尚未到位，先核對 [Windows 工程指南](https://github.com/Jeff-WHY/Fusion_IME/blob/codex/windows-tsf-preview/platform/windows/USER_GUIDE.md)，等 Windows 負責人交班，勿自行註冊。`e3b4d6d` 的實驗視窗不是記事本、瀏覽器或系統驗收；單按 Shift 仍可能衝突。

## 同步與回退

核心從 `fb77f8e` 依序加入 `f52f776`（取自 `eb05237` 的純記憶體與延後確認 ACK）、`92233c4`（預測政策）、`6c88c16`（R7 只追加）。先 `cargo fetch --locked`，再跑 `cargo test --locked --offline`；按[測試指南](../install/TESTING.md)準備七檔後，在 Bash 跑 `D=data cargo test --release --locked --offline -- --include-ignored`，加 `KEYBOARD_NO_ASPELL=1` 重跑。測試通過後才推核心。

Linux 本輪從乾淨基線快轉至核心，再加 IBus。日後兩端都先比對上次與本次核心 SHA，只依序 `git cherry-pick -x <SHA>` 尚缺的純核心提交；有衝突先 `git cherry-pick --abort`，不要互併平台分支。Linux 重跑 [D1](../history/validation.md#d1-隔離測試)和 d2.8 矩陣；Windows 重跑原生及宿主驗收。已推送的錯誤用 `git revert <SHA>` 從最新相依提交倒序撤銷，兩端分別驗證並記錄對應 SHA。

**Windows 首次同步例外**：`e3b4d6d` 已包含 `eb05237` 及 `18d9b9f` 的獨立 Shift 實作。不要重套 ACK 或直接覆蓋 `session.rs`。在 Windows 副本比較：

```sh
git diff e3b4d6d 6c88c16 -- src tests policy.conf research/r7.tsv
```

先協調移植 `92233c4`：用共用 `Config.prediction` 替代 `configure_prediction`，保留其他設定、版本檢查及八組權限測試，再整合 `6c88c16`。未提供可信游標上下文不得宣稱 R7 可用。`microcontroller`、`LEDs`、`MCUs`、`PCBs`、`GPIOs` 仍缺詞，不改寫既有字母。

## Linux d2.7–d2.8 的提交邊界

- 共用 Rust：`src/`、`tests/`、`policy.conf`、`research/r7.tsv` 與核心 `6c47995` 一致。這兩次 Linux 修正不需要新增核心提交或移植到 Windows。
- `desktop/ibus.c` 處理實體按放鍵及修飾鍵狀態。`desktop/bridge.rs` 雖用 Rust，仍屬 **Linux 適配層**，不是共用策略。事件代碼兩端須同一提交更新。
- `desktop/package.sh`、`desktop/test-install.sh`、`desktop/test_bus.py`、`desktop/test_gtk.py` 跟隨對應行為提交。[TODO](TODO.md) 記錄實測版本與實機缺口。建置輸出及個人設定檔不進 Git。

P1 兩端共用 `a5f1cf7`，不互併平台分支。Linux `packaging/desktop.sh` 產生測試包，不提交執行檔或 `data/`。TSF 工程包入口由 Windows 端維護。

## 準備 GitHub Release

1. 選同一次成功的 [main 建置](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml?query=branch%3Amain)，記下完整提交，原樣下載三份 ZIP。比對建置提供的 SHA-256、檢查解壓副本及[授權清單](../../LICENSING.md)。不可上傳已填入字庫的測試目錄。
2. 在 [Releases](https://github.com/Jeff-WHY/Fusion_IME/releases) 為該提交建立預發行草稿，附上 `keyboard-Linux-x64.zip`、`keyboard-Windows-x64.zip`、`Fusion-Linux-x64-IBus-test.zip`、從 IBus ZIP 核對取出的 `ibus-keyboard-test_amd64.deb` 和四份下載的 `SHA256SUMS`。IBus ZIP 內另有一份內層摘要。列明啟動方式及未驗平台，不混入另一分支的 TSF 工程包。
3. 讀回草稿附件核對摘要，維護者批准後才公開。登出後逐一驗證四份下載。README 保留指向整個發行清單的入口，讓使用者也看得到預發行版。
