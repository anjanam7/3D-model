/**
 * Node.js Blender CLI bridge for exporting `.blend` files from glTF 2.0 (`.glb`) bytes.
 * Used only by CLI/MCP entrypoints in `bin/`; never imported by edge/browser bundles in `lib/`.
 */

import { execFile } from "node:child_process";
import { chmod, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);

const BRIDGE_SCRIPT = [
  "import sys, bpy",
  "argv = sys.argv[sys.argv.index('--') + 1:]",
  "bpy.ops.wm.read_factory_settings(use_empty=True)",
  "bpy.ops.import_scene.gltf(filepath=argv[0])",
  "bpy.ops.wm.save_as_mainfile(filepath=argv[1])",
  "",
].join("\n");

/** Convert `.glb` bytes into a `.blend` file using a local Blender executable. */
export async function writeBlendFromGlbBytes(glbBytes, outPath) {
  const absOut = resolve(outPath);
  await mkdir(dirname(absOut), { recursive: true });

  const privateDir = await mkdtemp(join(tmpdir(), "sculta_blend_bridge_"));
  await chmod(privateDir, 0o700).catch(() => {});
  const tmpGlb = join(privateDir, "input.glb");
  const bridgePy = join(privateDir, "bridge.py");

  const envBin = process.env.BLENDER_BIN?.trim();
  const candidates = envBin
    ? [envBin]
    : process.platform === "darwin"
      ? ["blender", "/Applications/Blender.app/Contents/MacOS/Blender"]
      : ["blender"];

  const timeoutMs = Math.min(
    600_000,
    Math.max(5_000, Number(process.env.BLENDER_TIMEOUT_SECS || 60) * 1000 || 60_000)
  );
  try {
    await writeFile(tmpGlb, glbBytes, { flag: "wx", mode: 0o600 });
    await writeFile(bridgePy, BRIDGE_SCRIPT, { flag: "wx", mode: 0o600 });
    let lastErr = null;
    for (const bin of candidates) {
      try {
        await execFileAsync(
          bin,
          ["--background", "--factory-startup", "--python", bridgePy, "--", tmpGlb, absOut],
          { timeout: timeoutMs }
        );
        return;
      } catch (err) {
        if (err && err.code === "ENOENT") {
          lastErr = err;
          continue;
        }
        if (err && err.killed) {
          throw new Error(`Blender .blend export timed out after ${Math.round(timeoutMs / 1000)}s (${bin})`);
        }
        const detail = (err?.stderr || err?.stdout || err?.message || String(err)).trim();
        throw new Error(`Blender .blend export failed (${bin}): ${detail}`);
      }
    }
    throw new Error(
      `Blender executable not found for .blend export (tried: ${candidates.join(", ")}; ` +
        `install Blender or set BLENDER_BIN=/path/to/blender)`
    );
  } finally {
    await rm(privateDir, { recursive: true, force: true }).catch(() => {});
  }
}
