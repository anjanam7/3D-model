# How to embed forma-3d in JavaScript and TypeScript

Use this guide to evaluate `Forma-Pipe` scripts, manage stateful modeling sessions, and export meshes or renders directly inside Node.js (`>=18.0.0`) or TypeScript applications using the zero-dependency `forma-3d` npm package.

## Install the package

```bash
npm install forma-3d
```

`forma-3d` ships an ESM entry point (`lib/index.mjs`), TypeScript declarations (`lib/index.d.ts`), and a prebuilt WebAssembly binary (`wasm/forma.wasm`) with zero runtime dependencies.

## Evaluate a script and export meshes or renders in one shot

Use the top-level helpers when each request builds an independent part:

```js
import { writeFile } from "node:fs/promises";
import { evalPipe, exportMesh, renderPng, drawSvg } from "forma-3d";

const code = `
units("mm")
flange = box(80, 40, 8)
  | mat("brushed_steel", color=(0.55, 0.68, 0.85), metallic=0.9, roughness=0.25)
  | cut(cyl(10, 20))
  | cut(cyl(3.2, 20), at=[(-30, -12, 0), (-30, 12, 0), (30, -12, 0), (30, 12, 0)])
`;

const obs = await evalPipe(code, { strict: true });
if (!obs.ok) {
  throw new Error(`Strict invariant check failed:\n${obs.text}`);
}
console.log(obs.text);

const glb = await exportMesh(code, "glb", { strict: true });
const threemf = await exportMesh(code, "3mf", { strict: true });
const png = await renderPng(code, 512, { strict: true });
const svg = await drawSvg(code, { strict: true });

await Promise.all([
  writeFile("flange.glb", glb),
  writeFile("flange.3mf", threemf),
  writeFile("flange.png", png),
  writeFile("flange.svg", svg),
]);
```

Supported `exportMesh` formats are `"glb"`, `"step"`, `"stp"`, `"3mf"`, `"stl"`, `"obj"`, `"svg"`, and `"png"`.

## Run multi-step edits with a stateful `FormaSession`

When your application applies iterative edits, maintains named checkpoints, or exports multi-part glTF scene graphs, load the WASM engine once with `loadForma()` and create a `FormaSession`:

```js
import { writeFile } from "node:fs/promises";
import { loadForma } from "forma-3d";

const engine = await loadForma();
const session = engine.createSession();

try {
  session.eval('base = box(4, 4, 0.4) | mat("base", color=(0.25, 0.28, 0.34))', { strict: true });
  session.tx("checkpoint", "after_base");

  session.eval('post = cyl(0.4, 2.0, z0=0.4) | mat("steel", color=(0.7, 0.72, 0.76), metallic=0.8)', {
    strict: true,
  });

  // Inspect structured invariants for a specific part
  const inv = session.invariants("post");
  console.log({ watertight: inv.watertight, nonManifold: inv.non_manifold_edges, volume: inv.volume });

  // Export all named parts as separate glTF 2.0 nodes
  const sceneGlb = session.exportSceneBytes();
  await writeFile("assembly.glb", sceneGlb);

  // Roll back to the saved checkpoint if needed
  session.tx("rollback", "after_base");
} finally {
  // Always release the WASM-side session handle
  session.free();
}
```

Always call `session.free()` inside a `finally` block to release memory allocated inside the WebAssembly instance.

## Query the compiled spec and GBNF grammar at runtime

If your application constructs prompts for an LLM, pull the authoritative spec directly from the loaded WASM module rather than hardcoding prompt strings:

```js
import { getSpec, getSpecTopic } from "forma-3d";

const pipeSpec = await getSpec({ dialect: "pipe" });
const gbnfGrammar = await getSpec({ gbnf: true });
const deformDocs = await getSpecTopic("deform");
```

## Load a custom WASM binary location

In environments where `wasm/forma.wasm` is bundled or fetched from a CDN, pass a `Uint8Array`, `ArrayBuffer`, `URL`, or file path to `loadForma(wasmSource)`:

```js
import { readFile } from "node:fs/promises";
import { loadForma } from "forma-3d";

const wasmBytes = await readFile(new URL("./custom-forma.wasm", import.meta.url));
const engine = await loadForma(wasmBytes);
```

## Related references

- [Reference: MCP, JS/TS, and HTTP APIs](../reference/apis.md)
- [Reference: CLI (forma and forma-3d)](../reference/cli.md)
