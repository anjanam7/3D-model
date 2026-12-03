# How to connect AI agents (MCP, CLI, and GBNF)

Use this guide to connect an AI coding agent or local LLM to Forma over MCP, shell CLI, or grammar-constrained decoding.

## Option A: Connect via MCP (recommended for interactive agents)

Forma exposes a stdio JSON-RPC 2.0 MCP server (`protocolVersion: "2024-11-05"`) with four tools (`eval`, `inspect`, `tx`, `export`) totaling `789` `o200k` tokens.

### Zero-install setup with npm (`forma-3d-mcp`)

Add the following entry to your MCP client configuration (`.mcp.json` for Claude Code, `.cursor/mcp.json` for Cursor, or your Codex MCP config):

```json
{
  "mcpServers": {
    "forma": {
      "command": "npx",
      "args": ["-y", "-p", "forma-3d", "forma-3d-mcp"]
    }
  }
}
```

### Native Rust binary setup (`forma-mcp`)

If you built the native workspace (`cargo build --release`), point the client at `target/release/forma-mcp` for lower startup latency and native `.blend` bridge support:

```json
{
  "mcpServers": {
    "forma": {
      "command": "/absolute/path/to/forma/target/release/forma-mcp"
    }
  }
}
```

### Verify the MCP server over stdio

Send an `initialize` and `tools/list` request to confirm the server responds with all four tools:

```bash
printf '%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
  | npx -y -p forma-3d forma-3d-mcp
```

Expected result: two JSON-RPC response lines where `id: 2` lists `eval`, `inspect`, `tx`, and `export`.

## Use checkpoints and progressive topic specs in an agent session

1. Call `tx` with `{"action": "checkpoint", "tag": "base"}` before attempting complex booleans or deformers.
2. Call `eval` with `{"code": "...", "strict": true}`. If any operation fails or violates watertightness (`WT!=ok`, `NM>0`, `NaN`, or degenerate volume), Forma automatically rolls back the scene and returns an error message without corrupting previous parts.
3. If an edit succeeds syntactically but does not match your design intent, revert to the named snapshot with `tx` (`{"action": "rollback", "tag": "base"}`) or step back one evaluation with `{"action": "undo"}`.
4. Load specialized operators on demand without bloating the base system prompt by calling `inspect` with a `topic` argument:
   - `{"topic": "deform"}`: `solidify`, `deform("bend"|"twist"|"taper"|"curve")`.
   - `{"topic": "curves"}`: `bezier`, `nurbs`, `extrude2d(..., holes=...)`.
   - `{"topic": "uv"}` (alias `"normals"`): `smooth`, `flat`, `unwrap`, `decimate`.
   - `{"topic": "remesh"}`: `remesh`, `bisect`, `load`.
   - `{"topic": "scene"}`: multi-node glTF scene export (`export(..., scene: true)`).
5. Export visual checks before finalizing: call `export` with `{"path": "preview.png", "size": 512}` or `{"path": "blueprint.svg"}`, then export the final asset (`{"path": "model.glb"}` or `{"path": "scene.glb", "scene": true}`).

## Option B: Drive Forma from a shell-capable coding agent

Agents with terminal access (such as Claude Code, Codex, or Pi) can use the drop-in [`SKILL.md`](../../SKILL.md) file directly with no MCP configuration:

1. Copy [`SKILL.md`](../../SKILL.md) into your agent's skill directory (or keep it at the repository root).
2. Instruct the agent to fetch the compiled language reference once with `npx forma-3d spec` (or `forma spec` natively) and run every script through `eval --strict`.
3. Inspect the exit code in automation: `0` means valid geometry, `3` means strict invariant failure (`WT!=ok` or `NM>0`).

## Option C: Constrain local LLMs with the GBNF grammar

For `llama.cpp` or other GBNF-capable runtimes, export the embedded `Forma-Pipe` grammar directly from the CLI:

```bash
npx forma-3d spec --gbnf > forma_pipe.gbnf
```

Pass `forma_pipe.gbnf` to your local sampler (for example `--grammar-file forma_pipe.gbnf` in `llama-cli` / `llama-server`) so the model emits syntactically valid `Forma-Pipe` statements on every generation.

## Related references

- [Reference: MCP, JS/TS, and HTTP APIs](../reference/apis.md)
- [Reference: Language, units, and formats](../reference/language-and-formats.md)
