/**
 * A run's standard error made to order the stripped-source cache's
 * start against the TypeScript node loads, for the tests of each entry
 * that must start the cache first.
 */

/** What the start module says once it has run, under {@link recordingStart}. */
export const STARTED = "stripped-source cache started";

/**
 * node's `--import` of a load hook that has the stripped-source cache's
 * start module say {@link STARTED} once it has run, and that names each
 * TypeScript file node loads past it, so a run's standard error orders
 * the cache's start against the TypeScript it must come before.
 */
export function recordingStart(): string {
	const code = [
		'import { registerHooks } from "node:module";',
		"registerHooks({ load(url, context, next) {",
		"\tconst loaded = next(url, context);",
		'\tif (url.endsWith("/lib/internal/stripped-source-start.mjs"))',
		`\t\treturn { ...loaded, source: String(loaded.source) + ${JSON.stringify(`\nprocess.stderr.write(${JSON.stringify(`${STARTED}\n`)});\n`)} };`,
		'\tif (/\\.m?ts$/.test(url)) process.stderr.write("loaded " + url + "\\n");',
		"\treturn loaded;",
		"} });",
	].join("\n");
	return `--import=data:text/javascript,${encodeURIComponent(code)}`;
}
