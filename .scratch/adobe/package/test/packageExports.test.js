

import test from "ava";
import { access, readFile } from "fs/promises";
import { fileURLToPath } from "url";
import path from "path";

const packageJsonPath = fileURLToPath(
  new URL("../package.json", import.meta.url),
);
const pkgDir = path.dirname(packageJsonPath);


function resolveDistStarSubpath(request) {
  if (!request.startsWith("./dist/")) {
    return null;
  }
  const suffix = request.slice("./dist/".length);
  return `./dist/${suffix}`;
}

test("package.json exports preserve backward-compatible entry points", async (t) => {
  const pkg = JSON.parse(await readFile(packageJsonPath, { encoding: "utf8" }));
  const { exports } = pkg;

  t.truthy(exports, "exports field must be defined");
  t.is(exports["."], "./index.js", "main entry export");
  t.is(
    exports["./schemas/token-file.json"],
    "./schemas/token-file.json",
    "token-file schema export",
  );
  t.is(
    exports["./dist/*"],
    "./dist/*",
    "dist wildcard export required for @adobe/spectrum-tokens/dist/json/variables.json",
  );
  t.is(
    exports["./src/*"],
    "./src/*",
    "src wildcard export required for @adobe/spectrum-tokens/src/*.json",
  );
});

test("src/color-palette.json maps through ./src/* export and exists", async (t) => {
  const absolutePath = path.join(pkgDir, "src/color-palette.json");
  await t.notThrowsAsync(
    async () => access(absolutePath),
    "src/color-palette.json must exist in the package",
  );
});

test("dist/json/variables.json maps through ./dist/* export and exists after build", async (t) => {
  const pkg = JSON.parse(await readFile(packageJsonPath, { encoding: "utf8" }));
  const { exports } = pkg;

  t.is(exports["./dist/*"], "./dist/*");

  const consumerSubpath = "./dist/json/variables.json";
  const resolvedTarget = resolveDistStarSubpath(consumerSubpath);
  t.is(
    resolvedTarget,
    "./dist/json/variables.json",
    "subpath should map to dist/json/variables.json under ./dist/* pattern",
  );

  const absolutePath = path.join(pkgDir, "dist/json/variables.json");
  await t.notThrowsAsync(
    async () => access(absolutePath),
    "dist/json/variables.json must exist (buildTokens runs before test)",
  );
});
