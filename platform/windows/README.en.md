# Alpha 1 · Engineering acceptance

[繁體中文](README.md) · [Recovery guide](USER_GUIDE.en.md) · 2026-12-30. Base `4017687`, core `fb77f8e`. The [old native run](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52610335383) excludes these changes. Alpha 1 has not passed Windows build, desktop or distribution gates.

[Microsoft IME requirements](https://learn.microsoft.com/en-us/windows/apps/develop/input/input-method-editors) include digital signing. No signature or verified standard-user deployment path exists. Registration writes are disabled. Recovery only handles Alpha 1 file staging, not any registered keyboard. New CLSID and pipe namespace differ from preview; no production profile yet. Only classic Notepad and explicit safe scopes qualify, not browsers. Image paths are not trusted signatures. Production mutual verification remains open.

## Evidence (all S gates still require interactive Windows testing)

| ID | Evidence or blocker |
|---|---|
| S01, S02, S03 | Staging, duplicates and faults in C++ memory model only; no registration or defaults test |
| S04, S05 | Linux child termination and focus replay; hang and actual host crash pending |
| S06, S07, S08 | Model file removal, repeat, interrupted retry; not system removal |
| S09, S10, S11, S12 | Model rejects other versions and stale tools, remove before changing versions, Stable sentinel preserved; no in-place upgrades or downgrades |
| S13, S14 | Model missing folder, locks and damaged marker; native staging test pending |
| S15, S16, S17 | Relogin, private memory and account isolation not validated |

Linux: 44 core, 55 full, 2 Rust adapter, 10 replay and three G++ checks passed. Release fixture 10k keys P50/P95/P99/max 0.185/0.293/0.322/0.569 ms, zero above 50 ms. Not Windows latency. Physical Shift, ordering, multi-app, startup, restart, CPU, memory and 1/5/10 hosts pending. Compare keyboards, defaults, registrations, files, processes, tasks and unrelated sentinels before/after in an approved VM. Snapshot restore is not successful removal.
```bash
cargo test --locked --offline && cargo build --release --locked --offline
python3 tests/replay.py --public --bench --idle
for x in lifecycle keys vectors; do g++ -std=c++17 -Wall -Wextra -Werror tests/$x.cpp -o target/$x && target/$x protocol/vectors.txt || exit 1; done
```

From here, `--public` requires seven public files in root `data/`. Native CI pending approval; `tests/native.cmd`, `tests/pipe.cmd` and `packaging/package.ps1` are engineering checks only. `tests/lifecycle.py` uses a fixture-only build in a clean test folder without system changes. Real cleanup, corrupt records, filesystem races and retention require review.

D2 proposal pending approval: separate RAM and persistent storage in `src/recent.rs`, reusing public continuations, examples and 100-word/200-pair limits. Optional deferred transactions in `src/session.rs` retain candidate paths, callbacks, learning and predictions until a single successful ACK. Discard on failure, timeout, raw text or focus loss. Cover duplicate ACK, rejection, filters, clear, restart, context isolation and existing eager mode in `tests/recent.rs` and `tests/intent.rs`. Preserve existing API defaults. Roll back by disabling the mode and reverting a dedicated core commit. Predictions remain off pending approval; no temporary history workaround.
