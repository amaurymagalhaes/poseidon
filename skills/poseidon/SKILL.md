---
name: poseidon
description: Orchestrate isolated remote worktree sandboxes (Boat VMs + remote T3 Code servers) via the Poseidon CLI (`--json` contract, idempotent `plan`/`start`, `needs_auth` handling, verified `export` + `destroy` receipts, `--auto-destroy-on-merge` reconciliation, external VM discovery/adoption, live CPU/RAM/Disk telemetry, notifications, and the Olympian web dashboard). Use whenever offloading heavy builds, tests, parallel agent tasks, or remote T3 Code worktrees off the local machine.
---

# Poseidon — Remote Worktree Sandbox Orchestrator

Poseidon gives each T3 Code or AI-agent task its own isolated remote VM, Git worktree, dependencies, ports, and T3 server while keeping your local machine light and your local checkout clean.

Always invoke Poseidon with `--json` when automating:
- `stdout` emits **exactly one JSON object** (`schemaVersion: 1`).
- Diagnostics and progress go exclusively to `stderr`.
- Zero interactive prompts will ever block execution under `--json`.

---

## 1. Golden Operational Rules

1. **Always inspect before allocating:** Run `poseidon doctor --json` and `poseidon plan ... --json` before `start`. Never allocate a VM without a pinned plan.
2. **Preserve idempotency:** Always pass a deterministic `--request-id <id>` on `start` and `send`. Replay the **exact** same `--request-id` and payload on retry or post-auth resume.
3. **Never touch real secrets in CLI args or VM env:** Poseidon launches Boat VMs with `--no-env` by default. Never pass tokens in CLI flags, JSON payloads, or logs, and never copy host home directories or local T3 sessions into a VM.
4. **Respect VM compute vs model spend:** Poseidon meters and budgets **VM compute time** (`estimatedCostCents`, `hourlyRateCents`, `creditBalanceCents`). AI model API usage is billed separately by each model provider.
5. **Never force-destroy without verified export:** Always run `poseidon export <name> --json` and verify the export receipt before calling `poseidon destroy`.

---

## 2. Canonical `--json` Envelope & Exit Codes

Every `--json` command returns a single `CliEnvelope`:

```json
{
  "schemaVersion": 1,
  "ok": true,
  "command": "status",
  "exitCode": 0,
  "sessionId": "ps_a1b2c3d4",
  "name": "login-fix",
  "provider": "boat",
  "machine": "running",
  "task": "idle",
  "threadId": "thr_01",
  "nextAction": null,
  "retryable": false,
  "errorCode": null,
  "message": "session healthy",
  "data": {}
}
```

Remember: **`machine` state** (`planned`, `starting`, `running`, `stopping`, `stopped`, `error`) is independent of **`task` state** (`pending`, `running`, `idle`, `needs_auth`, `waiting_input`, `delivery_unknown`, `completed`, `failed`, `merged_and_destroyed`). A VM waiting for human input still consumes VM compute hours!

### Exact Exit Code Contract

| Exit Code | Constant | Meaning | Mandatory Agent Action |
| :---: | --- | --- | --- |
| **`0`** | `EXIT_OK` | Command succeeded | Inspect `machine`, `task`, and `data`; proceed to next step. |
| **`1`** | `EXIT_ERROR` | Operational or provider failure | Inspect `errorCode` and `retryable`. Retry with backoff **only** if `retryable: true`; otherwise report `message` and `nextAction` to the human. |
| **`2`** | `EXIT_INTERVENTION` | Human intervention required (`needs_auth`, `waiting_input`, client pairing) | **STOP autonomous retries.** Ask the user to run `poseidon connect <name>` (or follow `nextAction`). Once the user confirms completion, replay the **exact same command and `--request-id`**. |
| **`3`** | `EXIT_CONFLICT` | State or policy conflict (`dirty_since_export`, `export_required`, `idempotency_conflict`, `capability_missing`, `concurrency_limit`, `session_busy`) | **Do NOT blindly retry.** Resolve the underlying conflict (e.g., run `poseidon export <name> --json` for `dirty_since_export`, stop/reconcile another VM for `concurrency_limit`, or inspect conflicting `--request-id`). |
| **`4`** | `EXIT_TIMEOUT` | Local timeout (`wait --timeout` expired while remote turn is still running) | Remote work is **still running** inside the VM. Do **not** resend the prompt; call `poseidon status <name> --json` or `poseidon wait <name> --timeout 5m --json` again. |

---

## 3. Command Cheat Sheet

### Preflight, Budgets & Profiles
```powershell
poseidon doctor --json
poseidon budget --json    # alias: poseidon limits --json
poseidon profile --json   # alias: poseidon profiles --json
```

### Core Task Lifecycle
```powershell
# 1. Resolve commit & inspect excluded dirty/untracked files (no VM created)
poseidon plan <name> --source bundle --base HEAD --size default --ttl 2h --json
# For repos with an accessible Git remote:
poseidon plan <name> --source remote --base HEAD --size default --ttl 2h --auto-destroy-on-merge --json

# 2. Provision VM, initialize worktree, start remote T3 thread (prompt via stdin)
"Fix OAuth token refresh and run the full test suite." | poseidon start --plan <planId> --stdin --request-id <req-01> --json

# 3. Inspect fleet or single session (does NOT wake stopped VMs)
poseidon list --json
poseidon status <name> --json

# 4. Wait for remote turn completion / question / failure
poseidon wait <name> --timeout 5m --json

# 5. Send follow-up instruction to the existing T3 thread
"Also add a regression test for expired refresh tokens." | poseidon send <name> --stdin --request-id <req-02> --json

# 6. Open private local tunnel for T3 Code client / interactive login (human terminal)
poseidon connect <name>

# 7. Export commits + uncommitted patch + untracked manifest into isolated ref & receipt
poseidon export <name> --json

# 8. Suspend (preserves disk when supported), extend TTL, resume, or safely destroy
poseidon stop <name> --json
poseidon extend <name> --ttl 1h --json
poseidon resume <name> --ttl 1h --json
poseidon destroy <name> --confirm <sessionId-or-name> --json

# 9. Preview a remote app port (private by default)
poseidon preview <name> --port 3000 --json
```

### Auto-Destroy-on-Merge & Fleet Reconciliation
```powershell
# Arm auto-destroy during plan or start
poseidon plan <name> --source remote --base HEAD --auto-destroy-on-merge --json

# Detect merged branches/PRs and safely destroy armed sessions
poseidon reconcile --auto-destroy --json
```

### External / Dashboard VM Discovery & Adoption
```powershell
# Scan provider for Managed, OrphanManaged, and External (e.g. Boat Dashboard) VMs
poseidon discover --json

# Bring an externally created or orphaned VM under Poseidon tracking & telemetry
poseidon discover --adopt <vm-id> --as <session-name> --json
```

### Telemetry, Notifications & Olympian Visual Dashboard
```powershell
# Live CPU %, RAM MB/%, Disk MB/%, load avg, uptime, process count, cost & threshold alerts
poseidon metrics --json
poseidon metrics <name> --json

# Herald notification system (Windows toast, terminal bell, webhook, command hook)
poseidon notify test --json
poseidon notify history --json

# Render Aquatic-Olympian Fleet Console HTML (or serve live polling over HTTP)
poseidon dashboard --json
poseidon dashboard --open
poseidon dashboard --serve --port 19090
```

---

## 4. Idempotency & `delivery_unknown` Recovery Protocol

### Idempotent Plans & Request IDs
- **`--plan <planId>`** freezes the resolved `baseCommit`, `sourceMode`, `vmSize`, `ttlSeconds`, and `autoDestroyOnMerge` flag. Even if the local Git branch advances before `start`, the remote sandbox starts from the exact planned commit.
- **`--request-id <id>`** is recorded in Poseidon's idempotency ledger alongside a fingerprint of your command arguments:
  - **Same `--request-id` + same arguments:** Safely recovers an interrupted `start` (looking up the VM by `poseidon.session_id` label so no duplicate VM is ever billed) or resumes after `needs_auth`.
  - **Same `--request-id` + different arguments:** Fails immediately with exit code **`3`** (`idempotency_conflict`).

### Handling `needs_auth` (Exit Code `2`)
```json
{
  "schemaVersion": 1,
  "ok": false,
  "command": "start",
  "exitCode": 2,
  "sessionId": "ps_01",
  "name": "login-fix",
  "provider": "boat",
  "machine": "running",
  "task": "needs_auth",
  "threadId": null,
  "nextAction": "connect",
  "retryable": false
}
```
1. Pause orchestration and tell the human: *"Session `login-fix` needs authentication in the VM. Please run `poseidon connect login-fix`, sign in, and let me know when ready."*
2. After the human confirms, re-run the **exact same `poseidon start --plan <planId> --stdin --request-id <same-id> --json`** with the same prompt. Poseidon reuses the reserved VM and starts (or returns) the thread.

### Handling `delivery_unknown`
If a network drop occurs mid-`send` or mid-`start`, Poseidon cannot prove whether remote T3 received the message and returns `task: "delivery_unknown"` (or `errorCode: "delivery_unknown"`):
1. **Do NOT immediately resend** with a new `--request-id` (that risks duplicate agent turns).
2. Run `poseidon status <name> --json` and inspect `task`, `threadId`, `lastT3ObservedAt`, and `data.lastMessage`.
3. If the remote thread is already `running` or reflects your turn, proceed straight to `poseidon wait <name> --timeout 5m --json`.
4. Only if remote status confirms the message was **never** received should you send a fresh prompt with a new `--request-id`.

---

## 5. Safe `export` + `destroy` Receipt Workflow

Poseidon protects work produced inside remote VMs with tamper-evident export receipts:
1. Ensure the agent turn is idle (`poseidon wait` or `poseidon status` shows `task: "idle"` or `"completed"`).
2. Run `poseidon export <name> --json`:
   - Imports remote commits into a separate local Git ref (`refs/poseidon/<name>`) — **never** mutates your current working branch.
   - Packages any uncommitted diff (including binary patches) and selected untracked files into an export artifact directory.
   - Verifies clean restoration inside a scratch directory and records an `ExportReceipt` (`receiptId`, `remoteHead`, `worktreeDigest`, `verified: true`).
3. To keep the VM disk intact for later follow-up: run `poseidon stop <name> --json`.
4. To permanently delete the VM: run `poseidon destroy <name> --confirm <sessionId-or-name> --json`.
   - If the VM changed after your last export receipt, `destroy` refuses with exit code **`3`** (`dirty_since_export`). Re-run `poseidon export <name> --json` before destroying.

---

## 6. Auto-Destroy-on-Merge (`--auto-destroy-on-merge`)

When running parallel feature branches, eliminate forgotten idle VMs automatically:
1. Plan or start the session with `--auto-destroy-on-merge` (stamps `poseidon.auto_destroy_on_merge=true` on the VM and session record).
2. Periodically run `poseidon reconcile --auto-destroy --json`:
   - Checks Git branch ancestry and GitHub PR merge state (`gh` / remote refs).
   - When a branch is confirmed merged into its target branch, Poseidon records `mergedDetectedAt`, performs final safety verification, destroys the merged VM, and dispatches a notification to the Herald feed.

---

## 7. Discovering & Adopting External / Boat Dashboard VMs

VMs created directly in the Boat Dashboard or orphaned by an interrupted run still consume your account's concurrency cap and credits:
1. Run `poseidon discover --json` to list every remote VM classified as:
   - `managed` — tracked in local `~/.poseidon/index.json`
   - `orphan_managed` — stamped with `poseidon.managed=true` labels but missing from local index
   - `external` — created outside Poseidon (e.g., Boat Dashboard UI)
2. To bring an external or orphaned VM under Poseidon lifecycle, telemetry, and dashboard management:
   ```powershell
   poseidon discover --adopt <vm-id> --as <clean-name> --json
   ```

---

## 8. Live Resource Telemetry, Notifications & Dashboard

- **Telemetry (`poseidon metrics --json`):** Collects per-VM CPU %, 1m/5m/15m load average, RAM used/total MB & %, Disk used/total MB & %, uptime, process count, metered usage seconds, and estimated VM compute cost. Automatically flags threshold breaches (defaults: CPU `>= 90%`, RAM `>= 85%`, Disk `>= 85%`) and appends sparkline samples to `metricsHistory`.
- **Notifications (`poseidon notify`):** Dispatches structured alerts across Windows toast notifications, terminal bell, optional webhooks, and command hooks for `turn_completed`, `needs_auth`, `resource_alert`, `ttl_warning`, `external_vm_detected`, and `merged_and_destroyed`.
- **Olympian Visual Dashboard (`poseidon dashboard`):** Generates a zero-CDN, single-file Aquatic-Olympian HTML5 control sanctuary (`Fleet Sanctuary`, `Uncharted Waters`, `Olympian Telemetry` with radial gauges & sparklines, and `Herald Feed`). Run `poseidon dashboard --serve` for live 5-second `/api/snapshot` HTTP polling, or open the static snapshot file directly offline.
