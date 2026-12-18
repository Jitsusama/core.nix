/**
 * The pass a session starts runs apart from it, by this very node,
 * and what it prints is kept in a log that is emptied once it is
 * long.
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import {
	PASS_LOG_MOST_BYTES,
	startPass,
} from "../../../extensions/shell-workflow/compiled-code.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";
import { until } from "../../support/until.ts";

const scratch = scratchFolder("compiled-code-pass-");

it("runs the pass apart from the session, its line kept in the log", async () => {
	const folder = scratch();
	// A stand-in for the pass's script, which says what it was run with.
	const script = join(folder, "pass.mjs");
	const ran = join(folder, "ran.json");
	writeFileSync(
		script,
		`import { writeFileSync } from "node:fs";
console.log("a pass's line");
writeFileSync(${JSON.stringify(ran)}, JSON.stringify(process.argv.slice(2)));
`,
	);
	const log = join(folder, "state", "passes.log");

	startPass(log, script);

	await until("the pass to have run", () => existsSync(ran));
	expect(
		JSON.parse(readFileSync(ran, "utf8")),
		"it is given no folder",
	).toEqual([]);
	await until("its line to be kept", () =>
		readFileSync(log, "utf8").includes("a pass's line\n"),
	);
});

it("empties a log past the most it keeps before the pass writes to it", async () => {
	const folder = scratch();
	const script = join(folder, "pass.mjs");
	writeFileSync(script, `console.log("the newest pass");\n`);
	const log = join(folder, "passes.log");
	writeFileSync(log, "x".repeat(PASS_LOG_MOST_BYTES + 1));

	startPass(log, script);

	await until("the newest line alone to stand", () =>
		readFileSync(log, "utf8").startsWith("the newest pass\n"),
	);
});
