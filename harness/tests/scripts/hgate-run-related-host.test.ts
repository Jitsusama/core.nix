/**
 * hgate-run.sh, told MERGED=1, running again on the hosts' runtime the
 * tests of a path both moved that ran no case: a host's test runs none
 * in the related step, which has no runtime, so a head beside a change
 * main made to a file a host's test reaches was turned back with every
 * test green (17 December: 31 files over lib/mesh/sense.ts). Main's
 * related-host.sh runs those files where the room holds a runtime and
 * mycelium's client, and the run counts what they did there. Run as
 * hgate-run-by-tests.test.ts runs the script, with the same stand-in
 * pnpm, whose `vitest run` says what it was handed.
 */

import { execFile } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
// Imported only to be named, so `--changed` runs this file when the
// script it runs, the one that script runs for the hosts' tests, what
// that one reads in, or the stand-in for the tests, changes alone.
import "../../scripts/hgate-run.sh";
import "../../scripts/related-host.sh";
import "../../scripts/host-attach.sh";
import "./hgate-run-related.sh";
import { scriptsAtTop } from "./support/gate-folder.ts";
import { program } from "./support/gate-there.ts";
import { type Kept, keptGone, read, SLOW } from "./support/hgate-run.ts";
import { bothWrote, LONG, line, ruled, weighed } from "./support/merged-run.ts";

afterEach(keptGone);

const PATH = "lib/mesh/sense.ts";
const HOSTS = "tests/host/quit.test.ts";
const STAND_IN = join(import.meta.dirname, "hgate-run-related.sh");
/** A script of the gate as the repository keeps it, which a main hands a run. */
const keptScript = (name: string): string =>
	readFileSync(join(scriptsAtTop(), name), "utf8");

/** Where the stand-in says what its `vitest run` was handed. */
const handed = (on: Kept): string => join(on.bin, "related-host-words");

/**
 * A machine whose main keeps the list for the tests, the gate's two
 * scripts for the hosts' tests and `more`, where both moved PATH, the
 * related tests ran a case in one file and none in a host's, and pnpm
 * is the stand-in: the machine and the head.
 */
async function parted(more: Record<string, string> = {}) {
	const on = await ruled({
		"scripts/both-moved-by-tests.txt": keptScript("both-moved-by-tests.txt"),
		"scripts/related-host.sh": keptScript("related-host.sh"),
		"scripts/host-attach.sh": keptScript("host-attach.sh"),
		[PATH]: LONG,
		relates: `passed tests/a.test.ts\nskipped ${HOSTS}\n`,
		...more,
	});
	program(on.bin, "pnpm", `#!/usr/bin/env bash\nexec bash ${STAND_IN} "$@"\n`);
	const { head } = await bothWrote(on, PATH);
	return { on, head };
}

/** Links a runtime for the hosts where `on`'s state says one is, and names it. */
function runtime(on: Kept): string {
	const built = join(on.state, "built");
	mkdirSync(join(on.state, "pi-host"), { recursive: true });
	mkdirSync(built);
	symlinkSync(built, join(on.state, "pi-host", "runtime"));
	return built;
}

/** Puts mycelium's client, a build, first on `on`'s PATH, and names it. */
function client(on: Kept): string {
	program(on.bin, "mycelium", "a build\n");
	return join(on.bin, "mycelium");
}

/** How a run of the merged tree at `head` ended, the stand-in told where to speak. */
const tested = (on: Kept, head: string, given: NodeJS.ProcessEnv = {}) =>
	weighed(on, head, {
		FAKE_RELATED: join(on.bin, "related-words"),
		FAKE_RELATED_HOST: handed(on),
		...given,
	});

const UNRUN = `\nrelated-unrun ${HOSTS}\nrelated: 1 test file(s) that reach a path both moved ran no case over what git made of the two, each on a line above opening 'related-unrun ', as a host's runs none with no runtime to run on, so they judged nothing of it and no line is left: `;

describe(
	"hgate-run.sh running again the tests of a path both moved that ran no case",
	SLOW,
	() => {
		it("runs them on the room's runtime with its client, as the gate runs the hosts' tests, and counts the ones that passed there", async () => {
			const { on, head } = await parted({
				"host-relates": `passed ${HOSTS}\n`,
			});
			const built = runtime(on);
			const attach = client(on);

			const { code, result } = await tested(on, head, {
				PI_HOST_WORKERS: "3",
			});

			expect(code).toBe(0);
			expect(read(handed(on))).toBe(
				[
					"exec vitest run --project unit --project process",
					"--reporter=default --reporter=json",
					`--outputFile.json=${join(on.run, "out", "related-host.json")}`,
					`${join(on.run, "work", HOSTS)}\nin work\nruntime ${built} client ${attach}\nrequired 1 twice 1 workers 3\n`,
				].join(" "),
			);
			expect(result).toMatch(/\npart related-host rc=0 began \S+ ended \S+\n/);
			expect(result).toContain(
				`\nrelated-host: 1 test file(s) that ran no case run again on the hosts' runtime ${built}\n`,
			);
			expect(result).toContain(
				"related: 2 test file(s) that reach the 1 path(s) both moved passed over what git made of the two\n",
			);
			expect(result).not.toContain("related-unrun ");
			expect(line(on, head)).toMatch(/\ntests 2 rc=0\nrc=0\n$/);
		});

		it("asks for a file for each two cores where nothing says how many run at once", async () => {
			const { on, head } = await parted({
				"host-relates": `passed ${HOSTS}\n`,
			});
			runtime(on);
			client(on);

			const { code } = await tested(on, head);

			expect(code).toBe(0);
			expect(read(handed(on))).toMatch(/ twice 1 workers [1-9][0-9]*\n$/);
		});

		it("ends as they did where one fails there, naming it and the log that says how", async () => {
			const { on, head } = await parted({
				"host-relates": `failed ${HOSTS}\n`,
				"host-ends": "1\n",
			});
			runtime(on);
			client(on);

			const { code, result } = await tested(on, head);

			expect(code).toBe(1);
			expect(result).toMatch(/\npart related-host rc=1 began \S+ ended \S+\n/);
			expect(result).toContain(
				`\nrelated-failed ${HOSTS}\nrelated: vitest ended 1 over what git made of the two, where 1 test file(s) that reach a path both moved failed, each on a line above opening 'related-failed ', and out/related.log says how: `,
			);
			expect(line(on, head)).toBe("");
		});

		it("ends 90 where one runs no case there either, naming it", async () => {
			const { on, head } = await parted({
				"host-relates": `skipped ${HOSTS}\n`,
			});
			runtime(on);
			client(on);

			const { code, result } = await tested(on, head);

			expect(code).toBe(90);
			expect(result).toContain(UNRUN);
			expect(line(on, head)).toBe("");
		});

		it("ends 90 where the report there names no such file", async () => {
			const { on, head } = await parted();
			runtime(on);
			client(on);

			const { code, result } = await tested(on, head);

			expect(code).toBe(90);
			expect(result).toContain(UNRUN);
			expect(line(on, head)).toBe("");
		});

		it("ends 90 where they end well there and leave no report of which ran", async () => {
			const { on, head } = await parted({ "host-relates": "unsaid\n" });
			runtime(on);
			client(on);

			const { code, result } = await tested(on, head);

			expect(code).toBe(90);
			expect(result).toContain(
				"related: vitest ended 0 and left no report of which tests ran (out/related.json), so what ran isn't known and no line is left: out/related.log says what it said, and the run is laid again as it is\n",
			);
			expect(result).toContain(
				`\nrelated-host: the run on the hosts' runtime left no report of which files ran (${join(on.run, "out", "related-host.json")}), so related.json is taken away\n`,
			);
			expect(line(on, head)).toBe("");
		});

		it("runs none and ends 90 on a room that holds no runtime, saying so", async () => {
			const { on, head } = await parted({
				"host-relates": `passed ${HOSTS}\n`,
			});
			client(on);

			const { code, result } = await tested(on, head);

			expect(code).toBe(90);
			expect(read(handed(on)), "no test was run again").toBe("");
			expect(result).toContain(
				"\nrelated-host: this machine's link names no runtime for the hosts, so the 1 test file(s) that ran no case are run again on none\n",
			);
			expect(result).toContain(UNRUN);
			expect(line(on, head)).toBe("");
		});

		it("runs none and says nothing where every test the related tests found ran a case", async () => {
			const { on, head } = await parted({
				relates: "passed tests/a.test.ts\n",
				"host-relates": `passed ${HOSTS}\n`,
			});
			runtime(on);
			client(on);

			const { code, result } = await tested(on, head);

			expect(code).toBe(0);
			expect(read(handed(on)), "no test was run again").toBe("");
			expect(result).not.toContain("related-host");
			expect(read(join(on.run, "out", "related.log"))).toBe(
				"the stand-in's tests ran\n",
			);
			expect(line(on, head)).toMatch(/\ntests 1 rc=0\nrc=0\n$/);
		});

		it("runs none where main's gate holds no related-host.sh, as before it had one", async () => {
			const { on, head } = await parted({
				"scripts/related-host.sh": "",
				"host-relates": `passed ${HOSTS}\n`,
			});
			runtime(on);
			client(on);

			const { code, result } = await tested(on, head);

			expect(code).toBe(90);
			expect(read(handed(on)), "no test was run again").toBe("");
			expect(result).not.toContain("part related-host ");
			expect(result).toContain(UNRUN);
		});
	},
);

/** Where this machine keeps `tool`, by the PATH the tests run with. */
function toolAt(tool: string): string {
	for (const folder of (process.env.PATH ?? "").split(":")) {
		const at = join(folder, tool);
		if (folder !== "" && existsSync(at)) return at;
	}
	throw new Error(`no ${tool} on the PATH`);
}

describe("related-host.sh on a room whose PATH holds no mycelium", SLOW, () => {
	it("runs none and leaves the report as it was, saying so", async () => {
		const { on } = await parted();
		runtime(on);
		// A PATH of this test's own, holding what the script runs before
		// it looks for the client and the stand-in pnpm, and no mycelium.
		const tools = join(on.state, "tools");
		mkdirSync(tools);
		for (const tool of ["bash", "readlink", "node", "rm", "date"])
			symlinkSync(toolAt(tool), join(tools, tool));
		const report = join(on.run, "related.json");
		const first = JSON.stringify({
			testResults: [
				{
					name: join(on.checkout, HOSTS),
					status: "passed",
					assertionResults: [{ status: "skipped" }],
				},
			],
		});
		writeFileSync(report, first);

		const { stdout } = await promisify(execFile)(
			join(tools, "bash"),
			[join(scriptsAtTop(), "related-host.sh"), report],
			{
				cwd: on.checkout,
				env: {
					PATH: `${on.bin}:${tools}`,
					HOME: on.state,
					XDG_STATE_HOME: on.state,
					FAKE_RELATED_HOST: handed(on),
				},
			},
		);

		expect(stdout).toBe(
			"related-host: this room has no mycelium on its PATH, which the hosts' attach cases run, so the 1 test file(s) that ran no case are run again on none\n",
		);
		expect(read(handed(on)), "no test was run again").toBe("");
		expect(read(report)).toBe(first);
	});
});
