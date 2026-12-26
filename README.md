<p align="center">
  <img src="assets/icon.svg" width="84" height="84" alt="Poseidon Trident Emblem">
</p>

<h1 align="center">Ψ POSEIDON</h1>

<p align="center">
  <strong>Olympian Remote Worktree Sandbox Orchestrator for T3 Code &amp; AI Agents</strong><br>
  Written in pure <a href="https://github.com/anomalyco/blood">Blood</a> · Zero <code>unsafe</code> · Native Windows &amp; POSIX CLI · Primary <a href="https://boat.dev">Boat</a> + Portable Docker &amp; SSH/VPS Support
</p>

<p align="center">
  <a href="https://github.com/amaurymagalhaes/poseidon/actions/workflows/ci.yml"><img src="https://github.com/amaurymagalhaes/poseidon/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/version-v0.4.0-D4AF37" alt="v0.4.0">
  <img src="https://img.shields.io/badge/lang-Blood%20v0.0.23-22D3EE" alt="Blood v0.0.23">
</p>

---

> **Your computer handles the interface. The VM handles the heavy work.**  
> Each T3 Code task gets its own isolated remote VM, Git worktree, dependencies, ports, and compute budget—orchestrated through a single-object `--json` CLI contract for AI agents and an **Aquatic-Olympian** visual console for humans.

## Highlights

- **Native Windows Desktop App (`PoseidonDesktop.exe`)**: True Win32 + WebView2 native desktop window (`desktop/`, zero Electron, dark abyssal ocean Windows 11 titlebar `#050E17`, gilded gold border, embedded Trident icon, automatic pure-Blood `poseidon.exe` sidecar lifecycle) backed by a CSRF-protected `127.0.0.1` Blood control-plane API—create/plan/start VMs, connect T3 tunnels, send prompts, export Git refs, stop/resume/extend/destroy VMs, adopt external Boat dashboard VMs, trigger live CPU/RAM/Disk probes, save/share snapshots, compose & run Batch DAG waves, tune budget/notification guardrails, and run `doctor` with one click. Install to Desktop & Start Menu via `pwsh -File scripts/install-app.ps1 -LaunchNow`.
- **Isolated VM per T3 Code Worktree**: Provisions a dedicated remote sandbox (**Boat** primary, plus portable **Docker** and **OpenSSH/VPS** adapters with explicit capability gating), ships the repository (`--source remote` or `--source bundle` for repos without a remote), bootstraps a non-root loopback T3 server (`127.0.0.1`), and launches a T3 thread on a dedicated worktree branch.
- **Snapshots & Warm-Start Provisioning (`poseidon snapshot`, `--from`)**: Save golden pre-authenticated/pre-built VM snapshots (`save`, `list`, `share`, `rm`) and launch new tasks warm-started via `poseidon plan --from <snapshot-or-share-code>` or `poseidon start --from <snap>`.
- **Multi-Task Batch DAG Scheduler (`poseidon batch` / `poseidon queue`)**: Orchestrate dependency-ordered parallel waves of agent VMs from a JSON manifest (`init`, `plan`, `run`, `status`, `list`) with Kahn's topological sort, cycle detection (`dag_cycle`), shared base-commit anchoring, concurrency chunking, `--auto-export`, `--auto-stop`, and upstream failure blocking so doomed VMs are never provisioned.
- **Continuous Fleet Guardian (`poseidon watch` & `metrics --watch`)**: Periodically reconciles merged VMs for auto-destroy, detects newly spun-up external VMs, samples CPU/RAM/Disk sparklines, and dispatches deduplicated cooldown-guarded alerts.
- **Agent-First `--json` Contract**: Every command emits a single valid `schemaVersion: 1` JSON object on `stdout`, diagnostics on `stderr`, zero blocking prompts, strict exit codes (`0` OK, `1` Error, `2` Intervention / `needs_auth`, `3` Conflict / `dirty_since_export`, `4` Timeout), idempotency keys (`--request-id`), lost-create VM label reconciliation, and `delivery_unknown` protection.
- **Auto-Destroy on Merge (`--auto-destroy-on-merge` & `poseidon reconcile`)**: Automatically detects when a session's branch or GitHub PR has merged into the target branch, verifies no unexported post-merge work would be lost, destroys the remote VM, frees the concurrency slot, and dispatches a notification.
- **External / Dashboard VM Detection (`poseidon discover`)**: Scans remote providers and classifies every sandbox into `Managed` (Poseidon-tracked), `OrphanManaged` (labeled by Poseidon elsewhere or after an interrupted create), and `External` (created directly in the Boat dashboard or another tool)—with safe `--adopt` onboarding that never touches disk or credentials.
- **Live CPU / Memory / Disk Telemetry (`poseidon metrics`)**: Samples live VM CPU %, load averages, memory, disk, process count, uptime, and compute burn rate (without waking stopped VMs!), stores rolling history for Unicode sparklines (`▁▂▃▄▅▆▇█`), and triggers threshold alerts.
- **Multi-Channel Notifications (`poseidon notify`)**: Native Windows 10/11 WinRT Toast notifications (Base64-safe), macOS `osascript`, Linux `notify-send`, Discord/Slack/generic JSON webhooks, terminal BEL/OSC alerts, custom command hooks, and persistent notification history.
- **Aquatic-Olympian Design System**: Deep abyssal ocean (`#050E17`), Aegean cyan (`#22D3EE`), seafoam teal (`#14B8A6`), Olympian gilded gold (`#D4AF37`), and Doric marble ivory (`#F4EFE6`) across the CLI, SVG emblem (`assets/icon.svg`), and 5-tab live HTML Control Sanctuary (`poseidon dashboard [--serve]`, including **Waves & Snapshots**).

---

## Quickstart

### Build from Source (Windows x64)

Requires [Blood `v0.0.23+`](https://github.com/anomalyco/blood), LLVM (`clang`/`lld-link`), and Visual Studio 2022 C++ Build Tools + Windows SDK:

```powershell
pwsh -File scripts/build.ps1 -SkipLint
```

This runs `blood check`, `blood test` (100+ native unit, conformance, security, and end-to-end tests), and compiles the native release binary to `target/poseidon.exe`. Continuous verification on both Linux x64 and Windows x64 runs via [ci.yml](.github/workflows/ci.yml).

### Native Desktop App (Win32 + WebView2 — v0.4.0)

```powershell
# Build & install PoseidonDesktop.exe + Desktop/Start Menu shortcuts and launch immediately
pwsh -File scripts/install-app.ps1 -LaunchNow

# Or launch directly from the repo after building desktop/
.\desktop\target\release\PoseidonDesktop.exe
```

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

### Snapshots, Multi-Task Batch DAGs, SSH/VPS Provider & Fleet Watch (v0.2.0)

```powershell
# Save and warm-start from a reusable VM snapshot
poseidon snapshot save auth --name warm-auth --exact --json
poseidon snapshot share warm-auth --json
poseidon plan auth-v2 --from warm-auth --json

# Orchestrate a dependency-ordered DAG of parallel agent VMs
poseidon batch init --out wave.json --name sprint-wave
poseidon batch plan wave.json --concurrency 2 --json
poseidon batch run wave.json --concurrency 2 --auto-export --auto-stop --json
poseidon batch status sprint-wave --json

# Run portable isolated worktrees over OpenSSH on any Linux VPS or Tailscale host
$env:POSEIDON_SSH_HOST = "dev-vps.tailnet.ts.net"
$env:POSEIDON_SSH_USER = "ubuntu"
poseidon doctor --provider ssh --json
poseidon plan vps-task --provider ssh --source bundle --json

# Continuous Fleet Guardian (or bounded ticks for agents/cron)
poseidon watch --interval 30s --auto-destroy
poseidon watch --max-ticks 1 --no-notify --json
poseidon metrics --watch --interval 10s --max-ticks 3 --json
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
| **Providers** | [provider_boat.blood](src/provider_boat.blood), [provider_docker.blood](src/provider_docker.blood), [provider_ssh.blood](src/provider_ssh.blood), [provider_mock.blood](src/provider_mock.blood) | Primary Boat adapter (`--no-env`, labels, snapshots, limits, usage, forward, host), portable Docker &amp; OpenSSH/VPS adapters with cross-provider conformance gating, external VM classifier, deterministic mock layer |
| **Batch DAG** | [batch.blood](src/batch.blood) | Topological wave scheduler (Kahn's algorithm), cycle/duplicate validation, concurrency chunking, cost estimation, and upstream failure blocking |
| **Workspace & Merge** | [workspace.blood](src/workspace.blood), [merge.blood](src/merge.blood) | Git bundle/remote shipping, isolated-ref export (`refs/poseidon/...`), binary patch scratch verification, post-export drift guard, Git + GitHub PR auto-destroy-on-merge engine |
| **T3 & Telemetry** | [t3_remote.blood](src/t3_remote.blood), [metrics.blood](src/metrics.blood) | Remote T3 version check, loopback `t3 serve`, worktree thread lifecycle, `needs_auth` & `delivery_unknown` handling, non-waking CPU/RAM/Disk collector & sparklines |
| **Notify & Theme** | [notify.blood](src/notify.blood), [theme.blood](src/theme.blood) | Windows WinRT Toast / macOS / Linux / Webhook / BEL / Hook notifications and Aquatic-Olympian ANSI terminal renderer |
| **Native Desktop App** | [desktop/](desktop/src/main.rs), [dashboard.blood](src/dashboard.blood), [dashboard_server.blood](src/dashboard_server.blood), [app_api.blood](src/app_api.blood), [install-app.ps1](scripts/install-app.ps1) | Native Win32/WebView2 desktop app (`PoseidonDesktop.exe`, dark ocean titlebar, Trident icon, Blood sidecar), 6-tab Aquatic-Olympian interactive UI, CSRF-protected `127.0.0.1` HTTP/1.1 control plane, and Windows installer |
| **Orchestrator & CLI** | [orchestrator.blood](src/orchestrator.blood), [cli.blood](src/cli.blood), [main.blood](src/main.blood) | End-to-end command coordinator, CLI parser, `--json` contract & exit code dispatch |
| **Agent Ecosystem** | [SKILL.md](skills/poseidon/SKILL.md), [t3.json](t3.json), [PLANO.md](PLANO.md) | Ready-to-use Agent Skill for Codex/Claude/Antigravity, T3 Code quick actions, and architectural specification |

## License

MIT
