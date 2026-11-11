

import { dirname, join, sep } from "path";

import StyleDictionary from "style-dictionary";
import {
	AttributeSetsTransform,
	CSSOpenTypeTransform,
	CSSSetsFormatter,
	DataJsonFormatter,
	NameKebabTransfom,
} from "./utilities/index.js";

StyleDictionary.registerTransform(CSSOpenTypeTransform);
StyleDictionary.registerTransform(NameKebabTransfom);
StyleDictionary.registerTransform(AttributeSetsTransform);

StyleDictionary.registerFormat(CSSSetsFormatter);
StyleDictionary.registerFormat(DataJsonFormatter);


const tokensPath = import.meta.resolve("@adobe/spectrum-tokens/package.json")?.replace(/file:\/\const tokensDir = dirname(tokensPath);

export default {
	source: [join(tokensDir, "src", "*.json")],
	hooks: {
		transforms: {
			[AttributeSetsTransform.name]: AttributeSetsTransform,
			[NameKebabTransfom.name]: NameKebabTransfom,
			[CSSOpenTypeTransform.name]: CSSOpenTypeTransform,
		},
	},
	platforms: {
		css: {
			buildPath: join("dist", "css") + sep,
			transforms: [
				AttributeSetsTransform.name,
				NameKebabTransfom.name,
				CSSOpenTypeTransform.name,
			],
			prefix: "spectrum",
			files: [
				{
					format: "css/sets",
					options: { showFileHeader: false, outputReferences: true },
					destination: "global-vars.css",
					filter: (token) => {
						const tokenSets = token.path.filter((_, idx, array) => array[idx - 1] == "sets");
						if (tokenSets.includes("wireframe")) return false;
						if (tokenSets.length === 0) return true;
						return false;
					},
				},
				{
					format: "css/sets",
					options: {
						showFileHeader: false,
						outputReferences: true,
						selector: ".spectrum--medium",
						sets: ["desktop"],
					},
					destination: "medium-vars.css",
					filter: (token) => {
						const tokenSets = token.path.filter((_, idx, array) => array[idx - 1] == "sets");
						if (tokenSets.includes("wireframe")) return false;
						if (!tokenSets.includes("desktop")) return false;
						if (tokenSets.length === 1) return true;
						return false;
					},
				},
				{
					format: "css/sets",
					options: {
						showFileHeader: false,
						outputReferences: true,
						selector: ".spectrum--large",
						sets: ["mobile"],
					},
					destination: "large-vars.css",
					filter: (token) => {
												const tokenSets = token.path.filter((_, idx, array) => array[idx - 1] == "sets");
						if (tokenSets.includes("wireframe")) return false;
						if (!tokenSets.includes("mobile")) return false;
						if (tokenSets.length === 1) return true;
						return false;
					},
				},
				{
					format: "css/sets",
					options: {
						showFileHeader: false,
						outputReferences: true,
						selector: ".spectrum--light",
						sets: ["light"],
					},
					destination: "light-vars.css",
					filter: (token) => {
						const tokenSets = token.path.filter((_, idx, array) => array[idx - 1] == "sets");
						if (tokenSets.includes("wireframe")) return false;
						if (!tokenSets.includes("light")) return false;
						if (tokenSets.length === 1) return true;
						return false;
					},
				},
				{
					format: "css/sets",
					options: {
						showFileHeader: false,
						outputReferences: true,
						selector: ".spectrum--dark",
						sets: ["dark"],
					},
					destination: "dark-vars.css",
					filter: (token) => {
						const tokenSets = token.path.filter((_, idx, array) => array[idx - 1] == "sets");
						if (tokenSets.includes("wireframe")) return false;
						if (!tokenSets.includes("dark")) return false;
						if (tokenSets.length === 1) return true;
						return false;
					},
				},
			],
		},
		JSON: {
			buildPath: join("dist", "json") + sep,
			transforms: [
				AttributeSetsTransform.name,
				NameKebabTransfom.name,
				CSSOpenTypeTransform.name,
			],
			prefix: "spectrum",
			files: [
				{
					format: "json/sets",
					destination: "tokens.json",
					filter: (token) => {
						const tokenSets = token.path.filter((_, idx, array) => array[idx - 1] == "sets");
						if (tokenSets.includes("wireframe")) return false;
						return true;
					},
					options: {
						showFileHeader: false,
						outputReferences: true,
					},
				},
			],
		},
	},
};
