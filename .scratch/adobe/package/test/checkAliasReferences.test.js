

import test from "ava";
import { getAllTokens } from "../index.js";

const ALIAS_PATTERN = /^\{([^}]+)\}$/;

function collectAliasRefs(obj, path = "") {
  const refs = [];
  if (typeof obj.value === "string") {
    const match = obj.value.match(ALIAS_PATTERN);
    if (match) {
      refs.push({ ref: match[1], path: path || "value" });
    }
  }
  if (obj.sets) {
    for (const [setName, setValue] of Object.entries(obj.sets)) {
      refs.push(...collectAliasRefs(setValue, `${path}sets.${setName}.`));
    }
  }
  return refs;
}

test("every alias reference should resolve to an existing token", async (t) => {
  const tokens = await getAllTokens();
  const allTokenNames = new Set(Object.keys(tokens));
  const invalid = [];

  for (const [tokenName, token] of Object.entries(tokens)) {
    const refs = collectAliasRefs(token);
    for (const { ref, path } of refs) {
      if (!allTokenNames.has(ref)) {
        invalid.push({ token: tokenName, ref, path });
      }
    }
  }

  t.deepEqual(
    invalid,
    [],
    `${invalid.length} alias references point to non-existent tokens`,
  );
});
