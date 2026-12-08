#!/usr/bin/env node
/**
 * sculta-mcp — Compact stdio JSON-RPC 2.0 MCP server (4 tools, ~1,000 o200k tokens).
 * Powered by Sculta's bundled pure-Rust WebAssembly engine (zero external dependencies).
 * Full parity with native `sculta-mcp`: fused `eval(out=[...])`, batched `export(paths=[...])`,
 * named `view`, single-part `inspect(part=...)`, staleness tracking, and `--log`/`SCULTA_MCP_LOG`.
 */

import { existsSync, readFileSync, realpathSync } from "node:fs";
import { appendFile, mkdir, readFile, stat, writeFile } from "node:fs/promises";
import { basename, dirname, extname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { performance } from "node:perf_hooks";
import { createInterface } from "node:readline";
import { loadSculta } from "../lib/index.mjs";
import { writeBlendFromGlbBytes } from "./blend-bridge.mjs";

const VERSION = JSON.parse(
  readFileSync(new URL("../package.json", import.meta.url), "utf-8")
).version;

function buildToolsSchema(specPipe) {
  return [
    {
      name: "eval",
      description: `Run Sculta-Pipe (strict=true default auto-rolls back; auto-lints; out[] exports + inline PNG).\n${specPipe}`,
      inputSchema: {
        type: "object",
        properties: {
          code: { type: "string" },
          strict: { type: "boolean" },
          out: {
            type: "array",
            items: { type: "string" },
            description: "Export/render paths (.png returns inline).",
          },
          part: { type: "string" },
          scene: { type: "boolean", description: "All parts." },
          size: { type: "integer" },
          view: {
            type: "string",
            enum: ["quad", "front", "back", "right", "left", "top", "iso"],
          },
        },
        required: ["code"],
      },
    },
    {
      name: "inspect",
      description: "Scene invariants, single-part features, full lint/contacts, or topic spec.",
      inputSchema: {
        type: "object",
        properties: {
          topic: {
            type: "string",
            enum: ["deform", "curves", "uv", "normals", "remesh", "scene"],
            description: "Spec topic.",
          },
          part: { type: "string" },
          lint: { type: "boolean" },
        },
      },
    },
    {
      name: "tx",
      description: "CoW snapshot (eval strict=true already auto-rolls back errors).",
      inputSchema: {
        type: "object",
        properties: {
          action: { type: "string", enum: ["checkpoint", "rollback", "undo", "reset"] },
          tag: { type: "string" },
        },
        required: ["action"],
      },
    },
    {
      name: "export",
      description: "Export .glb/.step/.3mf/.stl/.obj/.svg/.blend/.png (PNGs return inline).",
      inputSchema: {
        type: "object",
        properties: {
          path: { type: "string" },
          paths: { type: "array", items: { type: "string" } },
          part: { type: "string" },
          scene: { type: "boolean", description: "All parts." },
          size: { type: "integer", description: "PNG px." },
          view: { type: "string", description: "quad|front|back|right|left|top|iso" },
        },
      },
    },
  ];
}

class UsageError extends Error {}

function isInsideRoot(canonRoot, targetPath) {
  const rel = relative(canonRoot, targetPath);
  return rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel);
}

function resolveWithDeepestAncestor(targetPath) {
  let cur = resolve(targetPath);
  const tail = [];
  while (!existsSync(cur)) {
    const parent = dirname(cur);
    if (parent === cur) break;
    tail.unshift(basename(cur));
    cur = parent;
  }
  return join(realpathSync(cur), ...tail);
}

function parseMcpArgs(argv, envLog) {
  let logPath = null;
  let allowImport = true;
  let allowExport = true;
  let importDir = null;
  let exportDir = null;
  const args = argv[0] === "mcp" ? argv.slice(1) : argv;
  for (let i = 0; i < args.length; i++) {
    const arg = args[i];
    const nextVal = (flag) => {
      if (i + 1 >= args.length) {
        throw new UsageError(`${flag} requires a value`);
      }
      const trimmed = args[++i].trim();
      if (!trimmed) {
        throw new UsageError(`${flag} requires a non-empty value`);
      }
      return trimmed;
    };
    if (arg === "--log") {
      logPath = nextVal("--log");
    } else if (arg.startsWith("--log=")) {
      const v = arg.slice("--log=".length).trim();
      if (!v) throw new UsageError("--log requires a non-empty value");
      logPath = v;
    } else if (arg === "--no-fs") {
      allowImport = false;
      allowExport = false;
    } else if (arg === "--allow-import-dir" || arg === "--fs-root") {
      importDir = nextVal(arg);
    } else if (arg.startsWith("--allow-import-dir=") || arg.startsWith("--fs-root=")) {
      const eq = arg.indexOf("=");
      const flag = arg.slice(0, eq);
      const v = arg.slice(eq + 1).trim();
      if (!v) throw new UsageError(`${flag} requires a non-empty value`);
      importDir = v;
    } else if (arg === "--allow-export-dir") {
      exportDir = nextVal("--allow-export-dir");
    } else if (arg.startsWith("--allow-export-dir=")) {
      const v = arg.slice("--allow-export-dir=".length).trim();
      if (!v) throw new UsageError("--allow-export-dir requires a non-empty value");
      exportDir = v;
    } else if (arg.startsWith("-")) {
      throw new UsageError(`unknown flag '${arg}'`);
    } else {
      throw new UsageError(`unexpected positional argument '${arg}'`);
    }
  }
  if (!logPath) {
    const envVal = typeof envLog === "string" ? envLog.trim() : "";
    if (envVal) logPath = envVal;
  }
  return {
    logPath,
    fsPolicy: { allowImport, allowExport, importDir, exportDir },
  };
}

function checkExportPath(p, fsPolicy) {
  if (fsPolicy && fsPolicy.allowExport === false) {
    throw new Error("filesystem export disabled in sandboxed mode (--no-fs)");
  }
  if (!fsPolicy?.exportDir) return;
  let canonRoot;
  try {
    canonRoot = realpathSync(fsPolicy.exportDir);
  } catch (err) {
    throw new Error(`invalid filesystem export root '${fsPolicy.exportDir}': ${err.message}`);
  }
  let resolved;
  try {
    resolved = resolveWithDeepestAncestor(p);
  } catch (err) {
    throw new Error(`cannot resolve export path '${p}': ${err.message}`);
  }
  if (!isInsideRoot(canonRoot, resolved)) {
    throw new Error(`filesystem export path '${p}' escapes allowed directory '${fsPolicy.exportDir}'`);
  }
}

function collectEvalOutPaths(args) {
  if (args?.out == null) return [];
  if (typeof args.out === "string") {
    const s = args.out.trim();
    if (!s) throw new Error("'out' path must be non-empty");
    return [s];
  }
  if (!Array.isArray(args.out)) {
    throw new Error("'out' must be a path string or array of path strings");
  }
  const out = [];
  for (const item of args.out) {
    if (typeof item !== "string" || !item.trim()) {
      throw new Error("every entry in 'out' must be a non-empty string");
    }
    const s = item.trim();
    if (!out.includes(s)) out.push(s);
  }
  return out;
}

function collectExportPaths(args) {
  const out = [];
  if (args?.path !== undefined) {
    if (typeof args.path !== "string" || !args.path.trim()) {
      throw new Error("'path' must be a non-empty string");
    }
    out.push(args.path.trim());
  }
  if (args?.paths !== undefined) {
    if (!Array.isArray(args.paths)) {
      throw new Error("'paths' must be an array of non-empty strings");
    }
    for (const item of args.paths) {
      if (typeof item !== "string" || !item.trim()) {
        throw new Error("every entry in 'paths' must be a non-empty string");
      }
      const s = item.trim();
      if (!out.includes(s)) out.push(s);
    }
  }
  if (out.length === 0) {
    throw new Error("missing 'path' or non-empty 'paths'");
  }
  return out;
}

async function exportSinglePath(session, p, { part, isScene, size, view, fsPolicy }) {
  checkExportPath(p, fsPolicy);
  const parent = dirname(p);
  if (parent && parent !== ".") {
    await mkdir(parent, { recursive: true });
  }
  const ext = extname(p).replace(/^\./, "").toLowerCase();
  if (isScene) {
    const partsCount = Object.keys(session.inspect().parts ?? {}).length;
    if (ext === "png") {
      const t0 = performance.now();
      const bytes = session.exportViewPngBytes({ size, view, scene: true });
      await writeFile(p, bytes);
      const ms = performance.now() - t0;
      return [
        `OK rendered ${size}x${size} scene ${view} preview '${p}' (parts=${partsCount}) [${ms.toFixed(2)}ms]`,
        bytes,
      ];
    }
    if (ext === "svg") {
      const t0 = performance.now();
      const svg = session.exportSceneSvg();
      await writeFile(p, svg, "utf-8");
      const ms = performance.now() - t0;
      return [
        `OK drew scene engineering blueprint '${p}' (parts=${partsCount}) [${ms.toFixed(2)}ms]`,
        null,
      ];
    }
    if (ext === "blend") {
      await writeBlendFromGlbBytes(session.exportSceneBytes("glb"), p);
      const byteLen = (await stat(p)).size;
      return [`OK exported multi-node scene '${p}' (${byteLen} bytes, parts=${partsCount})`, null];
    }
    const bytes = session.exportSceneBytes(ext);
    await writeFile(p, bytes);
    return [`OK exported multi-node scene '${p}' (${bytes.length} bytes, parts=${partsCount})`, null];
  }

  const t0 = performance.now();
  if (ext === "png") {
    const bytes = session.exportViewPngBytes({ part, size, view, scene: false });
    await writeFile(p, bytes);
    const ms = performance.now() - t0;
    return [`OK rendered ${size}x${size} ${view} preview '${p}' [${ms.toFixed(2)}ms]`, bytes];
  }
  if (ext === "blend") {
    await writeBlendFromGlbBytes(session.exportBytes("glb", { part }), p);
  } else {
    const writtenBytes = session.exportBytes(ext, { part, size });
    await writeFile(p, writtenBytes);
  }
  const ms = performance.now() - t0;
  if (ext === "svg") {
    return [`OK drew engineering blueprint '${p}' [${ms.toFixed(2)}ms]`, null];
  }
  const inv = session.invariants(part);
  const volume = Number(inv.volume);
  const volumeText = volume > 0 && volume < 0.001 ? volume.toExponential(2) : volume.toFixed(3);
  return [
    `OK exported '${p}' V=${inv.verts} F=${inv.faces} WT=${inv.watertight ? "ok" : "BAD"} NM=${inv.non_manifold_edges} vol=${volumeText}`,
    null,
  ];
}

function multiPartSingleExportNote(session, part, isScene) {
  if (isScene || part) return null;
  const sync = session.syncStatus();
  const count = Number(sync.parts ?? 0);
  if (count <= 1) return null;
  const last = sync.last_part || "last";
  return `NOTE: exported last part '${last}' only (parts=${count}); pass scene=true for all parts`;
}

function consumedHelperExportNote(session, isScene) {
  if (!isScene) return null;
  const helpers = session.syncStatus().consumed_helpers;
  if (!Array.isArray(helpers) || helpers.length === 0) return null;
  return `note: scene includes ${helpers.length} consumed helper(s) [${helpers.join(", ")}]; prefix with '_' or del() to omit`;
}

async function preloadLocalAssets(session, code, fsPolicy = {}) {
  const allowImport = fsPolicy?.allowImport !== false;
  const importDir = fsPolicy?.importDir || null;
  let canonImportRoot = null;
  if (allowImport && importDir) {
    try {
      canonImportRoot = realpathSync(importDir);
    } catch (err) {
      throw new Error(`invalid filesystem import root '${importDir}': ${err.message}`);
    }
  }
  const re = /\b(?:load|import)\s*\(\s*(?:(?:path|file)\s*=\s*)?["']([^"']+)["']/g;
  const seen = new Set();
  for (const m of code.matchAll(re)) {
    const key = m[1].trim();
    if (!key || seen.has(key)) continue;
    seen.add(key);
    if (!allowImport) {
      throw new Error(`filesystem import disabled in sandboxed mode; cannot load '${key}'`);
    }
    let realTarget = null;
    if (canonImportRoot) {
      try {
        realTarget = resolveWithDeepestAncestor(key);
      } catch (err) {
        throw new Error(`cannot resolve import path '${key}': ${err.message}`);
      }
      if (!isInsideRoot(canonImportRoot, realTarget)) {
        throw new Error(`filesystem import path '${key}' escapes allowed directory '${importDir}'`);
      }
    }
    const diskPath = canonImportRoot ? realTarget : key;
    try {
      const st = await stat(diskPath);
      if (!st.isFile()) continue;
      const bytes = await readFile(diskPath);
      session.insertAsset(key, bytes);
    } catch {
      // Let Sculta's own load() report missing/invalid files cleanly
    }
  }
}

async function handleToolCall(engine, session, name, args, fsPolicy = {}) {
  try {
    if (name === "eval") {
      if (typeof args?.code !== "string") {
        return [true, "ERR: missing 'code' string", []];
      }
      const outPaths = collectEvalOutPaths(args);
      for (const p of outPaths) {
        checkExportPath(p, fsPolicy);
      }
      const strict = args.strict == null ? true : Boolean(args.strict);
      await preloadLocalAssets(session, args.code, fsPolicy);
      const obs = session.eval(args.code, { strict });
      const lines = [obs.text];
      const critique = session.lint().critique;
      if (typeof critique === "string" && critique.length > 0) {
        lines.push(critique);
      }
      if (outPaths.length === 0) {
        return [false, lines.join("\n"), []];
      }
      const part = typeof args.part === "string" ? args.part.trim() : "";
      const isScene = args.scene === true;
      const size = Number.isInteger(args.size) ? args.size : 512;
      const view =
        typeof args.view === "string" && args.view.trim().length > 0 ? args.view.trim() : "quad";
      const pngs = [];
      for (const p of outPaths) {
        try {
          const [msg, pngBytes] = await exportSinglePath(session, p, { part, isScene, size, view, fsPolicy });
          lines.push(msg);
          if (pngBytes) pngs.push(pngBytes);
        } catch (exportErr) {
          const detail = exportErr instanceof Error ? exportErr.message : String(exportErr);
          const rev = session.syncStatus().rev;
          lines.push(`ERR: export '${p}' failed after eval succeeded (scene at r${rev}): ${detail}`);
          return [true, lines.join("\n"), []];
        }
      }
      const note = multiPartSingleExportNote(session, part, isScene);
      if (note) lines.push(note);
      const helperNote = consumedHelperExportNote(session, isScene);
      if (helperNote) lines.push(helperNote);
      return [false, lines.join("\n"), pngs];
    }
    if (name === "inspect") {
      if (typeof args?.topic === "string" && args.topic.trim().length > 0) {
        return [false, engine.specTopic(args.topic), []];
      }
      if (args?.lint === true) {
        return [false, session.lint().text, []];
      }
      if (typeof args?.part === "string" && args.part.trim().length > 0) {
        const partName = args.part.trim();
        const obsText = session.inspectPart(partName);
        const featText = session.features(partName).text;
        return [false, `${obsText}\n${featText}`, []];
      }
      const obs = session.inspect();
      return [false, obs.text, []];
    }
    if (name === "tx") {
      const action = typeof args?.action === "string" ? args.action : "";
      const tag = typeof args?.tag === "string" ? args.tag : "default";
      const msg = session.tx(action, tag);
      return [false, msg, []];
    }
    if (name === "export") {
      const paths = collectExportPaths(args);
      const part = typeof args.part === "string" ? args.part.trim() : "";
      const isScene = args.scene === true;
      const size = Number.isInteger(args.size) ? args.size : 512;
      const view =
        typeof args.view === "string" && args.view.trim().length > 0 ? args.view.trim() : "quad";
      const lines = [];
      const pngs = [];
      for (const p of paths) {
        const [msg, pngBytes] = await exportSinglePath(session, p, { part, isScene, size, view, fsPolicy });
        lines.push(msg);
        if (pngBytes) pngs.push(pngBytes);
      }
      const note = multiPartSingleExportNote(session, part, isScene);
      if (note) lines.push(note);
      const helperNote = consumedHelperExportNote(session, isScene);
      if (helperNote) lines.push(helperNote);
      return [false, lines.join("\n"), pngs];
    }
    return [true, `ERR: unknown tool '${name}' (valid: eval, inspect, tx, export)`, []];
  } catch (err) {
    return [true, `ERR: ${err instanceof Error ? err.message : String(err)}`, []];
  }
}

async function appendJournal(logPath, recSeq, tool, args, session, isError, text, pngs, ms) {
  try {
    const parent = dirname(logPath);
    if (parent && parent !== ".") {
      await mkdir(parent, { recursive: true });
    }
    let sync = { rev: 0, stale_render: false, stale_export: false };
    try {
      sync = session.syncStatus();
    } catch {
      // Ignore if session trapped
    }
    const entry = {
      rec: `r${recSeq}`,
      tool,
      rev: sync.rev,
      ms: Math.round(ms * 100) / 100,
      ok: !isError,
      stale_render: sync.stale_render,
      stale_export: sync.stale_export,
      images: isError ? 0 : pngs.length,
      args,
      summary: String(text || "").split("\n")[0] || "",
      text,
    };
    await appendFile(logPath, JSON.stringify(entry) + "\n", "utf-8");
  } catch {
    // Non-fatal journal write failure
  }
}

async function runServer() {
  const { logPath, fsPolicy } = parseMcpArgs(process.argv.slice(2), process.env.SCULTA_MCP_LOG);
  let engine = await loadSculta();
  const specPipe = engine.spec({ dialect: "pipe", gbnf: false });
  const tools = buildToolsSchema(specPipe);
  let session = engine.createSession();
  let recSeq = 0;

  const rl = createInterface({ input: process.stdin, crlfDelay: Infinity });
  const send = (obj) => process.stdout.write(JSON.stringify(obj) + "\n");

  for await (const line of rl) {
    const trimmed = line.trim();
    if (!trimmed) continue;

    let req;
    try {
      req = JSON.parse(trimmed);
    } catch (err) {
      send({
        jsonrpc: "2.0",
        id: null,
        error: { code: -32700, message: `parse error: ${err.message}` },
      });
      continue;
    }

    if (!req || typeof req !== "object" || Array.isArray(req)) continue;
    if (req.id === undefined) continue;
    const { id, method } = req;

    if (method === "initialize") {
      send({
        jsonrpc: "2.0",
        id,
        result: {
          protocolVersion: "2024-11-05",
          capabilities: { tools: {} },
          serverInfo: { name: "sculta-mcp", version: VERSION },
        },
      });
    } else if (method === "ping") {
      send({ jsonrpc: "2.0", id, result: {} });
    } else if (method === "tools/list") {
      send({ jsonrpc: "2.0", id, result: { tools } });
    } else if (method === "tools/call") {
      const name = req.params?.name ?? "";
      const args = req.params?.arguments ?? {};
      recSeq += 1;
      const t0 = performance.now();
      const [isError, text, pngs] = await handleToolCall(engine, session, name, args, fsPolicy);
      if (engine._trapped) {
        engine = await loadSculta(undefined, { fresh: true });
        session = engine.createSession();
      }
      if (logPath) {
        await appendJournal(
          logPath,
          recSeq,
          name,
          args,
          session,
          isError,
          text,
          pngs,
          performance.now() - t0
        );
      }
      const content = [{ type: "text", text }];
      if (!isError && Array.isArray(pngs)) {
        for (const pngBytes of pngs) {
          if (pngBytes instanceof Uint8Array && pngBytes.length > 0) {
            content.push({
              type: "image",
              data: Buffer.from(pngBytes).toString("base64"),
              mimeType: "image/png",
            });
          }
        }
      }
      send({
        jsonrpc: "2.0",
        id,
        result: {
          content,
          isError,
        },
      });
    } else {
      send({
        jsonrpc: "2.0",
        id,
        error: { code: -32601, message: `method not found: ${method}` },
      });
    }
  }
  session.free();
}

runServer().catch((err) => {
  process.stderr.write(`ERR: ${err instanceof Error ? err.message : String(err)}\n`);
  process.exitCode = err instanceof UsageError ? 2 : 1;
});
