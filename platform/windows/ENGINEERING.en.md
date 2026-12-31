# Alpha 1 · Engineering acceptance

[繁體中文](ENGINEERING.md) · [Recovery guide](RECOVERY.en.md) · 2026-12-30. Prototype base `4017687`, D2 core `eb05237`. The [old native run](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52610335383) excludes these changes. See the acceptance matrix for newer native automation. Desktop testing and release remain blocked.

Current baseline: `e3b4d6d`, `shift-v2` and eight policy combinations. See [Windows laptop handoff](../../WINDOWS_HANDOFF.en.md) for superseding results.

[Microsoft IME requirements](https://learn.microsoft.com/en-us/windows/apps/develop/input/input-method-editors) include digital signing. No signature or verified standard-user deployment path exists. Registration writes are disabled. Recovery only handles Alpha 1 file staging, not any registered keyboard. New CLSID and pipe namespace differ from preview; no production profile yet. Only classic Notepad and explicit safe scopes qualify, not browsers. Image paths are not trusted signatures. Production mutual verification remains open.

## Evidence (all S gates still require interactive Windows testing)

| ID | Evidence or blocker |
|---|---|
| S01, S02, S03 | Staging, duplicates and faults in C++ memory model only; no registration or defaults test |
| S04, S05 | Linux child termination and focus replay; hang and actual host crash pending |
| S06, S07, S08 | Model file removal, repeat, interrupted retry; not system removal |
| S09, S10, S11, S12 | Model rejects other versions and stale tools, remove before changing versions, Stable sentinel preserved; no in-place upgrades or downgrades |
| S13, S14 | Model missing folder, locks and damaged marker; native staging tests passed |
| S15, S16, S17 | Relogin, private memory and account isolation not validated |

Earlier Linux: 44 core, 55 full, 2 Rust adapter, 10 replay and three G++ checks passed. Release fixture 10k keys P50/P95/P99/max 0.185/0.293/0.322/0.569 ms, zero above 50 ms. Not Windows latency. Physical Shift, ordering, multi-app, startup, restart, CPU, memory and 1/5/10 hosts pending. Compare keyboards, defaults, registrations, files, processes, tasks and unrelated sentinels before/after in an approved VM. Snapshot restore is not successful removal.
```bash
cargo test --locked --offline && cargo build --release --locked --offline
python3 tests/replay.py --public --bench --idle
for x in lifecycle keys vectors; do g++ -std=c++17 -Wall -Wextra -Werror tests/$x.cpp -o target/$x && target/$x protocol/vectors.txt || exit 1; done
```

From here, `--public` requires seven public files in root `data/`. Native CI is registration-free only; `tests/native.cmd`, `tests/pipe.cmd` and `packaging/package.ps1` are engineering checks only. `tests/lifecycle.py` uses a fixture-only build in a clean test folder without system changes. Real cleanup, corrupt records, filesystem races and retention require review.

D2: optional prepare_edit / confirm_edit / abort_edit and RAM-only memory implemented. Existing callers remain eager. Pre-Shift Linux regression: 48 offline, 59 full, 11 replay checks. Session predictions use a separate post-ACK reply and a scoped selection revision. Off via `--memory-off`; Persistent and physical desktop gates remain blocked.

[Acceptance matrix](README.en.md). Main package `recovery.exe verify` checks the adjacent engine and DLL against embedded digests and uses offline Windows Authenticode cache verification. Exit 10 means missing or mismatched files; 11 means untrusted. Even 0 does not mean publisher approval or registration. See [Microsoft IME requirements](https://learn.microsoft.com/en-us/windows/apps/develop/input/input-method-editors); unsigned packages are not ordinary installable keyboards.

## 2026-12-31 · Clean Windows 11 VM

Registration-free checks of `d518b97` on Windows 11 Home 26300.9457: `service.dll` loaded, recovery preview returned 0 and unsigned verification returned 11. `engine.exe` exited before handshake with `0xC0000135`; `MSVCP140.dll`, `VCRUNTIME140.dll` and `VCRUNTIME140_1.dll` were absent. Packaging now pairs Rust `+crt-static` with MSVC `/MT` and checks each extracted PE import table. This does not establish Win+Space availability.

`433f13e` passed engine startup without the VC++ runtime, standalone staged-file recovery and duplicate engine rejection in the same VM. `fa840d7` used QEMU keyboard events and actual TSF edit sessions in the dedicated RichEdit lab for `ab` candidates, Space, Esc, `wirm 2`, English Tab/Enter and `hello Space Tab`. A pause over 30 seconds lost the selection; this revision waits for blur or disconnect after acknowledgment, retaining the 250 ms pending edit timeout. This is a separate endpoint and the same editing source compiled into the lab, not a registered system DLL.
