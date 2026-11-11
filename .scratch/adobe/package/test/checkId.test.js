

import test from "ava";
import { glob } from "glob";
import { readFile } from "fs/promises";
const fileNames = await glob("src/**/*.json");
const files = await Promise.all(
  fileNames.map(async (fileName) =>
    JSON.parse(await readFile(fileName, "utf8")),
  ),
);

const findDuplicateUUIDs = (json) => {
  const uuids = [];
  const duplicateUUIDs = [];
  const gather = (json, name) => {
    if (json.uuid) {
      if (uuids.includes(json.uuid)) {
        duplicateUUIDs.push({ uuid: json.uuid, name });
      }
      uuids.push(json.uuid);
    }
    Object.keys(json).forEach((key) => {
      if (typeof json[key] === "object") {
        gather(json[key], key);
      }
    });
  };
  gather(json);
  return duplicateUUIDs;
};

test("ensure uuids are unique", async (t) => {
  let allTokens = {};
  for (const file of files) {
    allTokens = { ...allTokens, ...file };
  }
  const duplicateUUIDs = findDuplicateUUIDs(allTokens);
  t.deepEqual(duplicateUUIDs, [], "duplicate uuids found");
});
