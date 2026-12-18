/**
 * How a parked arrival ends on this machine where it doesn't park:
 * nothing started for an arrival that wasn't whole, and otherwise the
 * session's pi, with the flags an awake pack was started with, in the
 * folder it arrived in and under the fence it left under, in this
 * process's place or, where it can't be replaced, as its child whose
 * end is this one's; or no pi at all where a launcher starts it, and
 * the arrival's own last words. The parked end is held through the script
 * (`tests/scripts/pi-carry-lands-parked.process.test.ts`).
 */

import {
	chmodSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	type ArrivedParked,
	landedParked,
	landedRecordOf,
	startsInPlace,
} from "../../../../lib/internal/carry/parked-here.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-pi-here";
const QUEST = "QEST-20261218-HERE01";

const made: string[] = [];
afterEach(() => removeAll(made));

/** The name its log goes by, which a done file that names a session to arrive says. */
const LOG = "2026-12-18T14-00-00-000Z_01a19111-pi-here.jsonl";

/**
 * An arrival that ended, its done file saying `parked` of a session at
 * rest and whatever else `more` says of it, run under `env`.
 */
function arrived(
	parked: Record<string, unknown>,
	whole = true,
	more: Record<string, unknown> = {},
	env: NodeJS.ProcessEnv = {},
) {
	const top = folder(made, "here");
	const handover = join(top, "handover");
	const scratch = join(top, "scratch");
	mkdirSync(handover);
	mkdirSync(scratch);
	writeFileSync(
		doneFileOf(handover, SESSION),
		JSON.stringify({
			session: SESSION,
			quest: QUEST,
			cwd: "~/work",
			trees: [],
			sessionFile: LOG,
			landsParked: true,
			parked: {
				addresses: ["HU14ZQ"],
				parkedAt: "2026-12-18T14:00:00.000Z",
				...parked,
			},
			...more,
		}),
	);
	const said: object[] = [];
	const started: (readonly string[])[] = [];
	const startedAt: object[] = [];
	const given: ArrivedParked = {
		whole,
		quest: QUEST,
		from: "osprey",
		session: SESSION,
		handover,
		scratch,
		home: top,
		copyHere: false,
		say: (line) => said.push(line),
		pid: process.pid,
		env,
		starts: async (command, at) => {
			started.push(command);
			startedAt.push(at);
			return 3;
		},
	};
	return { given, said, started, startedAt, scratch };
}

describe("a parked arrival that doesn't park", () => {
	it("starts nothing and says nothing where the arrival wasn't whole", async () => {
		const one = arrived({}, false);

		expect(await landedParked(one.given)).toBe(1);
		expect([one.started, one.said]).toEqual([[], []]);
	});

	it("starts the session's pi, says the step refused, keeps it, and ends as that pi ended", async () => {
		const one = arrived({});

		const code = await landedParked(one.given);

		expect(code, "what its pi ended with").toBe(3);
		expect(one.started).toEqual([["pi", "--session", SESSION]]);
		// No record of this arrival says it came whole.
		// It names the machine it left: what lands, or doesn't, is told by the pair.
		const line = {
			kind: "landed",
			session: SESSION,
			from: "osprey",
			parked: false,
			step: "record",
			why: "This arrival's record doesn't say it came whole.",
			ms: expect.any(Number),
		};
		expect(one.said).toEqual([line]);
		expect(
			JSON.parse(readFileSync(landedRecordOf(one.scratch, SESSION), "utf8")),
		).toEqual({ at: expect.any(String), from: "osprey", ...line });
	});

	it("starts it in the folder it arrived in, told its hypha, under the fence it left under", async () => {
		const fenced = arrived({}, true, { fence: "strict" });
		const unfenced = arrived({}, true, { fence: "none" });
		const unsaid = arrived({}, true);

		for (const one of [fenced, unfenced, unsaid]) await landedParked(one.given);

		// No tree came with it, so it arrived in its hypha's scratch.
		expect(fenced.startedAt).toEqual([
			{ cwd: fenced.scratch, sandbox: "strict", quest: QUEST },
		]);
		expect(
			unfenced.startedAt,
			"one that ran unfenced is started so where its hold names no fence",
		).toEqual([{ cwd: unfenced.scratch, sandbox: "off", quest: QUEST }]);
		expect(
			unsaid.startedAt,
			"one whose done file says no fence starts as this process runs",
		).toEqual([{ cwd: unsaid.scratch, sandbox: undefined, quest: QUEST }]);
	});

	it.each<[string, string, string | undefined]>([
		// Its hold's own fence, what its done file says, what it is set to.
		["strict", "none", undefined],
		["strict", "fence", undefined],
		["fence", "none", undefined],
		["fence", "strict", "strict"],
		["off", "fence", "fence"],
	])(
		"never loosens the fence its hold was started in: in %s, having left under %s",
		async (holds, left, sets) => {
			const one = arrived({}, true, { fence: left }, { PI_SANDBOX: holds });

			await landedParked(one.given);

			expect(one.startedAt).toMatchObject([{ sandbox: sets }]);
		},
	);

	it("starts nothing, and ends 1, where the fence it left under can't be told", async () => {
		// A done file that names no session to arrive says no fence of one.
		const one = arrived({}, true, { sessionFile: undefined });

		expect(await landedParked(one.given)).toBe(1);
		expect(one.started, "rather than start it looser").toEqual([]);
	});

	it("keeps how it landed through no folder made a link", async () => {
		const one = arrived({});
		const outside = folder(made, "outside");
		// A fenced command of the hypha can write its scratch.
		symlinkSync(outside, join(one.scratch, "arrivals"));

		await landedParked(one.given);

		expect(readdirSync(outside), "nothing is written where it leads").toEqual(
			[],
		);
		expect(one.said, "and how it landed is still said").toMatchObject([
			{ kind: "landed", parked: false },
		]);
	});

	it("starts no pi where a launcher starts it, and ends as the arrival's last words were said", async () => {
		const one = arrived({});
		const order: string[] = [];

		const code = await landedParked({
			...one.given,
			say: (line) => order.push(`said ${JSON.stringify(line).slice(0, 16)}`),
			awake: async () => {
				order.push("last words");
				return 0;
			},
		});

		expect(code).toBe(0);
		expect(one.started, "no pi").toEqual([]);
		expect(order, "how it landed is said before them").toEqual([
			'said {"kind":"landed"',
			"last words",
		]);
	});

	it("gives its pi the model flags an awake pack was started with", async () => {
		const one = arrived({ flags: ["--model", "opus", "--thinking", "high"] });

		await landedParked(one.given);

		expect(one.started).toEqual([
			["pi", "--session", SESSION, "--model", "opus", "--thinking", "high"],
		]);
	});

	it("gives it none from a done file whose parked doesn't hold up", async () => {
		const one = arrived({ flags: ["--model", "opus"], addresses: [] });

		await landedParked(one.given);

		expect(one.started).toEqual([["pi", "--session", SESSION]]);
		expect(one.said).toMatchObject([{ parked: false, step: "said" }]);
	});
});

describe("the session's pi started where this process can't be replaced", () => {
	/** A folder holding one program, `name`, that runs `script`. */
	function binWith(name: string, script: string): string {
		const bin = folder(made, "bin");
		writeFileSync(join(bin, name), `#!/bin/sh\n${script}\n`);
		chmodSync(join(bin, name), 0o755);
		return bin;
	}

	/** Runs `command` as where this process can't be replaced: as its child. */
	const asChild = (command: readonly string[], path: string, cwd?: string) =>
		startsInPlace(command, {
			env: { PATH: path },
			...(cwd === undefined ? {} : { cwd }),
			replaces: false,
		});

	it("runs it as a child with the words given, and ends as it ended", async () => {
		const bin = binWith(
			"pi",
			'[ "$1 $2" = "--session abc" ] && exit 5; exit 9',
		);

		expect(await asChild(["pi", "--session", "abc"], bin)).toBe(5);
	});

	it("runs it in the folder given", async () => {
		const into = folder(made, "arrived-in");
		const bin = binWith("pi", `[ "$(pwd -P)" = "${into}" ] && exit 5; exit 9`);

		expect(await asChild(["pi"], `${bin}:/usr/bin:/bin`, into)).toBe(5);
	});

	it("ends 127, starting nothing, where that folder can't be entered", async () => {
		const bin = binWith("pi", "exit 0");
		const gone = join(folder(made, "arrived-in"), "gone");

		expect(await asChild(["pi"], bin, gone), "as its child").toBe(127);
		expect(
			await startsInPlace(["pi"], { env: { PATH: bin }, cwd: gone }),
			"in its place: it is never started in the folder this process runs in",
		).toBe(127);
	});

	it("ends 128 and the signal's number where a signal ended it", async () => {
		const bin = binWith("pi", "kill -TERM $$");

		expect(await asChild(["pi"], `${bin}:/usr/bin:/bin`)).toBe(143);
	});

	it("ends 127 where no such program is on its path, never reading a folder named loosely", async () => {
		const bin = binWith("pi", "exit 0");
		// A pi lying where a folder named loosely leads from the folder
		// it starts in, which a fenced command can write.
		const into = folder(made, "arrived-in");
		mkdirSync(join(into, "relative"));
		writeFileSync(join(into, "relative", "pi"), "#!/bin/sh\nexit 9\n");
		chmodSync(join(into, "relative", "pi"), 0o755);

		expect(await asChild(["pi"], folder(made, "empty")), "none there").toBe(
			127,
		);
		expect(
			await asChild(["pi"], "relative", into),
			"one found only through a folder that isn't a whole path is never run",
		).toBe(127);
		expect(
			await asChild(["pi"], `relative:${bin}`, into),
			"such a folder is passed over, the next read",
		).toBe(0);
	});
});
