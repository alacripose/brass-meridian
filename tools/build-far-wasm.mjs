import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// The far field is the family's mesher, not a copy of it. This script builds
// `shploingus-clean`'s `voxel-far-wasm` crate for the browser and records the
// revision it came from.
//
// Two revisions are pinned:
//   FAR_REV    the commit that holds the wasm crate. It includes two files by
//              path: crates/voxel-client/src/lod.rs and far_terrain.rs.
//   SOURCE_REV the revision the mesher itself was taken from. The build refuses
//              when either of those two files differs from it.
const FAR_REV = "52ed003";
const SOURCE_REV = "88f33a3";
const SOURCE_FILES = [
  "crates/voxel-client/src/far_terrain.rs",
  "crates/voxel-client/src/lod.rs",
];

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const family =
  process.env.SHPLOINGUS_CLEAN ?? join(process.env.USERPROFILE ?? process.env.HOME ?? "", "Documents/shploingus-clean");
const crate = resolve(family, "crates/voxel-far-wasm");
const publicCopy = resolve(root, "public/far_core.wasm");
const receipt = resolve(root, "artifacts/receipts/far-wasm-build.json");

// CI has no family checkout. The built module is committed, so a machine
// without the tree keeps the one that is in the repository.
if (!existsSync(join(crate, "Cargo.toml"))) {
  console.log(`FAR-WASM SKIP family crate absent at ${crate}; keeping public/far_core.wasm`);
  process.exit(0);
}

const gitRaw = (...args) => execFileSync("git", ["-C", family, ...args], { encoding: "utf8" });
const git = (...args) => gitRaw(...args).trim();

const head = git("rev-parse", "--short", "HEAD");
try {
  git("merge-base", "--is-ancestor", FAR_REV, "HEAD");
} catch {
  console.error(`FAR-WASM-FAIL revision ${FAR_REV} is not in ${family}`);
  process.exit(1);
}

// The mesher has to be the pinned revision, not whatever the checkout holds now.
const sourceDigests = {};
for (const file of SOURCE_FILES) {
  // A checkout may hold CRLF where the object holds LF; the line endings are
  // not the mesher, so both sides are compared on LF.
  const lf = (text) => text.replace(/\r\n/g, "\n");
  const pinned = lf(gitRaw("show", `${SOURCE_REV}:${file}`));
  const now = lf(readFileSync(join(family, file), "utf8"));
  if (pinned !== now) {
    console.error(`FAR-WASM-FAIL ${file} differs from ${SOURCE_REV}`);
    process.exit(1);
  }
  sourceDigests[file] = createHash("sha256").update(now).digest("hex");
}

const metadata = JSON.parse(
  execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps", "--manifest-path", join(crate, "Cargo.toml")], {
    encoding: "utf8",
  }),
);
const targetDir = metadata.target_directory;

mkdirSync(dirname(receipt), { recursive: true });
const started = Date.now();
execFileSync(
  "cargo",
  ["build", "--release", "--target", "wasm32-unknown-unknown", "--manifest-path", join(crate, "Cargo.toml")],
  { stdio: "inherit" },
);
const built = join(targetDir, "wasm32-unknown-unknown/release/voxel_far_wasm.wasm");
if (!existsSync(built)) {
  console.error(`FAR-WASM-FAIL no module at ${built}`);
  process.exit(1);
}
mkdirSync(dirname(publicCopy), { recursive: true });
copyFileSync(built, publicCopy);
const bytes = readFileSync(publicCopy);
const sha256 = createHash("sha256").update(bytes).digest("hex");
const record = {
  ok: true,
  kind: "far-wasm-build",
  at: new Date().toISOString(),
  bytes: statSync(publicCopy).size,
  sha256,
  target: "wasm32-unknown-unknown",
  family: "<home>/Documents/shploingus-clean",
  farRev: FAR_REV,
  familyHead: head,
  sourceRev: SOURCE_REV,
  sources: sourceDigests,
  ms: Date.now() - started,
};
writeFileSync(receipt, JSON.stringify(record, null, 2) + "\n");
console.log(`FAR-WASM ${record.bytes} bytes sha256 ${sha256} from ${FAR_REV} (mesher ${SOURCE_REV})`);
