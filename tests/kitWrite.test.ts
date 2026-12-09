import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { describe, expect, it } from "vitest";

// The door has two acts: edit an existing file, and create a new one. Both leave a
// receipt row, and a path outside this workspace is refused by name.
const door = ["tools/kit-write.mjs"];
const run = (args: string[]) => execFileSync(process.execPath, [...door, ...args], { encoding: "utf8" });
const b64 = (text: string) => Buffer.from(text, "utf8").toString("base64");

describe("write door", () => {
  it("creates a new file and records a create receipt", () => {
    mkdirSync("artifacts/door-test", { recursive: true });
    const path = "artifacts/door-test/created.txt";
    if (existsSync(path)) rmSync(path);
    const out = run(["--target", path, "--create", b64("created by the door\n")]);
    expect(out).toContain("KIT-WRITE-OK");
    expect(readFileSync(path, "utf8")).toBe("created by the door\n");
    const rows = readFileSync("artifacts/receipts/kit-writes.jsonl", "utf8").trim().split(/\r?\n/);
    const last = JSON.parse(rows[rows.length - 1]);
    expect(last.act).toBe("create");
    expect(last.target).toBe(path);
    rmSync(path);
  });

  it("refuses a path outside the workspace", () => {
    expect(() => run(["--target", "../outside-workspace.txt", "--create", b64("nope")])).toThrow();
    expect(existsSync("../outside-workspace.txt")).toBe(false);
  });
});
