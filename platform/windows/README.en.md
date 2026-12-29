# Windows x64 TSF · W2 engineering prototype

[繁體中文](README.md) · **English** · [Isolated desktop acceptance guide](USER_GUIDE.en.md)

2026-12-30. Published test branch `codex/windows-tsf-preview`, based on `fb77f8e1375bec0dbff529f3033e42d9aaf30ac4`. [Windows x64 native checks](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52609725406) passed at `632bc6d`: registration-free DLL loading, isolated named pipe, extracted engine with public data, and profile dry run. The downloaded artifact and its ten entries were verified. No real desktop acceptance or daily build.

## Implementation and limits

- `engine` uses root `keyboard`. `tsf-pipe` links `server.cpp` with MSVC. Manual `engine.exe --public data --pipe`. One local message pipe instance and one active connection, logon SID ACL, remote rejection and first-instance protection. Both peers check image path, logon SID, session and integrity. No signature verification or protection against same-account replacement of writable files; trusted VM only. `ci-pipe` uses a distinct endpoint, accepts only an adjacent `pipe_test.exe` and relaxes runner session and integrity requirements. Never package it.
- `protocol`: four-byte little-endian length, 1–65536 UTF-8 bytes, up to 32 tab-separated fields. Hello/Ready → Focus → Key/Frame → Applied/Aborted. Generation, lease, sequence, configuration and edit IDs; five candidates per page. One engine thread owns Session. Disconnect clears composition. First message 2 s, unacknowledged edit 250 ms, idle 30 s. DLL polls in nonblocking mode with a 50 ms per-key budget outside edit locks. Not a hard host deadline; Win32/COM calls and core computation are unmeasured.
- `tsf` targets classic system Notepad only, medium integrity, explicit `IS_DEFAULT`, collapsed selection and synchronous editing. Missing scope passes through; packaged Notepad may not work at all. Two synchronous edit sessions inspect eligibility then recheck document, focus, caret and owned range before writing. Never replay an uncertain write. Focus loss attempts to end the original composition and may retain raw code. Single nonactivating candidate window. DPI, UI-less, positioning, reentrancy, ordering and failure recovery remain unverified. Private memory disabled; ACK cannot undo existing core callbacks.

## Replay and gates

From `platform/windows`:
```bash
cargo test --locked --offline
cargo build --release --locked --offline
python3 tests/replay.py --public --bench --idle
for x in keys vectors; do g++ -std=c++17 -Wall -Wextra -Werror tests/$x.cpp -o target/$x && target/$x protocol/vectors.txt || exit 1; done
```

`--public` requires seven pinned public files in root `data/`. Linux covers Rust framing, callbacks and disconnect, key decisions, UTF-16 and synthetic two-process replay only. Earlier A/B reviews covered W0/W1, not this native implementation.

Windows x64 Native Tools Command Prompt with Rust 1.100.0, MSVC, SDK and Python. First dependency fetch needs network access:
```bat
cargo test --locked
tests\native.cmd
tests\pipe.cmd
pwsh -File packaging\package.ps1
```

Native automation only loads the DLL directly, tests a separate pipe, extracts and checks SHA-256, the engine and no-argument `profile.exe` preview. No registration or switching. Build only an explicitly unvalidated engineering artifact from a clean directory. Actual registration, disabling, removal, rollback and physical typing in two applications require separate VM approval. Do not distribute a daily ZIP on failure or uncertainty.

### 2026-12-30 · Local evidence

Isolated `fb77f8e` copy: Rust 2/2, G++ key and UTF-16/envelope checks, and two-process replay 9/9 (including 61 s idle) passed. Also checked the engineering payload script’s public-data `ab`, Esc, Tab and Enter assertions with the Linux executable. Windows DLL, named pipes, registration and PowerShell packaging did not run on Linux. These results are not desktop acceptance. Production host pipe behavior, uncertain writes and rollback remain blockers.
