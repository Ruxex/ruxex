# Retained Upstream Bug Fixes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:executing-plans` to implement this plan task by task. Steps use checkbox syntax for tracking.

**Goal:** Manually adapt upstream bug fixes that address behavior Ruxex still retains, while keeping removed Codex provider, account, cloud, and feature paths out of scope.

**Architecture:** Keep Ruxex's single-provider-at-startup boundary and Ruxex-owned runtime, storage, and protocol types. Adapt regression tests first, then the minimal production changes; do not cherry-pick upstream commits. Keep each independent fix in its own Ruxex commit.

**Tech Stack:** Rust workspace, `just` recipes, Cargo nextest, App Server E2E, TUI E2E.

**Spec:** [`docs/upstream-audit/README.md`](./README.md), [`docs/upstream-audit/import-plan.md`](./import-plan.md), and [`ruxex/AGENTS.md`](../../AGENTS.md).

## Global Constraints

- The runtime has one provider selected at startup; threads and rollouts do not select providers or persist credentials.
- Keep provider-specific HTTP, credentials, wire formats, and errors behind the provider boundary.
- Use Ruxex names and paths; preserve protocol names and required provenance notices.
- Supported CI platforms are Linux and macOS; exclude Windows-only fixes.
- Preserve `RUXEX_HOME` and check the Ruxex home identity before opening sensitive state.
- Use repository `just` recipes; run build-producing recipes in the memory-limited user systemd scope with `CARGO_BUILD_JOBS=4` for crate-local work and `2` for large builds.
- Do not change persistent formats, security/permission semantics, or App Server wire contracts without resolving Q9 first.

## Review Focus

- OpenAI account, Cloud, and runtime-auth behavior: do not attach these fixes to the Ruxex provider boundary; applicability is tracked as excluded in M01.
- Credentials and permissions: keep keyring lookup, workspace roots, and SSH sandbox access in Q9; tests must prove existing credential and deny behavior remains unchanged.
- Rollout recovery: reject alternate copies with the wrong owner or location; Task 2 covers invalid and absent copies.
- Relative attachment paths: use the owning thread working directory, preserve absolute paths, and reject unresolved paths; Task 2 covers each case.
- Terminal input and Unicode: preserve key-repeat behavior and grapheme/source offsets; Task 4 covers combining and wide characters, paste timing, and blocked input.

---

## Applicability result

The supplemental batch has 1,819 commits. Of 107 fixes surfaced by title/path screening, content and Ruxex-area review classifies **47 as retained bug fixes for this plan**, **4 as user-review required**, **23 as deferred** feature/performance changes, and **33 as removed Codex behavior or unsupported platform work**. Each included commit still requires line-level source-diff review during implementation. No production change is authorized by this plan alone.

### Task 1: Sandbox, startup, and configuration (A01)

**Files:**
- Modify: `crates/linux-sandbox/src/bwrap.rs` and its inline tests.
- Modify: `crates/arg0/src/lib.rs` and startup environment tests.
- Modify: `crates/config/src/loader/`, `crates/config/src/diagnostics.rs`, and the matching tests; adapt the `.codex` root-file case to Ruxex `.ruxex` semantics.

**Included commits:**

| Upstream commit | Change |
| --- | --- |
| [`af2e52c858cf`](./2026-10-26.md#af2e52c858cf7b16157e945725fd84bd6b90399a) | Fail closed on unreadable glob search root metadata errors (#57186) |
| [`eee977b504b5`](./2026-10-26.md#eee977b504b5258f7d15f26e9aba29f5cfd54669) | Stop dotenv loading on persistent I/O errors (#57233) |
| [`5cb38e79842a`](./2026-11-15.md#5cb38e79842a0e0a6dca5bb97874163e8ee50129) | Fix config reads with relative working directories (#61663) |
| [`a11d2403a5c8`](./2026-11-16.md#a11d2403a5c8f346527379ccd061c2aa95e7edc4) | Fix proc mount fallback detection for Bubblewrap 0.12 (#61900) |
| [`e1ecb5c8fce0`](./2026-11-22.md#e1ecb5c8fce02d780e50b4cc8856f1f49ca0d26a) | Fix linked worktree hook loading when the root `.codex` is a file (#63088) |
| [`1589e80b2853`](./2026-11-23.md#1589e80b28536af91aef8c8c1671d4c3c428e571) | Fix project config diagnostics after an unknown setting (#63377) |

- [ ] Add the Ruxex regression coverage first: symlink-loop unreadable-glob roots fail before scanning; absent/non-directory roots remain no-match; `.env` processing stops on persistent I/O errors but continues past invalid data; relative config roots and unknown-setting diagnostics remain stable.
- [ ] Run the new focused tests and confirm they fail against the current implementation.
- [ ] Inspect each exact upstream source diff, then manually adapt only retained behavior while preserving Ruxex naming and boundaries.
- [ ] Run: `just test --package ruxex-linux-sandbox --package ruxex-arg0 --package ruxex-config`
- [ ] Run `just fmt-check` and `git diff --check`; commit each independent fix after its tests pass.

### Task 2: App Server, thread lifecycle, and history (A02)

**Files:**
- Modify: `crates/app-server/src/request_processors/` and listener/turn lifecycle code.
- Modify: `crates/thread-store/src/local/`, `crates/rollout/src/`, and `crates/core/src/context_manager/` or the matching session context path.

**Included commits:**

| Upstream commit | Change |
| --- | --- |
| [`6ba3a8468023`](./2026-10-28.md#6ba3a84680236c621b93e0b8dc140687a37f41fc) | Restore spawned descendants when unarchiving a thread (#57635) |
| [`575cc5351eff`](./2026-10-28.md#575cc5351efff4380396c0d76f0e93886e4c1806) | Fix app-server thread listener startup and shutdown races (#57787) |
| [`7a030b97699b`](./2026-10-30.md#7a030b97699b9fc7f997dd322a3926c03faaeb6c) | Fix context token estimates for responses without usable usage (#58404) |
| [`b7ca29d25b91`](./2026-11-02.md#b7ca29d25b918fffaa62185594bc1970fc037226) | Recover inherited history from alternate rollout copies (#58959) |
| [`3a2788e6fc89`](./2026-11-04.md#3a2788e6fc897fc4dd40185225167af9a9f13754) | Restore background terminals from the displayed thread's live state (#59319) |
| [`bbd0d2b2fbc5`](./2026-11-12.md#bbd0d2b2fbc573e4d58670833d9649bfbe3598dd) | Fix pagination for unindexed threads sorted by ascending recency (#61181) |
| [`2bb2e20d6aa8`](./2026-11-12.md#2bb2e20d6aa8ded4d6da6babebb3b61b3c50efb7) | Fix fork parent metadata in reconstructed TUI sessions (#61183) |
| [`4413deac572e`](./2026-11-13.md#4413deac572eb5d4cdb49295794cbe30f8622935) | Resolve queued attachment paths against the thread working directory (#61359) |
| [`58627e6feac9`](./2026-11-17.md#58627e6feac9f69cbbb405d85f4f7343eca75a35) | Fix turn interrupt reply ordering and shutdown handling (#62066) |
| [`86d0e458e3cf`](./2026-11-18.md#86d0e458e3cf6c8e8bd07d93fe7e35d565110c27) | Prevent duplicate initial context when injection races the first turn (#62206) |

- [ ] Add the Ruxex regression coverage first: unarchive restores eligible descendants; listener shutdown/attach races drain correctly; context usage counts items after the last usable report; alternate rollout copies are owner-validated; ascending unindexed pagination, fork parent metadata, queued attachment paths, turn-specific interrupt replies, and concurrent initial context injection each have a regression case.
- [ ] Run the new focused tests and confirm they fail against the current implementation.
- [ ] Inspect each exact upstream source diff, then manually adapt only retained behavior while preserving Ruxex naming and boundaries.
- [ ] Run: `just test --package ruxex-thread-store --package ruxex-rollout --package ruxex-core --package ruxex-app-server`, then `just app-server-e2e`
- [ ] Run `just fmt-check` and `git diff --check`; commit each independent fix after its tests pass.
- [ ] Add a background-terminal replay test that restores only live terminals for the displayed thread and ignores processes that exited while restoration was pending.
### Task 3: Responses transport, MCP, and code-mode retries (A03)

**Files:**
- Modify: `crates/ruxex-api/src/endpoint/responses_websocket.rs` and `crates/websocket-client/` only where the configured Responses path has the same retry/recovery behavior.
- Modify: `crates/rmcp-client/src/` HTTP session handling.
- Modify: `crates/code-mode/` gRPC session admission.

**Included commits:**

| Upstream commit | Change |
| --- | --- |
| [`0a2dda4b5e74`](./2026-11-02.md#0a2dda4b5e748a2ba135c87f6f6de19f05498dd4) | Recover WebSocket transport after transient HTTP fallback (#58950) |
| [`672e99fed8da`](./2026-11-12.md#672e99fed8da8e5efc3268c52cddc4fc97ffd078) | Fix code-mode session admission retries for proxy HTTP 503 responses (#61153) |
| [`6fd58416e313`](./2026-11-22.md#6fd58416e3134633539641d74755b177b0342a5a) | Prevent MCP reply POSTs from resolving pending requests (#63075) |
| [`358e3dd088ea`](./2026-11-25.md#358e3dd088eaf8353a881a0b0cc7b4ec688fe05a) | Recover when an MCP reply hits an expired HTTP session (#63782) |

- [ ] Add the Ruxex regression coverage first: HTTP fallback reconnects WebSocket without delaying ordinary HTTP requests; replay occurs only before response output; MCP reply POSTs accept 202/204 and reject other statuses; an expired HTTP session fails in-flight work and reconnects on the next request; code-mode 503 headers/trailers preserve gRPC error mapping and the existing retry cap.
- [ ] Run the new focused tests and confirm they fail against the current implementation.
- [ ] Inspect each exact upstream source diff, then manually adapt only retained behavior while preserving Ruxex naming and boundaries.
- [ ] Run: `just test --package ruxex-api --package ruxex-websocket-client --package ruxex-rmcp-client --package ruxex-code-mode`, then `just app-server-e2e` for App Server-visible paths
- [ ] Run `just fmt-check` and `git diff --check`; commit each independent fix after its tests pass.

### Task 4: TUI input, rendering, search, and recovery (A04)

**Files:**
- Modify: `crates/tui/src/` only for retained Ruxex transcript, input, clipboard, terminal, and rendering behavior.
- Modify: `crates/file-search/src/` for retained Unicode offset behavior.
- Modify: `crates/shell-command/src/` only for retained `fd` argument summaries.

**Included commits:**

| Upstream commit | Change |
| --- | --- |
| [`8a17396d137e`](./2026-11-02.md#8a17396d137e07bdc0795bc50577dd90d734548e) | Fix live stream reflow at the allocated conversation width (#58927) |
| [`44252e3f5de6`](./2026-11-05.md#44252e3f5de6349b9f2b034ce7d7815b7df9c382) | Fix reasoning summary restoration in the TUI (#59698) |
| [`054128c9d932`](./2026-11-05.md#054128c9d9324bf48cd1d280bad9a0f4488595e1) | Fix TUI assistant messages interrupted by tool execution (#59700) |
| [`0768988e5563`](./2026-11-06.md#0768988e5563dd78a6802be5bdffc9cc3eceee09) | Resolve skill display names in read and installations tools (#59954) |
| [`ee51bb132e8e`](./2026-11-08.md#ee51bb132e8e530869e5cf352b1597b99bedb7d4) | Fix MCP startup tracking when attaching to shared app servers (#60280) |
| [`95dcd1e83780`](./2026-11-11.md#95dcd1e8378021080bf380e42587ef891f611897) | Fix Unicode caseless matching in thread search (#60759) |
| [`367c67560251`](./2026-11-11.md#367c67560251322c2836e5e0b719cea5e2bb74cb) | Fix thread search snippets for whitespace-containing queries (#60846) |
| [`03cb329415f3`](./2026-11-15.md#03cb329415f3abd4216181443405ef32d5da8143) | Fix status detail truncation for wide Unicode characters (#61692) |
| [`a394ff9cf66e`](./2026-11-15.md#a394ff9cf66e9c17258077e8f8295178ca0c2025) | Restore the terminal's original alternate-scroll mode (#61697) |
| [`aea4c6ee4b65`](./2026-11-16.md#aea4c6ee4b652d84b416731b11c2b8299d767209) | Restore raw mode after returning from external editors (#61713) |
| [`e649c6d74c92`](./2026-11-16.md#e649c6d74c92c638658af8f08290a1ea81d6872f) | Fix Unicode grapheme highlighting in history search (#61725) |
| [`fc25d8f1203a`](./2026-11-18.md#fc25d8f1203a152fe44d7a980edcab1a55f08fc9) | Fix stale terminal dimensions in immediate TUI redraws (#62175) |
| [`140815f19c05`](./2026-11-21.md#140815f19c05a24a70ebc273016bd54ff71ced7c) | Fix clipboard text fallback and guard pending pastes in the TUI (#63022) |
| [`1476a08f1b41`](./2026-11-22.md#1476a08f1b410e359e64becf2494bc248743e396) | Prevent TUI startup hangs when a launcher restores blocking input (#63089) |
| [`5b249d57b232`](./2026-11-24.md#5b249d57b2321e37ac855d09b44a203cf5182939) | Avoid panics when TUI recovery diagnostics fail to write (#63516) |
| [`39c6485cb75b`](./2026-11-24.md#39c6485cb75b4b55d8cefb3c7d468253f89a3376) | Fix Home and End navigation in the agent center (#63677) |
| [`32f77f824d9e`](./2026-11-24.md#32f77f824d9e84e8cc7d16a836225c118c4f6a30) | Restore the TUI Working indicator when a Stop hook continues a turn (#63736) |
| [`a6fadff7a2be`](./2026-11-25.md#a6fadff7a2be56b2681f4784aab9741cfd15ec9d) | Prevent accidental TUI interrupts after a steer is accepted (#63784) |
| [`76696132f049`](./2026-11-25.md#76696132f04983e6283fdc97d8e7b11a4ca59f9b) | Fix clipboard notices in the transcript overlay (#63996) |
| [`f79875c21bd7`](./2026-11-26.md#f79875c21bd77d23e36e6dbe6505226f2961f270) | Fix Unicode fuzzy matching and slash popup activation (#64058) |
| [`cc6d3e58679d`](./2026-11-26.md#cc6d3e58679dcaa4dd69be5f6d61107814545040) | Fix code fence tracking in the TUI streaming preview (#64067) |
| [`af7194230970`](./2026-11-26.md#af71942309704997f4bdc86c020717646423c080) | Resolve TUI image attachments relative to the file search root (#64071) |
| [`d7ebabf7b7bb`](./2026-11-26.md#d7ebabf7b7bbd2b4b1004ba2fdd908a7c67971d1) | Fix TUI prompt editing with partially loaded history (#64199) |
| [`df0654213864`](./2026-11-26.md#df0654213864c75c8f8ab10451bbcd01b608af58) | Fix Unicode highlighting in fuzzy file search (#64214) |
| [`ad0ab3d832ff`](./2026-11-27.md#ad0ab3d832ffe22e70321e7d219275aa25070b7f) | Fix `fd` search summaries in the terminal UI (#64235) |
| [`246e5bae5a37`](./2026-11-28.md#246e5bae5a370ab2ef7e379c2074ccd9f72817dc) | Fix TUI Markdown line breaks before inline code (#64400) |
| [`0c28cdec2bf0`](./2026-11-29.md#0c28cdec2bf05c19938a6fe58a251d1cfc1b4eb2) | Fix untracked file handling in the TUI Git diff (#64616) |

- [ ] Add the Ruxex regression coverage first: live reflow, reasoning replay, interrupted assistant/tool ordering, MCP startup tracking, Unicode thread search/snippets/status/grapheme highlights, terminal scroll/raw-mode restoration, paste fallback and notice ownership, blocked-input startup, agent-center navigation, hook working indicator, accepted-steer interrupt suppression, file/image search paths, partial-history prompt editing, streaming fences, Markdown line breaks, and untracked Git paths each have a focused regression test.
- [ ] Run the new focused tests and confirm they fail against the current implementation.
- [ ] Inspect each exact upstream source diff, then manually adapt only retained behavior while preserving Ruxex naming and boundaries.
- [ ] Run: `just test --package ruxex-tui --package ruxex-file-search --package ruxex-shell-command`, then `just tui-e2e`; also run `just app-server-e2e` if a change crosses the App Server boundary
- [ ] Run `just fmt-check` and `git diff --check`; commit each independent fix after its tests pass.


## Implementation progress

The current checkout contains these manual adaptations and regression tests. The remaining
included commits still need line-level review and implementation or an explicit not-applicable
finding before Tasks 1–4 can be marked complete.

| Area | Applied upstream fixes |
| --- | --- |
| A01 | #57186, #57233, #61663, #61900, #63088, #63377 |
| A02 | #57635, #58404, #61181, #61183, #61359 |
| A03 | #61153, #63075 |
| A04 | #58927, #60280, #60759, #60846, #61692, #61697, #61713, #61725, #62175, #63089, #63516, #63736, #63784, #64058, #64067, #64071, #64214, #64235, #64400, #64616 |

Verification completed on 2026-12-05: the affected thread-store/rollout/core/App Server suite
passed 1,240 tests; the TUI/shell-command suite passed 1,233 tests; `just check --tests`,
`just fmt-check`, and `git diff --check` passed. One TUI startup PTY test timed out on its first
attempt and passed on retry. The unarchive, token-estimate, Unicode search, snippet, status-width,
and `fd` regressions also passed their focused tests. The later #64214, #64400, #64616, and
#64067 and #63089 adaptations also passed: file-search 17 tests, fuzzy-search App Server E2E 12
tests, full App Server E2E 105 tests, TUI unit tests 1,088 (2 skipped), and TUI E2E 16 (4
skipped). The #64058 Unicode case-folding and slash-popup activation adaptation also passed
the fuzzy-match utility tests (9) and its focused TUI regression. The #64071 path retention
regression also passed, and `cargo check -p ruxex-tui --tests` succeeded with the configured
OpenSSL environment.
An earlier broad test run had six TUI tests fail before their logic because
`ruxex-provider-host-example` had not been built after `just clean`; `just tui-e2e` built that
helper and the complete E2E suite passed.

## Explicit holds

- **Q9 review required (4):** network-approval prompt resolution adds wire/lifecycle behavior; workspace-root resolution changes permission composition; removing the SSH-config mask changes sandbox access; headless keyring lookup changes credential behavior. These are recorded in [`queue/Q9-review-gated.md`](./queue/Q9-review-gated.md) and are excluded from Tasks 1–4.
- **Deferred (23):** performance-only copies/rendering/lookups and new settings/model/UI behavior. Revisit only for a measured Ruxex regression or an explicit feature decision.
- **Do not import (33):** Guardian, Noise relay, remote executor/account refresh, Cloud threads, Codex Apps, voice/REPL/pet behavior, hosted subagents, release packaging, and unsupported Windows paths.

Implementation must follow tests first, line-level source review, manual adaptation, affected unit tests and relevant E2E, then a separate Ruxex commit and ledger update for each independent fix.
