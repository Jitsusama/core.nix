/**
 * pi-here as the desk's shell runs it: node running the script with
 * the one act, the machine's word found by the login's own folders,
 * one line said and the status the shell reads.
 */

import { spawn } from "node:child_process";
import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	DESK_STATUS,
	DESK_WORD_HELP,
} from "../../lib/internal/away/desk-word.ts";
import {
	hereMarkPath,
	publishMachineWord,
	readMachineWord,
} from "../../lib/internal/away/machine.ts";

const SCRIPT = join(import.meta.dirname, "..", "..", "scripts", "pi-here.ts");

let home: string;

/** Where the machine's word lies for a login whose state is under `home`. */
const word = (): string =>
	join(
		home,
		"state",
		"pi",
		"agentic-harness.pi",
		"away-workflow",
		"machine.json",
	);

/** The runtime folder the run is told of, where a desktop keeps its mark. */
const runtime = (): string => join(home, "runtime");

beforeEach(() => {
	home = mkdtempSync(join(tmpdir(), "pi-here-home-"));
	mkdirSync(runtime());
});

/** Leave the desktop's mark that someone is at the keys, as of now. */
function someoneAtTheKeys(): void {
	writeFileSync(join(runtime(), "someone-at-the-machine"), "");
}

afterEach(() => {
	rmSync(home, { recursive: true, force: true });
});

/** A run of pi-here: what it printed, said and exited with. */
interface Run {
	code: number | null;
	stdout: string;
	stderr: string;
}

/** Runs pi-here with `args`, in a login with `env` laid over its own. */
function piHere(
	args: readonly string[],
	env: Record<string, string> = {},
): Promise<Run> {
	return ran(SCRIPT, args, env);
}

/** Runs `script` as the desk's shell runs pi-here. */
function ran(
	script: string,
	args: readonly string[] = [],
	env: Record<string, string> = {},
): Promise<Run> {
	const child = spawn(
		"node",
		["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", script, ...args],
		{
			env: {
				PATH: process.env.PATH,
				HOME: home,
				XDG_STATE_HOME: join(home, "state"),
				XDG_RUNTIME_DIR: runtime(),
				...env,
			},
		},
	);
	let stdout = "";
	let stderr = "";
	child.stdout.on("data", (part) => {
		stdout += String(part);
	});
	child.stderr.on("data", (part) => {
		stderr += String(part);
	});
	return new Promise<Run>((resolve) => {
		child.on("close", (code) => resolve({ code, stdout, stderr }));
	});
}

/** How long a run may take on a busy machine before it is given up on. */
const RUN_WITHIN = { timeout: 60_000 };

describe("pi-here", () => {
	it(
		"ends the machine's absence and says so on one line",
		RUN_WITHIN,
		async () => {
			const left = new Date("2026-12-12T09:00:00.000Z");
			publishMachineWord({ since: left.toISOString() }, left, word());
			someoneAtTheKeys();

			const run = await piHere(["back"]);

			expect(run.stderr).toBe("");
			expect(run.stdout).toMatch(
				/^pi-here: marked here at \S+: the absence said at 2026-12-12T09:00:00\.000Z is over for every session on this machine\n$/,
			);
			expect(run.code).toBe(0);
			expect(readMachineWord(word())).toEqual({
				at: expect.any(String),
				by: expect.stringMatching(
					/^said back by a press at the desk's shell, run by process \d+, the desk's mark fresh$/,
				),
			});
			expect(readFileSync(hereMarkPath(word()), "utf8")).toBe("here");
		},
	);

	it(
		"marks nothing and ends 23 where the desktop's mark says nobody is at the keys",
		RUN_WITHIN,
		async () => {
			const left = new Date("2026-12-12T09:00:00.000Z");
			publishMachineWord({ since: left.toISOString() }, left, word());

			const run = await piHere(["back"]);

			expect(run.stdout).toBe("");
			expect(run.stderr).toMatch(
				/^pi-here: nothing was marked: the desktop's own mark says nobody .*\n$/,
			);
			expect(run.code).toBe(23);
			expect(readMachineWord(word())?.away).toEqual({
				since: left.toISOString(),
			});
			expect(readFileSync(hereMarkPath(word()), "utf8")).toBe("away");
		},
	);

	it(
		"marks nothing and ends 22 where the press was shown a leave older than the one that stands",
		RUN_WITHIN,
		async () => {
			const left = new Date("2026-12-12T09:00:00.000Z");
			publishMachineWord({ since: left.toISOString() }, left, word());
			someoneAtTheKeys();

			const run = await piHere(["back", "--marked", "1797000000000"]);

			expect(run.stdout).toBe("");
			expect(run.stderr).toMatch(
				/^pi-here: nothing was marked: the mark at \S+ says away and is dated 2026-12-12T09:00:00\.000Z, after 2026-12-11T14:40:00\.000Z, the time of the leave this press was shown, .*\n$/,
			);
			expect(run.code).toBe(22);
			expect(readFileSync(hereMarkPath(word()), "utf8")).toBe("away");
		},
	);

	it(
		"ends 21 on a cloud machine, where the mark is left as it was",
		RUN_WITHIN,
		async () => {
			const left = new Date("2026-12-12T09:00:00.000Z");
			publishMachineWord({ since: left.toISOString() }, left, word());
			someoneAtTheKeys();

			const run = await piHere(["back"], {
				MYCELIUM_WORKER_SOCKET: join(home, "worker.sock"),
			});

			expect(run.stdout).toBe("");
			expect(run.stderr).toMatch(/^pi-here: this is a cloud machine, .*\n$/);
			expect(run.code).toBe(21);
			expect(readFileSync(hereMarkPath(word()), "utf8")).toBe("away");
		},
	);

	it("ends 2 when asked wrongly, naming the call", RUN_WITHIN, async () => {
		expect(await piHere([])).toEqual({
			code: 2,
			stdout: "",
			stderr: "pi-here: no act was named: run `pi-here back`\n",
		});
	});

	it(
		"is told by its status from a run node itself ended",
		RUN_WITHIN,
		async () => {
			const unparsed = join(home, "unparsed.ts");
			const thrown = join(home, "thrown.ts");
			writeFileSync(unparsed, "const nothing = ;\n");
			writeFileSync(thrown, 'throw new Error("no");\n');

			const ends = [
				await ran(unparsed),
				await ran(thrown),
				await ran(join(home, "nowhere.ts")),
			];

			expect(ends.map((run) => run.code)).toEqual([1, 1, 1]);
			expect(Object.values(DESK_STATUS)).not.toContain(1);
			for (const run of ends) {
				expect(run.stderr.trimEnd().split("\n").at(-1)).not.toMatch(
					/^pi-here: /,
				);
			}
		},
	);

	it("says its help on stdout", RUN_WITHIN, async () => {
		expect(await piHere(["--help"])).toEqual({
			code: 0,
			stdout: DESK_WORD_HELP,
			stderr: "",
		});
	});
});
