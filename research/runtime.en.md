# Resident input core selection · 2026-12-28

[繁體中文](runtime.md) · **English**

Historical research, not current deployment status. See [Windows acceptance](../platform/windows/README.en.md).

[Architecture](../DEVELOPMENT.en.md) · [Scope and progress](../TODO.en.md) · [Requirements](../keyboard_requirements.en.md)

**Design decision** (later [A5 measurements](../TODO.en.md#a5-baseline)): safe Rust for the offline Chinese core and CLI in 1A. Python only for test scripts, not production indexing or runtime. No speculative C++ layer. Add C/C++ only for platforms or verified components. This replaces a full Python prototype followed by a C++ rewrite to reduce maintenance and failure scope, not because Rust has been proven faster.

## Local observations at assessment time

- Ubuntu 24.04.5, GNOME/Wayland. `rustc` and `cargo` 1.100.0, `g++` 13.3.0, Python 3.12.3. No `cmake` or `pkg-config` command. IBus 1.5.29 installed; `dpkg-query` did not show development packages for libibus, GLib, Fcitx5Core, OpenCC or librime. This proves neither compilation nor desktop integration. Standalone C++ can use g++ without CMake.
- [Probe results](results.txt) cover tables and selected queries only. No resident memory, idle CPU, key latency or build-time comparison of Rust, C++ and Python. The trade-offs below are estimates from interfaces and deployment.

## Options and reasons to reconsider

| Approach | Dependencies and build | Long-term trade-offs |
|---|---|---|
| Rust with native adapters as needed (preferred) | Standard library and Cargo tests initially. Forbid `unsafe` in core. Isolate foreign calls; defer SDK and linker needs | Ownership and types prevent some memory bugs, not deadlock, logic errors or exhaustion. Avoid diverging prototype and production algorithms |
| Mostly C++ | Standard library first. Direct Fcitx C++, native dictionaries and Windows SDK access. One fewer toolchain. Use RAII, static analysis and sanitizers | Simpler if a suitable library owns most logic or copying and dual builds cost too much. Supports events and process isolation too |
| Mix from day one | Cargo plus native compilation, linking and versioning. Test ABI, symbols and packaging on Linux and Windows | No proven C++ hot path. Premature bridges complicate AI debugging. No fixed language ratio |
| All Rust including platform | Consistent core but bindings and unsafe native calls may remain | Do not rebuild SDKs or adopt unverified bindings for purity |
| Resident Python or prototype then rewrite | Reuse probe tools; interpreter and package environment at runtime, two acceptance rounds if rewritten | Fast small experiments, not necessarily over budget. Keep offline reference, not two complete engines |

**Reuse criteria:** check real target deployments, upstream maintenance and fixes, licenses, pinning, tests and packaging before language. Prefer data alone when sufficient, e.g. OpenCC character tables without a resident converter. Later compare [OpenCC](https://github.com/BYVoid/OpenCC), [RapidFuzz C++](https://github.com/rapidfuzz/rapidfuzz-cpp) and [KenLM](https://github.com/kpu/kenlm) for phrase conversion, edit distance and modeling. Not initial dependencies; Rust wrappers not all verified. Avoid wrapping stable C APIs again in C++. Lock Cargo.lock, record native versions and require reproducible functional and performance comparisons for new libraries.

## Platforms and failure scope

| Platform | Path | Risk and verification |
|---|---|---|
| [IBus 1.5.29](https://github.com/ibus/ibus/blob/1.5.29/src/ibusengine.h) | First Linux trial: libibus/GLib C APIs and Rust inside a separate engine process, no additional core service | Avoid loading the core into applications. Failure may lose composition or stall input. Test recovery, fallback keyboard and focus. Do not assume passthrough |
| [Fcitx 5.1.7](https://github.com/fcitx/fcitx5/blob/5.1.7/src/lib/fcitx/addonloader.cpp) | Thin C++ plugin calling Rust only if IBus falls short | Fatal plugin errors can terminate Fcitx. If unacceptable compare worker IPC latency, resident cost and restart overhead |
| [Windows TSF](https://learn.microsoft.com/en-us/windows/win32/tsf/text-services) | Later test Text Services Framework and COM with a thin C++ DLL and per-user core process | Keep large data and blocking work out of host DLLs. Test registration, bitness, IME keys, IPC timeouts and application isolation. External core cannot protect against DLL bugs |

FFI is not isolation. Only design a narrow C ABI when needed: opaque sessions, explicit UTF-8 lengths and cursor units, frontend pages and resumable provider batches not capped at five. Allocators free their own objects. No Rust/STL containers or exceptions across boundaries; use error codes. [Rust FFI](https://doc.rust-lang.org/nomicon/ffi.html#ffi-and-unwinding) explains why catching unwinding cannot recover `panic=abort`. Restrict IPC to one user, enforce deadlines and focus serials, discard late replies and only forward unconsumed keys to avoid duplicate commits.

## Chosen responsibilities and replaceable boundaries

- Rust owns Chinese, composition, calibration, merge, ranking, selection and commit decisions. Option C in 1B prefers C/C++ exact English, completion and correction libraries. Batch text, match type, length and available frequency or distance through a thin adapter. English never takes selection keys or commits. Preserve Chinese and raw Enter on missing data or recoverable errors. Error codes cannot isolate fatal in-process crashes.
- Load the core directly in the Linux IBus engine first. Separate request/reply from transport so C ABI and IPC can be swapped without building both in 1A. This need not put English in a separate service: IPC workers may call English via C ABI.
- A/B test transport only. Fix core, events, frontend, data, build and hardware. Verify identical order and commits first. Replay at least 10,000 keys per scenario, separating cold and warm runs. Primary P99: frontend key receipt to candidate page ready. Include timeout and discard rates, display lag, process-group PSS, idle CPU and recovery. Never omit timeouts to count only fast successes. Test worker exit and recovery in both deployments.

## Measurement plan, not results

1. 1A measures offline lookup only. Defer desktop, end-to-end and failure tests to integration. Same pinned index, fresh sequence and optimized builds. Correctness first. Compare equivalent small bottlenecks rather than rewriting in C++. Record clean/incremental build times and dependency counts.
2. Measure increments when disabled, started, after first lookup, after an hour of replay and after stopping. Linux: group RSS, proportional set size (PSS) and private pages to avoid double-counting shared tables. Windows: private bytes and working set. Target ordinary resident core below 300 MB RAM. Report SSD tables/index, frontend increments and voice separately.
3. Event-driven idle, no polling. After warmup idle ten minutes. Compare CPU time delta and wakeups per second to disabled baseline. No ongoing searches or writes. Both languages can do this; measure rather than infer.
4. Separate startup, key-to-ready and actual display. Report P99, P50, P95 and worst case for `zb`, `bkzzf`, `anmk`, rapid backspace and held ↓ across pages. Provisional interaction budget: ideal 16 ms, ceiling 50 ms, not achieved claims. Bound fuzzy expansion, cancel stale requests and never block frontend for all results.
5. Simulate missing dictionaries, corrupt indices, timeouts, exit and focus changes in isolation first. Check host usability, no duplicate/wrong-window commits, fallback and restart backoff. No system default or startup service before passing.

## Ubuntu 24.04 and 26.04 compatibility (2026-12-28)

Local Ubuntu 24.04.5, GNOME Shell 46.0, Wayland, IBus `table:cangjie3`. These amd64 candidates came from separately read signed Ubuntu APT indices, not minimum requirements. 26.04 was neither installed nor tested. No other release sources were added locally.

| Package | Noble 24.04 installed = candidate | Resolute 26.04 candidate |
|---|
| ibus | `1.5.29-2` | `1.5.34~rc2-1ubuntu0.1` |
| gnome-shell | `46.0-0ubuntu6~24.04.18` | `50.1-0ubuntu1.5` |
| mutter-common | `46.2-1ubuntu0.24.04.18` | `50.1-0ubuntu2.6` |

- Keep 1A desktop-independent. Pin Rust and commit `Cargo.lock`. Run `cargo build --locked` and `cargo test --locked` on both releases. Record native versions and verify C/C++ ABI and linkage. Do not assume newer binaries work on older systems.
- Version index format and source checksums. Rebuild incompatible indices from pinned data and validate before switching. Never delete separate aliases, preferences or recent history.
- Test both real GNOME/Wayland desktops: four corners, fractional scaling (125%/150%), Tab, Alt+digits passthrough and Chinese Shift+digits, page arrows, F13–F20, focus, whole commits and stale result rejection. Avoid X11-only APIs. Offline or container builds are not desktop acceptance.
