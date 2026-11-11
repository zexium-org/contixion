



import fs, { existsSync, mkdirSync } from "fs";
import { join } from "path";
const fsp = fs.promises;

import fg from "fast-glob";

import { processCSS } from "../../tasks/component-builder.js";
import { fetchContent } from "../../tasks/utilities.js";

import "colors";


function generateTagline({ name, version } = {}) {
	if (!name) return "";
	if (!version) return `\n\n`;
	return `\n\n`;
}


async function index(inputGlob, outputPath, { cwd = process.cwd(), clean = false } = {}) {
		const packageJson = await fsp.readFile(join(cwd, "package.json"), "utf-8").then(JSON.parse);

	const inputs = await fg(inputGlob, { cwd });
	const contents = inputs.map(input => `@import "@spectrum-css/tokens/${input}";`).join("\n");
	if (!contents) return;

	return processCSS(contents, undefined, outputPath, {
		cwd,
		clean,
		configPath: cwd,
		map: false,
		customTagline: generateTagline(packageJson),
	});
}


async function appendCustomOverrides({ cwd = process.cwd(), packageJson = {} } = {}) {
	const promises = [];

		const customFiles = await fg(["*-vars.css"], { cwd: join(cwd, "custom"), onlyFiles: true });
	const globalFiles = await fg(["*-vars.css"], { cwd: join(cwd, "dist", "css"), onlyFiles: true });

		const combinedFiles = [...new Set([...customFiles, ...globalFiles])];
	for (const file of combinedFiles) {
				const combinedContent = await fetchContent([
			join("dist", "css", file),
			join("custom", file)
		], { cwd, shouldCombine: true });

		if (!combinedContent || !combinedContent?.[0]?.content) continue;

		promises.push(
			processCSS(combinedContent[0].content, join(cwd, "dist", "css", file), join(cwd, "dist", "css", file), {
				cwd,
				configPath: cwd,
				customTagline: generateTagline(packageJson),
			})
		);
	}

	return Promise.all(promises);
}


async function main({
	cwd = process.cwd(),
	clean,
} = {}) {
	const key = `[build] ${"@spectrum-css/tokens".cyan} index`;
	console.time(key);

	const compiledOutputPath = join(cwd, "dist");

		if (!existsSync(compiledOutputPath)) {
		mkdirSync(compiledOutputPath);
	}

		const packageJson = await fsp.readFile(join(cwd, "package.json"), "utf-8").then(JSON.parse);

		return appendCustomOverrides({ packageJson, cwd }).then(async (r) =>
		Promise.all([
			index(
				[join("dist", "css", "*-vars.css")],
				join(compiledOutputPath, "css", "index.css"),
				{ cwd, clean, packageJson }
			)
		]).then((reports) => {
			const logs = [reports, r].flat(Infinity).filter(Boolean);

			console.log(`\n\n${key} 🔨`);
			console.log(`${"".padStart(30, "-")}`);

			if (logs && logs.length > 0) {
				logs.forEach(log => {
										console.log(log.replace(/(\.\.\/)+tokens\				});
			}
			else console.log("No assets created.".gray);

			console.log(`${"".padStart(30, "-")}`);
			console.timeEnd(key);
			console.log("");
		}).catch((err) => {
			console.log(`\n\n${key} 🔨`);
			console.log(`${"".padStart(30, "-")}`);

			console.trace(err);

			console.log(`${"".padStart(30, "-")}`);
			console.timeEnd(key);
			console.log("");

			process.exit(1);
		})
	);
}

main();

export { main as default };
