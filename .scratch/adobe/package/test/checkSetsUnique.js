

import test from "ava";
import { getAllTokens, isDeprecated } from "../index.js";

test("Single set properties shouldn't be deprecated", async (t) => {
  const tokens = await getAllTokens();
  const failingTokens = [];
  for (const [tokenName, token] of Object.entries(tokens)) {
    if (
      Object.hasOwn(token, "sets") &&
      !isDeprecated(token) &&
      JSON.stringify(token.sets).indexOf("deprecated") > -1 &&
      !Object.values(token.sets).every((setValue) =>
        Object.hasOwn(setValue, "deprecated"),
      )
    ) {
      failingTokens.push(tokenName);
    }
  }
  t.deepEqual(failingTokens, []);
});

test("Sets should have unique values", async (t) => {
  const tokens = await getAllTokens();
  const result = Object.keys(tokens).filter((tokenName) => {
    const token = tokens[tokenName];
    if (Object.hasOwn(token, "sets") && !isDeprecated(token)) {
      const setValues = Object.keys(token.sets).reduce(
        (accumulator, currentValue) =>
          currentValue != "wireframe"
            ? [...accumulator, token.sets[currentValue].value]
            : accumulator,
        [],
      );
      if (setValues.length != new Set(setValues).size) {
        return true;
      }
    } else {
      return false;
    }
  });
  t.deepEqual(result, [], `${result.length} Duplicate sets found`);
});
