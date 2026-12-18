/**
 * pi-carry's `--parked` and `--hypha`, through the script and real
 * git: a parked session packed where it lies by `pi-carry HYPHA --to
 * MACHINE --session ID --parked`, with no pi started, and each way
 * the two words are asked wrongly. A node reads the session's done
 * file and the exit: 0 is packed, 64 is a pi-carry that doesn't take
 * the word or was asked wrongly, 1 is refused with nothing written;
 * on each but the first it wakes the session to carry itself. And
 * the park it leaves, retired by `pi-carry settle HYPHA --retire ID`
 * once the session stands where it went.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf, handoverOf } from "../../lib/internal/carry/handover.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import {
	markParked,
	parkedPath,
} from "../../lib/internal/session/park-marker.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import {
	leavingLog,
	leavingWith,
	machineIn,
	piCarry,
} from "./support/carry-machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261107-PARKED";
const SESSION = "01a19111-lies-parked";
const ELSEWHERE = "elsewhere-machine";
/** When a node laid its claim on the park {@link leaving} writes, as a node writes a time. */
const CLAIMED = "2026-11-07T21:05:00.000000000Z";

/** The park folder of the machine whose home is `home`. */
const parkOf = (home: string): string =>
	join(home, ".local", "state", "pi", "agentic-harness.pi", "park-workflow");

/**
 * The leaving machine with {@link SESSION} resting on it, holding a
 * tree, and its handover; `parked` writes its park's marker as a pi
 * that parked there leaves it.
 */
async function leaving(parked: boolean) {
	const cache = folder(made, "cache");
	const one = await leavingWith(made, cache, QUEST, SESSION);
	const tree = join(one.home, "src", "app");
	if (parked) {
		markParked(
			{
				session: SESSION,
				sessionFile: leavingLog(one.home, SESSION),
				cwd: tree,
				addresses: ["PARKD1"],
				quest: QUEST,
				parkedAt: "2026-11-07T21:00:00.000Z",
				pid: 4242,
				wake: join(parkOf(one.home), "wakes", `${SESSION}.wake`),
			},
			parkOf(one.home),
		);
	}
	const workspaces = join(cache, "pi", "agentic-harness.pi", "quest-workspace");
	const into = handoverOf(workspaces, QUEST, thisMachine());
	return { ...one, into };
}

describe("pi-carry packing a parked session", () => {
	it("packs it where it lies and ends well, its done file saying it lands parked and its marker left standing", {
		timeout: 60_000,
	}, async () => {
		const one = await leaving(true);

		const ran = await piCarry(
			one.env,
			QUEST,
			"--to",
			ELSEWHERE,
			"--session",
			SESSION,
			"--parked",
		);

		expect(ran.code, JSON.stringify(ran.lines)).toBe(0);
		const done = JSON.parse(
			readFileSync(doneFileOf(one.into, SESSION), "utf8"),
		) as {
			landsParked?: boolean;
			parked?: { addresses?: string[]; parkedAt?: string };
			trees: unknown[];
		};
		expect(done.landsParked, "it lands parked").toBe(true);
		expect(done.parked?.addresses, "under the address it parked as").toEqual([
			"PARKD1",
		]);
		expect(done.trees.length, "with the tree it holds").toBe(1);
		expect(
			existsSync(parkedPath(SESSION, parkOf(one.home))),
			"and its park here stands until the carry is confirmed",
		).toBe(true);
	});

	it("retires a park by the moment its node laid its claim, with no done file here to read", {
		timeout: 60_000,
	}, async () => {
		const one = await leaving(true);

		const retired = await piCarry(
			one.env,
			"settle",
			QUEST,
			"--retire",
			SESSION,
			"--claimed-at",
			CLAIMED,
		);

		expect(retired.code, JSON.stringify(retired.lines)).toBe(0);
		expect(retired.lines, "one line, saying it is retired").toEqual([
			{ kind: "park", session: SESSION, did: "retired" },
		]);
		expect(
			existsSync(parkedPath(SESSION, parkOf(one.home))),
			"its marker here is gone",
		).toBe(false);
	});

	it("ends 64 on --parked-at, which --claimed-at took the place of, and retires nothing", {
		timeout: 60_000,
	}, async () => {
		const one = await leaving(true);

		const refused = await piCarry(
			one.env,
			"settle",
			QUEST,
			"--retire",
			SESSION,
			"--parked-at",
			"2026-11-07T21:00:00.000Z",
		);

		expect(refused.code, JSON.stringify(refused.lines)).toBe(64);
		expect(
			existsSync(parkedPath(SESSION, parkOf(one.home))),
			"its park here stands",
		).toBe(true);
	});

	it("retires the park it left with settle --retire, saying one line and ending well, twice over", {
		timeout: 60_000,
	}, async () => {
		const one = await leaving(true);
		const packed = await piCarry(
			one.env,
			QUEST,
			"--to",
			ELSEWHERE,
			"--session",
			SESSION,
			"--parked",
		);
		expect(packed.code, JSON.stringify(packed.lines)).toBe(0);

		const retired = await piCarry(
			one.env,
			"settle",
			QUEST,
			"--retire",
			SESSION,
		);
		const again = await piCarry(one.env, "settle", QUEST, "--retire", SESSION);

		expect(retired.code, JSON.stringify(retired.lines)).toBe(0);
		expect(retired.lines, "one line, saying it is retired").toEqual([
			{ kind: "park", session: SESSION, did: "retired" },
		]);
		expect(
			existsSync(parkedPath(SESSION, parkOf(one.home))),
			"its marker here is gone",
		).toBe(false);
		expect(again.code, "a second run ends well").toBe(0);
		expect(again.lines.length, "with one line").toBe(1);
		expect(again.lines[0], "saying nothing is left to retire").toMatchObject({
			kind: "park",
			did: "kept",
		});
		expect(
			existsSync(join(one.home, "src", "app")),
			"and it let go of no tree",
		).toBe(true);
	});

	it("leaves a parked session where it lies when the word isn't said", {
		timeout: 60_000,
	}, async () => {
		const one = await leaving(true);

		const ran = await piCarry(one.env, QUEST, "--to", ELSEWHERE);

		expect(ran.code, JSON.stringify(ran.lines)).toBe(0);
		expect(
			existsSync(doneFileOf(one.into, SESSION)),
			"no done file is written for a session its pi holds parked",
		).toBe(false);
	});

	it("is refused with nothing written, and ends 1, where the session isn't parked", {
		timeout: 60_000,
	}, async () => {
		const one = await leaving(false);

		const ran = await piCarry(
			one.env,
			QUEST,
			"--to",
			ELSEWHERE,
			"--session",
			SESSION,
			"--parked",
		);

		expect(ran.code, JSON.stringify(ran.lines)).toBe(1);
		expect(ran.lines.length, "it says one line of why").toBe(1);
		expect(ran.lines[0], "which is a failure's").toMatchObject({
			kind: "failed",
		});
		expect(
			existsSync(doneFileOf(one.into, SESSION)),
			"and writes no done file",
		).toBe(false);
	});
});

describe("pi-carry asked wrongly with --parked or --hypha", () => {
	const PACKS = "pi-carry <hypha> --to <machine> --session <id> --parked";

	it.each([
		[
			"--parked with no session named",
			[QUEST, "--to", ELSEWHERE, "--parked"],
			"Say which session is parked, with --session.",
		],
		[
			"--hypha with no --parked",
			[QUEST, "--to", ELSEWHERE, "--session", SESSION, "--hypha"],
			`Only the pack of a parked session takes --hypha: ${PACKS} --hypha.`,
		],
		[
			"--hypha on an arrival",
			[
				"arrive",
				QUEST,
				"--from",
				ELSEWHERE,
				"--session",
				SESSION,
				"--parked",
				"--hypha",
			],
			`Only the pack of a parked session takes --hypha: ${PACKS} --hypha.`,
		],
		[
			// Until an arrival lands a session parked, so that no machine
			// answers 0 to a parked arrival it would start awake.
			"--parked on an arrival",
			["arrive", QUEST, "--from", ELSEWHERE, "--session", SESSION, "--parked"],
			`Only a carry takes --parked: ${PACKS}.`,
		],
		[
			"--parked on a settle",
			["settle", QUEST, "--session", SESSION, "--parked"],
			`Only a carry takes --parked: ${PACKS}.`,
		],
		[
			"--parked on takes",
			["takes", "--parked"],
			`Only a carry takes --parked: ${PACKS}.`,
		],
		[
			"--retire with --session beside it",
			["settle", QUEST, "--retire", SESSION, "--session", SESSION],
			"--retire names its session itself and takes no --session, --tree or --landed: pi-carry settle <hypha> --retire <id> [--claimed-at <moment>].",
		],
		[
			"--retire on an arrival",
			["arrive", QUEST, "--from", ELSEWHERE, "--retire", SESSION],
			"Only a settle takes --retire: pi-carry settle <hypha> --retire <id> [--claimed-at <moment>].",
		],
	])(
		"ends 64 on %s, saying how to ask",
		{
			timeout: 60_000,
		},
		async (_what, words, why) => {
			const one = machineIn(made, "wrong", folder(made, "cache"));

			const ran = await piCarry(one.env, ...words);

			expect(ran.code, JSON.stringify(ran.lines)).toBe(64);
			expect(ran.lines, "one line, saying how").toEqual([
				{ kind: "failed", why },
			]);
		},
	);
});
