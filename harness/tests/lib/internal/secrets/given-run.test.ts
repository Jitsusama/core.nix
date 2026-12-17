/**
 * A command run on this machine with a released value: the value
 * stands in its one variable, reaches it by no command line and no
 * file, and what it prints comes back masked.
 */

import { mkdtempSync, readdirSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { quoted } from "../../../../lib/internal/sandbox/sandbox-shell.ts";
import {
	type GivenRun,
	runGiven,
} from "../../../../lib/internal/secrets/given-run.ts";
import { MASK } from "../../../../lib/internal/secrets/masked.ts";

const VALUE = "s3cret value/+\nits second line";

let tree: string;

beforeEach(() => {
	tree = realpathSync(mkdtempSync(join(tmpdir(), "given-run-")));
});

afterEach(() => {
	rmSync(tree, { recursive: true, force: true });
});

/** A run in these cases, with `over` laid on it. */
function run(argv: readonly string[], over: Partial<GivenRun> = {}): GivenRun {
	return {
		argv,
		given: "TOKEN",
		tree,
		limitMs: 20_000,
		env: { PATH: process.env.PATH },
		shell: "bash",
		signal: new AbortController().signal,
		...over,
	};
}

const given = (): Buffer => Buffer.from(VALUE, "utf8");

describe("a command run here with a released value", () => {
	it("has the value whole in its one variable, and its output comes back masked", async () => {
		const ran = await runGiven(
			run(["bash", "-c", 'printf "%s|%s" "${#TOKEN}" "$TOKEN"']),
			given(),
		);

		expect(ran).toEqual({
			exit: 0,
			output: `${VALUE.length}|${MASK}`,
			cut: false,
		});
	});

	it("runs in its tree, with what it was started with and nothing of the value beside its variable", async () => {
		const ran = await runGiven(
			run(["bash", "-c", 'pwd; env | grep -c "s3cret"; cat'], {
				env: { PATH: process.env.PATH, KEPT: "kept" },
			}),
			given(),
		);

		// One variable holds it, on one line of `env`, and its input is
		// empty: the value came by it and is not left on it.
		expect(ran.output).toBe(`${tree}\n1\n`);
	});

	it("shows the value on no command line", async () => {
		const ran = await runGiven(
			run([
				"bash",
				"-c",
				"cat /proc/$PPID/cmdline /proc/$$/cmdline | tr '\\0' ' '",
			]),
			given(),
		);

		expect(ran.exit).toBe(0);
		expect(ran.output).not.toContain(MASK);
	});

	it("writes the value to no file in its tree", async () => {
		await runGiven(run(["true"]), given());

		expect(readdirSync(tree)).toEqual([]);
	});

	it("says the command's own exit and both of its outputs", async () => {
		const ran = await runGiven(
			run(["bash", "-c", "echo out; echo err >&2; exit 3"]),
			given(),
		);

		expect(ran.exit).toBe(3);
		expect(ran.output).toContain("out\n");
		expect(ran.output).toContain("err\n");
	});

	it("runs the words as they are, never as a shell line", async () => {
		const ran = await runGiven(
			run(["printf", "%s", '$TOKEN; it\'s "quoted" && echo more']),
			given(),
		);

		expect(ran.output).toBe('$TOKEN; it\'s "quoted" && echo more');
	});

	it("runs inside the wrap the session's commands run in", async () => {
		const ran = await runGiven(
			run(["bash", "-c", 'printf "%s %s" "$WRAPPED" "${#TOKEN}"'], {
				wrap: (command) => `WRAPPED=yes bash -c ${quoted(command)}`,
			}),
			given(),
		);

		expect(ran.output).toBe(`yes ${VALUE.length}`);
	});

	it("is stopped at its limit, with no exit to say", async () => {
		const ran = await runGiven(
			run(["bash", "-c", "echo started; sleep 30"], { limitMs: 300 }),
			given(),
		);

		expect(ran).toEqual({ exit: null, output: "started\n", cut: false });
	});

	it("is stopped when its ask is taken back, and says so", async () => {
		const stop = new AbortController();
		const running = runGiven(
			run(["bash", "-c", "sleep 30"], { signal: stop.signal }),
			given(),
		);
		stop.abort();

		expect(await running).toMatchObject({ exit: null, stopped: true });
	});

	it.each([
		["a name a command's start reads", "PATH"],
		["a name that is shell text", "X; rm -rf ."],
	])("runs nothing for %s as its variable", async (_what, name) => {
		const ran = await runGiven(run(["true"], { given: name }), given());

		expect(ran).toMatchObject({ exit: null, refused: expect.any(String) });
	});

	it("runs nothing for a value holding a byte no variable holds", async () => {
		const ran = await runGiven(run(["true"]), Buffer.from("a\0b"));

		expect(ran).toMatchObject({ exit: null, refused: expect.any(String) });
	});

	it("says a shell that can't be started, and runs nothing", async () => {
		const ran = await runGiven(
			run(["true"], { shell: join(tree, "no-shell") }),
			given(),
		);

		expect(ran).toMatchObject({ exit: null, refused: expect.any(String) });
	});
});
