



import test from "ava";
import { execFileSync } from "child_process";
import { readFile, rm } from "fs/promises";
import { fileURLToPath } from "url";
import path from "path";

const pkgDir = path.dirname(
  fileURLToPath(new URL("../package.json", import.meta.url)),
);


const packedFilesPromise = (async () => {
  const raw = execFileSync("pnpm", ["pack", "--json"], {
    cwd: pkgDir,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "ignore"],
  });
  const result = JSON.parse(raw);
    if (result.filename) {
    await rm(path.join(pkgDir, result.filename), { force: true });
  }
  const files = result.files.map((f) => f.path);
  return new Set(files);
})();


const requiredFiles = [
  "index.js",
  "package.json",
  "manifest.json",
  "dist/json/variables.json",
  "schemas/token-file.json",
  "README.md",
  "LICENSE",
];

test("packed tarball includes all explicitly required files", async (t) => {
  const packed = await packedFilesPromise;
  const missing = requiredFiles.filter((f) => !packed.has(f));
  t.deepEqual(
    missing,
    [],
    `Missing from published tarball: ${missing.join(", ")}`,
  );
});


test("packed tarball includes every src/ token file listed in manifest.json", async (t) => {
  const [packed, manifest] = await Promise.all([
    packedFilesPromise,
    readFile(path.join(pkgDir, "manifest.json"), "utf8").then(JSON.parse),
  ]);

    const missing = manifest.filter((f) => !packed.has(f));
  t.deepEqual(
    missing,
    [],
    `src/ files in manifest.json missing from tarball: ${missing.join(", ")}`,
  );
});


test("packed tarball satisfies every exports, main, and tokens target in package.json", async (t) => {
  const [packed, pkg] = await Promise.all([
    packedFilesPromise,
    readFile(path.join(pkgDir, "package.json"), "utf8").then(JSON.parse),
  ]);

  const failures = [];

    const toRelative = (target) => target.replace(/^\.\
  const checkTarget = (fieldName, target) => {
    const rel = toRelative(target);
    if (rel.endsWith("*")) {
            const prefix = rel.slice(0, -1);       if (![...packed].some((p) => p.startsWith(prefix))) {
        failures.push(`${fieldName}: no packed files match prefix "${prefix}"`);
      }
    } else {
      if (!packed.has(rel)) {
        failures.push(`${fieldName}: "${rel}" not in packed tarball`);
      }
    }
  };

    if (pkg.exports) {
    for (const [subpath, target] of Object.entries(pkg.exports)) {
      checkTarget(`exports["${subpath}"]`, target);
    }
  }

    if (pkg.main) {
    checkTarget("main", pkg.main);
  }

    if (pkg.tokens) {
    const target = pkg.tokens.startsWith("./") ? pkg.tokens : `./${pkg.tokens}`;
    checkTarget("tokens", target);
  }

  t.deepEqual(failures, [], failures.join("\n"));
});
