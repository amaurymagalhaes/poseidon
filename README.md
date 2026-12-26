<p align="center">
  <img src="assets/icon.svg" width="84" height="84" alt="Poseidon Trident Emblem">
</p>

<h1 align="center">Ψ POSEIDON</h1>

<p align="center">
  <strong>Olympian Remote Worktree Sandbox Orchestrator for T3 Code & AI Agents</strong><br>
  Written in pure <a href="https://github.com/anomalyco/blood">Blood</a> · Zero <code>unsafe</code> · Native Windows & POSIX CLI · Primary <a href="https://boat.dev">Boat</a> support
</p>

---

> **Your computer handles the interface. The VM handles the heavy work.**  
> Each T3 Code task gets its own isolated remote VM, Git worktree, dependencies, ports, and compute budget—orchestrated through a single-object `--json` CLI contract for AI agents and an **Aquatic-Olympian** visual console for humans.

## Highlights

- **Isolated VM per T3 Code Worktree**: Provisions a dedicated remote sandbox (Boat primary, Docker portable adapter with capability gating), ships the repository (`--source remote` or `--source bundle` for repos without a remote), bootstraps a non-root loopback T3 server (`127.0.0.1`), and launches a T3 thread on a dedicated worktree branch.
- **Agent-First `--json` Contract**: Every command emits a single valid `schemaVersion: 1` JSON object on `stdout`, diagnostics on `stderr`, zero blocking prompts, strict exit codes (`0` OK, `1` Error, `2` Intervention / `needs_auth`, `3` Conflict / `dirty_since_export`, `4` Timeout), idempotency keys (`--request-id`), lost-create VM label reconciliation, and `delivery_unknown` protection.
- **Auto-Destroy on Merge (`--auto-destroy-on-merge` & `poseidon reconcile`)**: Automatically detects when a session's branch or GitHub PR has merged into the target branch, verifies no unexported post-merge work would be lost, destroys the remote VM, frees the concurrency slot, and dispatches a notification.
- **External / Dashboard VM Detection (`poseidon discover`)**: Scans remote providers and classifies every sandbox into `Managed` (Poseidon-tracked), `OrphanManaged` (labeled by Poseidon elsewhere or after an interrupted create), and `External` (created directly in the Boat dashboard or another tool)—with safe `--adopt` onboarding that never touches disk or credentials.
- **Live CPU / Memory / Disk Telemetry (`poseidon metrics`)**: Samples live VM CPU %, load averages, memory, disk, process count, uptime, and compute burn rate (without waking stopped VMs!), stores rolling history for Unicode sparklines (`▁▂▃▄▅▆▇█`), and triggers threshold alerts.
- **Multi-Channel Notifications (`poseidon notify`)**: Native Windows 10/11 WinRT Toast notifications, macOS `osascript`, Linux `notify-send`, Discord/Slack/generic JSON webhooks, terminal BEL/OSC alerts, custom command hooks, and persistent notification history.
- **Aquatic-Olympian Design System**: Deep abyssal ocean (`#050E17`), Aegean cyan (`#22D3EE`), seafoam teal (`#14B8A6`), Olympian gilded gold (`#D4AF37`), and Doric marble ivory (`#F4EFE6`) across the CLI, SVG emblem (`assets/icon.svg`), and self-contained live HTML Control Sanctuary (`poseidon dashboard [--serve]`).

---

## Quickstart

### Build from Source (Windows x64)

Requires [Blood `v0.0.23+`](https://github.com/anomalyco/blood), LLVM (`clang`/`lld-link`), and Visual Studio 2022 C++ Build Tools + Windows SDK:

```powershell
pwsh -File scripts/build.ps1
```

This runs `blood check`, `blood test` (64 native unit + end-to-end tests), and compiles the native release binary to `target/poseidon.exe`.

### Core Agent & Human Workflow

```powershell
# 1. Verify Git, Boat, T3, provider limits, and local state
poseidon doctor --json

# 2. Plan a task (no VM created, lists excluded dirty/untracked files & cost estimate)
$plan = poseidon plan auth --source bundle --base HEAD --size default --ttl 2h --auto-destroy-on-merge --json | ConvertFrom-Json

# 3. Provision VM, sync repo, bootstrap T3, and start agent thread idempotently
"Implement OAuth2 login and add tests." | poseidon start --plan $plan.data.planId --stdin --request-id auth-01 --json

# 4. Open private loopback tunnel to inspect/approve/pair in T3 Code
poseidon connect auth

# 5. Wait for completion, inspect CPU/RAM/Disk metrics, and export verified changes
poseidon wait auth --timeout 5m --json
poseidon status auth --metrics --json
poseidon export auth --json

# 6. Pause billing (disk preserved) or auto-destroy after branch/PR merges
poseidon stop auth --json
poseidon reconcile --auto-destroy --json
```

### External VM Discovery, Monitoring, Notifications & Dashboard

```powershell
# Detect VMs created outside Poseidon (e.g., Boat dashboard) and optionally adopt them
poseidon discover --json
poseidon discover --adopt bx_1234abcd --as manual-box --json

# Live CPU / Memory / Disk telemetry across managed or all remote VMs
poseidon metrics --all --json

# Configure & test Windows Toast / Webhook / Hook notifications
poseidon notify config --desktop --bell --webhook https://hooks.example/poseidon
poseidon notify test --json

# Generate or serve the Aquatic-Olympian Control Sanctuary locally on 127.0.0.1
poseidon dashboard --out poseidon-olympus.html --json
poseidon dashboard --serve --port 19090
```

---

## Architecture

| Module | File(s) | Responsibility |
| --- | --- | --- |
| **Domain & Seams** | [types.blood](src/types.blood), [util.blood](src/util.blood), [services.blood](src/services.blood) | Canonical JSON models, exit codes, durations/hashing, and typed Blood effect services (`ProviderService`, `GitService`, `NotifyService`) |
| **Store & Budget** | [store.blood](src/store.blood), [budget.blood](src/budget.blood) | Atomic JSON index (`write_atomic`), per-session exclusive file locks, port allocator, idempotency ledger, Olympian profiles, concurrency & cost guardrails |
| **Providers** | [provider_boat.blood](src/provider_boat.blood), [provider_docker.blood](src/provider_docker.blood), [provider_mock.blood](src/provider_mock.blood) | Primary Boat adapter (`--no-env`, labels, limits, usage, forward, host), portable Docker adapter with capability enforcement, external VM classifier, deterministic mock layer |
| **Workspace & Merge** | [workspace.blood](src/workspace.blood), [merge.blood](src/merge.blood) | Git bundle/remote shipping, isolated-ref export (`refs/poseidon/...`), binary patch scratch verification, post-export drift guard, Git + GitHub PR auto-destroy-on-merge engine |
| **T3 & Telemetry** | [t3_remote.blood](src/t3_remote.blood), [metrics.blood](src/metrics.blood) | Remote T3 version check, loopback `t3 serve`, worktree thread lifecycle, `needs_auth` & `delivery_unknown` handling, non-waking CPU/RAM/Disk collector & sparklines |
| **Notify & Theme** | [notify.blood](src/notify.blood), [theme.blood](src/theme.blood) | Windows WinRT Toast / macOS / Linux / Webhook / BEL / Hook notifications and Aquatic-Olympian ANSI terminal renderer |
| **Dashboard** | [dashboard.blood](src/dashboard.blood), [dashboard_server.blood](src/dashboard_server.blood) | Self-contained Aquatic-Olympian HTML5 Control Sanctuary + zero-dependency `127.0.0.1` loopback HTTP server |
| **Orchestrator & CLI** | [orchestrator.blood](src/orchestrator.blood), [cli.blood](src/cli.blood), [main.blood](src/main.blood) | End-to-end command coordinator, CLI parser, `--json` contract & exit code dispatch |
| **Agent Ecosystem** | [SKILL.md](skills/poseidon/SKILL.md), [t3.json](t3.json), [PLANO.md](PLANO.md) | Ready-to-use Agent Skill for Codex/Claude/Antigravity, T3 Code quick actions, and architectural specification |

## License

MIT
