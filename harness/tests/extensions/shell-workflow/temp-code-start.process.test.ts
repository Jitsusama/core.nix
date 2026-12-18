/**
 * The pass a session starts runs apart from it, by this very node,
 * and what it prints is kept in a log that is emptied once it is
 * long.
 */
import {
	existsSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import {
	PASS_LOG_MOST_BYTES,
	startPass,
} from "../../../extensions/shell-workflow/temp-code.ts";

let folder = "";

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "temp-code-pass-"));
});

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

/** Wait, a look every 20 ms, for `holds`, five seconds at the most. */
async function until(what: string, holds: () => boolean): Promise<void> {
	const end = Date.now() + 5000;
	while (!holds()) {
		if (Date.now() > end) throw new Error(`waited 5 s for ${what}`);
		// Not a wait for a set time: a look again at what a process writes.
		await new Promise((resolve) => setTimeout(resolve, 20));
	}
}

it("runs the pass apart from the session, its line kept in the log", async () => {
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
	const script = join(folder, "pass.mjs");
	writeFileSync(script, `console.log("the newest pass");\n`);
	const log = join(folder, "passes.log");
	writeFileSync(log, "x".repeat(PASS_LOG_MOST_BYTES + 1));

	startPass(log, script);

	await until("the newest line alone to stand", () =>
		readFileSync(log, "utf8").startsWith("the newest pass\n"),
	);
});
