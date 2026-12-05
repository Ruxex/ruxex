# Q9 — Review-gated protocol, persistence, and security features

| Field | Value |
| --- | --- |
| Status | Waiting for review |
| Scope | Default-on App Server protocol changes, persistent-format changes, auth/permission semantics, and network-boundary choices |
| Source | Audit decisions: 30 historical + 4 supplemental |
| Grouping | Keep each decision-sensitive feature series separate |

No implementation starts until the user decision and focused Ruxex E2E plan
are recorded. This queue must not block unrelated Q1–Q8 work.

| Upstream commit(s) | Ruxex commit | Tests/checks | Status | Notes |
| --- | --- | --- | --- | --- |
| To be selected from `import-plan.md` | — | Focused protocol/persistence/security E2E | Waiting for user decision | Record the exact design uncertainty |
| `de020167989fde4937204a064ea2fedd54f3c931` — Persist explicit user goal edits in model history (#49598) | `N/A` | No implementation; protocol/persistence review required | Waiting for user decision | Decide whether goal origin fields and explicit goal history are retained Ruxex semantics; define focused AppServer and resume/compaction E2E before adaptation. |

| `4969675f0120bbd1052998b2669094496bdc97e0` — Resolve network approval prompts when their requests end (#58350) | — | App Server protocol and permission E2E | Waiting for user decision | Adds request-resolution lifecycle and stale-decision checks; settle the Ruxex wire contract first. |
| `9a7213ca37c6aa19127100027f041599d2d28eb9` — Resolve workspace permissions at the sandbox launch boundary (#59530) | — | Sandbox permission matrix | Waiting for user decision | Changes how workspace roots and explicit denies compose at launch. |
| `595f497f15a3e3239a62f6b99cf61067df00f0d0` — Stop masking system SSH configuration drop-ins in Linux sandboxes (#62058) | — | Linux sandbox policy matrix | Waiting for user decision | Changes sandbox access to system SSH configuration. |
| `a90526e8a751628092aa766a7477e64db3ed2117` — Avoid keyring unlock prompts on headless Linux (#63544) | — | Keyring credential-store tests | Waiting for user decision | Changes credential lookup behavior when no desktop session is present. |
