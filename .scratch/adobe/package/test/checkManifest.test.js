

import test from "ava";
import { glob } from "glob";
import { readFile } from "fs/promises";

test("check for uuids", async (t) => {
  const manifest = JSON.parse(await readFile("manifest.json", "utf8"));
  const fileNames = await glob("src/**/*.json");
  t.deepEqual(manifest, fileNames);
});
