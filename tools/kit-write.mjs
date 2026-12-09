// The write door for this project. Every source edit after this file goes through
// it and leaves a receipt, so a change is one reviewed act with its own record.
//
//   node tools/kit-write.mjs --target src/view.ts --replace <b64-old> <b64-new> ...
//
// Each replacement must match exactly once, or the door refuses the whole act and
// writes nothing. The receipt records the sha256 of the file before and after, the
// number of edits and the actor. No path outside this repository, no drive-letter
// path, no temporary directory.

import { createHash } from "node:crypto";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, relative, resolve, isAbsolute } from "node:path";

const root = resolve(process.cwd());
const receiptPath = resolve(root, "artifacts/receipts/kit-writes.jsonl");

function refuse(code, detail) {
  console.error(`KIT-WRITE-REFUSE ${code} ${detail}`);
  process.exit(2);
}

const argv = process.argv.slice(2);
const target = argv[argv.indexOf("--target") + 1];
if (!argv.includes("--target") || !target) refuse("target-absent", "no --target");

// --create writes a new file as an act of its own; --replace edits an existing one.
const create = argv.includes("--create");
const createText = create ? Buffer.from(argv[argv.indexOf("--create") + 1] ?? "", "base64").toString("utf8") : "";
if (create && !createText) refuse("create-empty", "no --create content");

const ops = [];
for (let i = 0; i < argv.length; i++) {
  if (argv[i] !== "--replace") continue;
  const oldText = Buffer.from(argv[i + 1] ?? "", "base64").toString("utf8");
  const newText = Buffer.from(argv[i + 2] ?? "", "base64").toString("utf8");
  if (!oldText) refuse("replace-empty", `operation ${ops.length + 1}`);
  ops.push({ oldText, newText });
}
if (!create && ops.length === 0) refuse("replace-absent", "no --replace operation");

const abs = resolve(root, target);
const rel = relative(root, abs);
if (rel.startsWith("..") || isAbsolute(rel)) refuse("outside-project", target);
if (/^[A-Za-z]:/.test(target)) refuse("drive-path", target);
if (/(^|\/)(temp|tmp)(\/|$)/i.test(rel)) refuse("temp-path", target);

if (create && existsSync(abs)) refuse("target-exists", rel);
const before = create ? Buffer.alloc(0) : readFileSync(abs);
const beforeSha = createHash("sha256").update(before).digest("hex");
let text = create ? createText : before.toString("utf8");

for (const [index, op] of ops.entries()) {
  const hits = text.split(op.oldText).length - 1;
  if (hits !== 1) refuse(hits === 0 ? "match-absent" : "match-multiple", `operation ${index + 1}, hits ${hits}`);
  text = text.replace(op.oldText, op.newText);
}

const after = Buffer.from(text, "utf8");
mkdirSync(dirname(receiptPath), { recursive: true });
mkdirSync(dirname(abs), { recursive: true });
writeFileSync(abs, after);
const afterSha = createHash("sha256").update(after).digest("hex");

const receipt = {
  door: "tools/kit-write.mjs",
  at: new Date().toISOString(),
  target: rel.split("\\").join("/"),
  act: create ? "create" : "edit",
  edits: ops.length,
  bytes_before: before.length,
  bytes_after: after.length,
  sha256_before: beforeSha,
  sha256_after: afterSha,
};
appendFileSync(receiptPath, `${JSON.stringify(receipt)}\n`);
console.log(`KIT-WRITE-OK ${receipt.target} edits=${receipt.edits} sha256 ${afterSha.slice(0, 16)}`);
