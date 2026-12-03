import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const native = process.argv[2];
const command = native ?? process.execPath;
const args = native ? [] : [fileURLToPath(new URL("../bin/forma-mcp.mjs", import.meta.url))];
const input = [
  "null", "[]", "{}", '{"jsonrpc":"1.0","id":1,"method":"ping"}',
  '{"jsonrpc":"2.0","method":"notifications/initialized"}',
  '{"jsonrpc":"2.0","id":"after","method":"ping"}',
].join("\n") + "\n";
const replies = execFileSync(command, args, { input, encoding: "utf8" })
  .trim().split("\n").map(JSON.parse);
assert.equal(replies.length, 5);
for (const reply of replies.slice(0, 4)) {
  assert.equal(reply.id, null);
  assert.equal(reply.error.code, -32600);
}
assert.deepEqual(replies[4], { jsonrpc: "2.0", id: "after", result: {} });
