# Forma Documentation

Forma (`v0.4.2`) is a headless, pure-Rust 3D polyhedral modeling engine built for AI agents, CI pipelines, and developers. It runs through a native CLI (`forma`), a zero-dependency npm WASM package (`forma-3d`), an MCP stdio server (`forma-mcp` / `forma-3d-mcp`), and an opt-in HTTP microservice (`forma-server`).

![Forma system overview](walkthrough/cards/overview.png)

## Choose a starting point

| If you want to... | Start here |
| --- | --- |
| Build and verify your first 3D part from scratch | [Tutorial: Build your first watertight part](tutorials/first-part.md) |
| Connect Claude Code, Cursor, Codex, or a local LLM | [How to connect AI agents (MCP, CLI, and GBNF)](how-to/connect-ai-agents.md) |
| Generate 3D meshes or renders inside Node.js / TypeScript | [How to embed forma-3d in JavaScript and TypeScript](how-to/embed-wasm-js.md) |
| Run Forma as a sandboxed HTTP microservice or container | [How to deploy forma-server over HTTP and Docker](how-to/deploy-http-server.md) |
| Model in millimeters/inches or clean up existing meshes | [How to work with units and process existing meshes](how-to/units-and-mesh-processing.md) |
| Look up CLI flags, exit codes, and native vs WASM parity | [Reference: CLI (forma and forma-3d)](reference/cli.md) |
| Look up Forma-Pipe, Forma-DSL, spec topics, and formats | [Reference: Language, units, and formats](reference/language-and-formats.md) |
| Look up MCP tool schemas, JS/TS API, and HTTP endpoints | [Reference: MCP, JS/TS, and HTTP APIs](reference/apis.md) |
| Understand why Forma uses polyhedral invariants and strict budgets | [Explanation: Why Forma exists](explanation/why-forma.md) |
| Understand the 6-crate workspace and transactional kernel | [Explanation: Architecture](explanation/architecture.md) |
| Explore the system visually across four architecture diagrams | [Visual walkthrough (Isodia cards and manifest)](walkthrough/README.md) |

## Agent entry points

These root files are packaged inside the `forma-3d` npm tarball and tuned for coding agents:

- [`SKILL.md`](../SKILL.md): Drop-in agent skill with four smoke-tested Forma-Pipe recipes.
- [`AGENTS.md`](../AGENTS.md): Compact agent workflow rules and CLI/MCP invocation guide.
- [`llms.txt`](../llms.txt): Concise machine-readable repository index.
- [`grammar/forma_pipe.gbnf`](../grammar/forma_pipe.gbnf): Formal GBNF grammar for constrained local-LLM decoding.

## Contributor docs and blueprints

- [`CONTRIBUTING.md`](../CONTRIBUTING.md): Hard budgets for binary size, MCP tokens, strict manifoldness, and opt-in crates.
- [`ROADMAP.md`](../ROADMAP.md): Project roadmap and milestone status.
- [`contribute/README.md`](../contribute/README.md): Design blueprints for planned opt-in addons (`forma-print`, `forma-ue`, craftsmanship, retopology feasibility).

## Archived benchmark and engineering reports

Historical phase reports and verification records remain at their original paths:

- [Extended Benchmark Report (12 models across 10 labs)](EXTENDED_BENCHMARK_REPORT.md)
- [Independent Automated Verification Report](VERIFICATION_REPORT.md)
- [Phase 1.1: Blender 5.3 Architecture Audit](PHASE1_ARCHITECTURE_AUDIT.md)
- [Phase 1.2: Headless Blender Baseline Report](PHASE1_BASELINE_REPORT.md)
- [Phase 2.4: Command Language Ablation](PHASE2_LANGUAGE_ABLATION.md)
- [Autoresearch Hill-Climb Log](AUTORESEARCH_HILLCLIMB.md)
- [Interactive HTML Showcase (`docs/showcase.html`)](showcase.html)
