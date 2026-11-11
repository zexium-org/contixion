

import crypto from "crypto"; import { writeFile, readFile } from "fs/promises";
import { tokenFileNames, writeJson } from "../index.js";

const VALUE = "value";
const UUID = "uuid";
const SETS = "sets";
const uuids = [];

function isObject(a) {
  return (
    !!a &&
    a.constructor &&
    (a.constructor === Object || a.constructor.name === "Object")
  );
}

function findUUIDs(json) {
  if (json[UUID]) {
    uuids.push(json[UUID]);
  }

  Object.keys(json).forEach((key) => {
    if (isObject(json[key])) {
      findUUIDs(json[key]);
    }
  });
}

function addUUIDs(json) {
    if (!json[UUID] && (json[VALUE] || json[SETS])) {
    while (!json[UUID] || uuids.includes(json[UUID])) {
      json[UUID] = crypto.randomUUID();     }

    uuids.push(json[UUID]);
  }

    Object.keys(json).forEach((key) => {
    if (isObject(json[key])) {
      addUUIDs(json[key]);
    }
  });
}

for (const fileName of tokenFileNames) {
  const fileData = await readFile(fileName, "utf8");
  const fileJSON = JSON.parse(fileData);

  findUUIDs(fileJSON);
}

for (const fileName of tokenFileNames) {
  const fileData = await readFile(fileName, "utf8");
  const fileJSON = JSON.parse(fileData);

  const existing = uuids.length;

  addUUIDs(fileJSON);

  await writeJson(fileName, fileJSON);

  if (uuids.length !== existing) {
    console.log(`  added: ${fileName} ${uuids.length - existing} uuids`);
  } else {
    console.log(`checked: ${fileName}`);
  }
}

console.log(`total: ${uuids.length} uuids`);
