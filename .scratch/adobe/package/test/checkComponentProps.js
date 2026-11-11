

import { readFileSync } from "node:fs";
import test from "ava";
import { getFileTokens } from "../index.js";

const cascadeDecomposedKeys = new Set(
  ["color-component.tokens.json", "layout-component.tokens.json"].flatMap(
    (file) =>
      JSON.parse(
        readFileSync(
          new URL(`../../design-data/tokens/${file}`, import.meta.url),
        ),
      )
        .filter((t) => t.name?.anatomy && t.name?.legacyKey)
        .map((t) => t.name.legacyKey),
  ),
);

test("ensure all component tokens are have component data", async (t) => {
  const tokenData = {
    ...(await getFileTokens("layout-component.json")),
    ...(await getFileTokens("icons.json")),
  };
  const result = Object.keys(tokenData).filter((tokenName) => {
    if (cascadeDecomposedKeys.has(tokenName)) return false;
    const { component } = tokenData[tokenName];
    return !component || tokenName.indexOf(component) != 0;
  });
  t.deepEqual(result, []);
});
