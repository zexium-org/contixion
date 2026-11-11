

import { glob } from "glob";
import { writeFile } from "fs/promises";
import { format } from "prettier";

const manifestFileName = "manifest.json";
const files = await glob("src/**/*.json");

await writeFile(
  manifestFileName,
  await format(JSON.stringify(files), { parser: "json-stringify" }),
);
console.log(`Wrote ${manifestFileName} with ${files.length} files.`);
