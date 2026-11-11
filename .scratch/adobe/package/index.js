

import { glob } from "glob";

import { basename, resolve } from "path";
import { readFile } from "fs/promises";
import * as url from "url";
import { writeFile } from "fs/promises";

export const __dirname = url.fileURLToPath(new URL(".", import.meta.url));

export const tokenFileNames = await glob(
  `${resolve(__dirname, "./src")}*.json`,
);

export const readJson = async (fileName) =>
  JSON.parse(await readFile(fileName, "utf8"));

export const writeJson = async (fileName, jsonData) => {
  const { format } = await import("prettier");
  await writeFile(
    fileName,
    await format(JSON.stringify(jsonData), { parser: "json-stringify" }),
  );
};

export const isDeprecated = (token) =>
  (Object.hasOwn(token, "deprecated") && token.deprecated == true) ||
  (Object.hasOwn(token, "sets") &&
    Object.values(token.sets).every(
      (setValue) =>
        Object.hasOwn(setValue, "deprecated") && setValue.deprecated == true,
    ));

export const getFileTokens = async (tokenFileName) =>
  await readJson(resolve(__dirname, "src", tokenFileName));

export const getTokensByFile = async () => {
  const result = {};
  await Promise.all(
    tokenFileNames.map(async (filePath) => {
      const fileName = basename(filePath);
      result[fileName] = await readJson(filePath);
    }),
  );
  return result;
};

export const getAllTokens = async () => {
  return await Promise.all(tokenFileNames.map(getFileTokens)).then(
    (tokenFileDataAr) => {
      return tokenFileDataAr.reduce(
        (tokenDataAcc, tokenFileData) => ({
          ...tokenDataAcc,
          ...tokenFileData,
        }),
        {},
      );
    },
  );
};
