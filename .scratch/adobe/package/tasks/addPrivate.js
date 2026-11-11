
import { getFileTokens, writeJson, __dirname } from "../index.js";
import { resolve } from "path";

const tokenData = await getFileTokens("color-palette.json");
const result = {};

for (const [key, value] of Object.entries(tokenData)) {
  result[key] = { ...value, ...{ private: true } };
}

writeJson(`${resolve(__dirname, "./src")}/color-palette.json`, result);
