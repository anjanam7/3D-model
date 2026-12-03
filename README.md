# Forma

**A headless, pure-Rust 3D polyhedral modeling engine built for AI agents.**

Write concise pipeline scripts (`Forma-Pipe`), enforce strict watertight manifold invariants (`WT=ok NM=0`) with `O(1)` transactional rollback, render 4-view PNG previews and 3-view SVG blueprints with zero GPU, and export unit-aware `.glb`, `.step`, `.3mf`, `.stl`, and `.obj` files.

- **Zero-install npm / WASM (`forma-3d`)**: `~0.8 MB` WebAssembly binary, zero runtime dependencies, Node.js `>=18`.
- **Native Rust core (`forma`, `forma-mcp`)**: `~1.7-1.8 MB` stripped release binaries, sub-millisecond evaluation, optional `.blend` bridge.
- **Agent-native MCP (`forma-mcp` / `forma-3d-mcp`)**: 4 tools (`eval`, `inspect`, `tx`, `export`) in `789` `o200k` tokens plus on-demand `inspect(topic)` specs and GBNF grammar.
- **Opt-in HTTP microservice (`forma-server`)**: zero-dependency multi-threaded HTTP/1.1 worker and `FROM scratch` Docker image with host filesystem access disabled.

![Forma showcase](assets/readme_hero.png)

## Quickstart (zero install)

Run a strictly watertight part directly from your terminal with Node.js `>=18`:

```bash
npx -y forma-3d eval --out flange.glb --render flange.png --draw flange.svg <<'EOF'
flange = box(4, 2, 0.4)
  | cut(cyl(0.5, 1.0))
  | cut(cyl(0.2, 1.0), at=[(-1.4,-0.5,0), (-1.4,0.5,0), (1.4,-0.5,0), (1.4,0.5,0)])
  | bevel(vertical, 0.12)
  | mat("steel", color=(0.55, 0.68, 0.85), metallic=0.9, roughness=0.25)
EOF
```

Expected output confirms `WT=ok NM=0 B=0` and writes `flange.glb`, `flange.png`, and `flange.svg`.

Prefer native Rust binaries? Build the default workspace (`forma` and `forma-mcp`):

```bash
cargo build --release
```

## Documentation

Start from the [documentation hub](docs/README.md) or jump directly to what you need:

| Goal | Guide |
| --- | --- |
| Learn Forma step by step from zero context | [Tutorial: Build your first watertight 3D part](docs/tutorials/first-part.md) |
| Connect Claude Code, Cursor, Codex, or local LLMs | [How to connect AI agents (MCP, CLI, and GBNF)](docs/how-to/connect-ai-agents.md) |
| Embed `forma-3d` in Node.js or TypeScript | [How to embed forma-3d in JavaScript and TypeScript](docs/how-to/embed-wasm-js.md) |
| Run `forma-server` over HTTP or Docker | [How to deploy forma-server over HTTP and Docker](docs/how-to/deploy-http-server.md) |
| Model in `mm`/`in` or heal and decimate meshes | [How to work with units and process existing meshes](docs/how-to/units-and-mesh-processing.md) |
| Look up CLI flags, exit codes, and native vs WASM parity | [Reference: CLI (forma and forma-3d)](docs/reference/cli.md) |
| Look up `Forma-Pipe`, `Forma-DSL`, units, and formats | [Reference: Language, units, and formats](docs/reference/language-and-formats.md) |
| Look up MCP schemas, JS/TS API, and HTTP endpoints | [Reference: MCP, JS/TS, and HTTP APIs](docs/reference/apis.md) |
| Understand the design rationale and strict budgets | [Explanation: Why Forma exists](docs/explanation/why-forma.md) |
| Understand the 6-crate workspace and kernel flow | [Explanation: Architecture](docs/explanation/architecture.md) |
| Browse the 4-view isometric architecture diagrams | [Visual walkthrough](docs/walkthrough/README.md) |

## For AI agents

- Drop [`SKILL.md`](SKILL.md) into your coding agent for four smoke-tested `Forma-Pipe` recipes.
- Use [`AGENTS.md`](AGENTS.md) and [`llms.txt`](llms.txt) for compact repository rules and index links.
- Add `forma-3d-mcp` over stdio MCP (`npx -y -p forma-3d forma-3d-mcp`) or export the formal GBNF grammar via `npx forma-3d spec --gbnf`.

## Benchmark highlights

Evaluated head-to-head against stock headless Blender 5.3.0 (`bpy`) with independent `trimesh` + `scipy` geometry verification (`docs/EXTENDED_BENCHMARK_REPORT.md` and `docs/VERIFICATION_REPORT.md`):

![12-Model Benchmark Results: Forma vs Stock Blender 5.3](assets/readme_benchmarks.png)

| Metric | Stock headless Blender 5.3 (`bpy`) | Forma (`Forma-Pipe`) |
| --- | --- | --- |
| 12-model cross-lab Pass@1 / Pass@3 (67 paired trials) | `55.2%` / `79.1%` | `67.2%` / `95.5%` |
| 12-model completion tokens (total across 67 trials) | `294,661` | `84,551` (`3.49x` fewer) |
| 12-task suite median code tokens (`o200k`, 144 trials) | `644` | `115` (`5.60x` shorter) |
| 12-task suite mean Volumetric IoU | `0.8421` | `0.9814` |
| 12 canonical meshes (build + `.glb`) | `~15,600 ms` | `61.2 ms` (`5.1 ms/mesh`, `12/12 WT=ok NM=0`) |
| Fuzz and determinism | N/A | `11,000` ops in `2.46 s`, `0` panics, `0` NaNs |

Full per-model tables, reasoning-effort scaling, and verification gates live in the [Extended Benchmark Report](docs/EXTENDED_BENCHMARK_REPORT.md) and [Independent Verification Report](docs/VERIFICATION_REPORT.md).

## Contributing and roadmap

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a PR (core binary size, `< 800` MCP token budget, strict watertight default, and opt-in crate isolation are enforced) and browse [`ROADMAP.md`](ROADMAP.md) and [`contribute/`](contribute/README.md) for upcoming blueprints.

## License

`GPL-3.0-or-later`. See [`LICENSE`](LICENSE).
