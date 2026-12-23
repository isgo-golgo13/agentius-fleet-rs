# agentius-fleet-rs

A reference project structure for a **fleet of AI agents in Rust**, built on
[Rig](https://rig.rs). The example domain is supply chain and logistics:
seven agents, one supervisor, one cockpit.

It reuses the single-agent structure from `agentius-rs` unchanged as a
shared **chassis**, adds four fleet crates, and shrinks each agent to a thin
crate that holds only what makes it different.

Source-available for study. Production or commercial use requires a license;
see [LICENSE](LICENSE).

## Status: iteration 1

| | |
|---|---|
| Works now | Seven agents boot as Rig agents on a shared chassis; registry, in-process bus, orchestrator with delegation and an approval gate; HTTP API; cockpit |
| Proven end to end | Four event types run through the real agents and produce the expected task trees |
| Left for iteration 2 | Each agent's own work (the model calls), the networked bus (Cap'n Proto over QUIC), carrying out an approved action, a shared blackboard on TiKV, Kubernetes package |

In this iteration an agent answers a task with the **shape** of its decision:
whom it brings in, or that it needs approval. Work it recognises but does not
perform yet is reported as `deferred`, never faked.

## Structure

```
agentius-fleet-rs/
├── Cargo.toml            # one workspace, pinned dependency versions, lints
├── Makefile              # touch build check test fmt clippy clean ui dev serve deploy
├── containers/           # Containerfile (Podman), build context is the repo root
├── deploy/               # fly.toml, fly.test.toml, kubernetes/ (reserved)
├── schemas/              # *.capnp: fleet bus messages, service calls
├── crates/               # CHASSIS: the single-agent template, unchanged
│   ├── agent-core
│   ├── agent-macros
│   ├── agent-skills
│   ├── agent-tools
│   ├── agent-mcp
│   ├── agent-memory      # TiKV, short-term and long-term
│   ├── agent-data        # ScyllaDB, Postgres
│   ├── agent-rag
│   ├── agent-objects
│   ├── agent-a2a
│   ├── agent-runtime
│   ├── fleet-domain        # Sku, Lane, Shipment, PurchaseOrder, events, tasks
│   ├── fleet-bus           # the agent contract, the agent core, in-process bus
│   ├── fleet-registry      # who has which capability; cards; health
│   ├── fleet-orchestrator  # supervisor: route, delegate, track, gate approvals
│   ├── fleet-server        # Axum: API, cards, serves the deck (binary: fleet)
│   └── fleet-frontend      # Leptos CSR fleet cockpit
└── agents/
    ├── demand-forecast/
    │   ├── Cargo.toml
    │   ├── agent-card.toml
    │   ├── skills/*.toml
    │   └── src/            # lib.rs, main.rs, tools/
    ├── inventory/
    ├── procurement/
    ├── routing/
    ├── carrier-tracking/
    ├── customs/
    └── exceptions/
```

## The rules

1. **An agent crate holds four things only**: its card, its skills, the
   services it calls (`src/tools/`), and how it answers a task. Everything
   else comes from the chassis. Code copied between two agents belongs in
   `crates/`.
2. **Agents never depend on each other's crates.** They share the types in
   `fleet-domain` and talk through `fleet-bus`. Cargo enforces the boundary.
3. **Each agent is a library plus a thin `main.rs`.** The same library builds
   into the all-in-one `fleet` binary and into its own binary. How the fleet
   is cut into processes is a deployment decision, not a code change.
4. **The orchestrator never names an agent.** It asks the registry who has a
   capability. One agent per capability; a second claim is refused at boot.
5. **Delegation is finite.** A depth limit, and one task per capability per
   event, so two agents that ask for each other cannot loop.
6. **Spending needs a gate.** Procurement never acts on its own: its task
   parks at `awaiting_approval` until a human decides in the cockpit.

## How work flows

```
event -> orchestrator -> registry: who can?  -> bus -> agent
                              ^                          |
                              └──── delegated / needs approval / deferred
```

What the four sample events produce today:

| Event | Task tree |
|---|---|
| stock low | inventory -> procurement (awaiting approval) |
| demand spike | demand-forecast -> inventory -> procurement (awaiting approval) |
| shipment delayed | exceptions -> routing (deferred), inventory (deferred) |
| customs hold | exceptions -> customs (deferred) |

## The agents

| Agent | Capability | Skill | Calls |
|---|---|---|---|
| `demand-forecast` | predict demand | forecast-demand | sales-history |
| `inventory` | protect stock cover | stock-check | wms |
| `procurement` | buy stock (approval required) | raise-purchase-order | erp |
| `routing` | choose and change routes | reroute-shipment | tms |
| `carrier-tracking` | follow shipments | track-shipment | carrier-api |
| `customs` | clear borders | clear-customs | customs-broker |
| `exceptions` | triage what went wrong | resolve-exception | the clock |

Each agent's card and skills are validated when it boots and are compiled
into its binary. A bad file stops the fleet with the agent named.

## Quick start

```
make dev
```

This starts the fleet on `:8080` and the cockpit with hot reload on `:8081`.
Open the TASKS page and press an INJECT button to send a sample event; the
task tree appears, and a procurement task carries APPROVE and REJECT buttons.

With no settings every agent uses a local Ollama daemon and the `qwen3`
model. Copy `dot.env.template` to `.env` to change that or to connect TiKV.

One agent can also run alone:

```
cargo run -p inventory-agent
```

| Verb | Does |
|---|---|
| `make dev` | fleet (debug) + cockpit with hot reload; one Ctrl-C stops both |
| `make serve` | full release build, then the same pair |
| `make build` | release build: fleet binary, agent binaries, cockpit |
| `make ui` | the cockpit alone |
| `make check` / `test` / `fmt` / `clippy` | the usual |
| `make deploy` | deploy to fly.io with `deploy/fly.toml` |

### API

| Route | Purpose |
|---|---|
| `GET /healthz` | liveness |
| `GET /api/fleet` | roster: agents, skills, tools, health |
| `POST /api/events` | inject an event; returns the task tree it produced |
| `GET /api/tasks` | every task |
| `POST /api/approvals/{task}` | `{ "approved": true }` |
| `GET /agents/{agent}/.well-known/agent-card.json` | the agent's A2A card |
| `POST /agents/{agent}/a2a` | the agent's A2A endpoint (methods answer "not supported yet") |

## The same project in Python

For comparison, this is the usual layout of the same fleet in a Python
codebase. An orchestration framework drives the agents; PyTorch sits where a
local model is served or fine-tuned, and PyTorch Ignite drives fine-tuning
and evaluation loops.

```
agentius-fleet-py/
├── pyproject.toml
├── Makefile
├── containers/
├── deploy/
├── web/                          # TypeScript/React UI, separate toolchain
└── src/fleet/
    ├── common/                   # the "chassis": shared by import, by convention
    │   ├── core/                 # pydantic models, Protocol classes
    │   ├── skills/               # SKILL.md loader
    │   ├── tools/                # @tool-decorated functions
    │   ├── memory/  data/  rag/  objects/  a2a/
    │   └── runtime/              # agent loop; local model on PyTorch + transformers
    ├── domain/                   # pydantic: Sku, Shipment, PurchaseOrder, events
    ├── bus/                      # message queue client
    ├── registry/                 # agent discovery
    ├── orchestrator/             # supervisor graph (LangGraph, AutoGen, CrewAI)
    ├── server/                   # FastAPI + uvicorn
    ├── training/                 # PyTorch Ignite: Engine, handlers, evaluators
    └── agents/
        ├── inventory/
        │   ├── agent.py
        │   ├── agent_card.json
        │   └── skills/stock-check/SKILL.md   # prose with a YAML header
        ├── procurement/
        └── ...
```

| Concern | Python project | This repository |
|---|---|---|
| Skill definition | `SKILL.md`: free text, read at run time | `skills/*.toml` -> `SkillSpec` -> `Skill`, rejected at boot if wrong |
| Agents isolated from each other | convention: "do not import across `agents/`" | separate crates; a cross-agent import does not compile |
| Shared chassis | a `common/` package, imported freely | `crates/`, with a fixed dependency direction |
| Messages between agents | dicts or pydantic models, validated on receipt | one `fleet-domain` crate compiled by every agent, the server and the cockpit |
| One process or many | usually fixed by the framework | library per agent; `fleet` binary or one binary per agent |
| Approval gate | a prompt instruction or a framework interrupt | a task state the orchestrator enforces in code |
| Delegation loops | recursion limits in the framework | depth limit and one task per capability per event |
| Fine-tuning a local model | PyTorch Ignite `Engine` in `training/` | out of scope here; see `agentius-dnn-rl-rs` for the Burn training stack |
| Packaging | interpreter + virtualenv + wheels per service | one static binary |

## What was verified

Built and checked on Linux with Rust 1.97.0. Rig 0.47 declares 1.97.1 as its
minimum, so the version gate was bypassed here (`--ignore-rust-version`); on
1.97.1 or newer no flag is needed.

- `cargo check`, `cargo clippy -D warnings` and `cargo test` pass for the
  workspace: all 17 crates under `crates/` and all 7 agents.
- The `fleet` binary was built and run. The roster listed seven agents, each
  assembled as a Rig agent; the four sample events produced the task trees in
  the table above; approval, double approval, and unknown-task requests
  returned 200, 409 and 404; agent cards were served.
- The orchestrator's tests cover the approval gate, circular delegation, a
  missing agent and an unreachable agent.
- Both Cap'n Proto schemas parse with the Cap'n Proto compiler library.

Not verified here, because the tools or services were not available:

- The cockpit's wasm build (`trunk build`). It was type-checked for the host target only.
- The container build and the fly.io deploy.
- A model call. No agent calls its model in this iteration, and no Ollama
  daemon was available.
- A live TiKV connection.

## Conventions

- No `unwrap`, `expect` or `panic!` outside tests; `unsafe` is forbidden. Both
  are enforced by workspace lints.
- One `thiserror` enum per crate; `anyhow` only in the server binary.
- Dotfiles ship as `dot.gitignore`, `dot.env.template` and
  `containers/dot.containerignore`; rename them after copying.
