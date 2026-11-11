

import test from "ava";
import { readFile } from "fs/promises";
import { tokenFileNames } from "../index.js";
import findDuplicatedPropertyKeys from "find-duplicated-property-keys";

test("check for duplicate token names across all token files", async (t) => {
  const result = await Promise.all(
    tokenFileNames.map(async (tokenFileName) => {
      const tokenDataString = await readFile(tokenFileName, "utf8");
      return tokenDataString.substring(
        tokenDataString.indexOf("{") + 1,
        tokenDataString.lastIndexOf("}"),
      );
    }),
  ).then((tokenDataArray) => {
    return findDuplicatedPropertyKeys(`{${tokenDataArray.join(",")}}`);
  });
    t.deepEqual(result, []);
});
