

import StyleDictionary from "style-dictionary";
import {
  JsonSetsFormatter,
  NameKebabTransfom,
  DroverJsonFormatter,
  AttributeSetsTransform,
} from "style-dictionary-sets";

StyleDictionary.registerTransform(AttributeSetsTransform);
StyleDictionary.registerTransform(NameKebabTransfom);
StyleDictionary.registerFormat(JsonSetsFormatter);
StyleDictionary.registerFormat(DroverJsonFormatter);

StyleDictionary.extend({
  source: ["src/**/*.json"],
  platforms: {
    JSON: {
      buildPath: "dist/json/",
      transforms: [NameKebabTransfom.name],
      files: [
        {
          destination: "variables.json",
          format: JsonSetsFormatter.name,
          options: {
            showFileHeader: false,
            outputReferences: true,
          },
        },
      ],
    },
    Drover: {
      buildPath: "dist/json/",
      transforms: [AttributeSetsTransform.name, NameKebabTransfom.name],
      files: [
        {
          destination: "drover.json",
          format: "drover/json/sets",
          options: {
            showFileHeader: false,
            outputReferences: true,
          },
        },
      ],
    },
  },
}).buildAllPlatforms();
