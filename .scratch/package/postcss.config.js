

import postcssConfig from "../postcss.config.js";

export default (options) => postcssConfig({
	...options,
	env: "production",
	map: false,
	additionalPlugins: {
		"@spectrum-tools/postcss-rgb-mapping": {
			colorFunctionalNotation: false,
		},
		"postcss-sorting": {
			order: ["custom-properties", "declarations", "at-rules", "rules"],
			"properties-order": "alphabetical",
		},
	},
});
