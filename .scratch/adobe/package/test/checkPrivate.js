

import test from "ava";
import { getFileTokens } from "../index.js";

test("ensure all color-palette.json tokens are private", async (t) => {
  const tokenData = await getFileTokens("color-palette.json");
  const result = Object.keys(tokenData).filter(
    (tokenName) => !Object.hasOwn(tokenData[tokenName], "private"),
  );
  t.deepEqual(result, []);
});
