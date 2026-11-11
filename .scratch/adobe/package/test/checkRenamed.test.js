

import test from "ava";
import { getAllTokens } from "../index.js";

test("every renamed property should reference an existing token", async (t) => {
  const tokens = await getAllTokens();
  const allTokenNames = new Set(Object.keys(tokens));
  const invalid = [];

  for (const [tokenName, token] of Object.entries(tokens)) {
    if (Object.hasOwn(token, "renamed")) {
      if (!allTokenNames.has(token.renamed)) {
        invalid.push({ token: tokenName, renamed: token.renamed });
      }
    }
  }

  t.deepEqual(
    invalid,
    [],
    `${invalid.length} renamed values reference non-existent tokens`,
  );
});
