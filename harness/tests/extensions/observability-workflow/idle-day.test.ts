import {
	existsSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	CLOSE_OFFERS,
	COUNT_STARTS_MOST,
	COUNTING_STALE_MS,
	claimCount,
	countingMarker,
	countLog,
	countsItsDay,
	DAY_SETTLES_MS,
	dayToCount,
	idleDayPath,
	offeredSign,
	sayOffered,
	startCount,
} from "../../../extensions/observability-workflow/idle-day.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { until } from "../../support/until.ts";

/** Midnight as 13 November 2026 begins, UTC. */
const MIDNIGHT = Date.parse("2026-11-13T00:00:00.000Z");
const DAY_MS = 86_400_000;
const YESTERDAY = "2026-11-12";
/** A worker machine's environment: it names its node's worker socket. */
const WORKER = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock" };

let folder: string;
beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "idle-day-"));
});
afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

/** What a close prints of the sections `offered`, each written. */
const printed = (offered: readonly string[]) =>
	offered.map((section) => `- ${section}: written, 1 rows\n`).join("");

/**
 * Have `day` counted: its sums stand in the folder, with the sign
 * that their close offered `offered`.
 */
function counted(day: string, offered: readonly string[] = CLOSE_OFFERS): void {
	countedByOlder(day);
	sayOffered(idleDayPath(day, folder), printed(offered));
}

/** Have `day` counted as an older harness did: its sums, and no sign. */
function countedByOlder(day: string): void {
	const path = idleDayPath(day, folder);
	writeFileSync(path, "{}\n");
	rmSync(offeredSign(path), { force: true });
}

/** A marker of `day`'s count, started `starts` times, the last at `at`. */
function claimed(day: string, starts: number, at: number): string {
	const marker = countingMarker(idleDayPath(day, folder));
	writeFileSync(marker, `${starts}\n`);
	utimesSync(marker, at / 1000, at / 1000);
	return marker;
}

describe("the day a worker machine counts", () => {
	it("is the UTC day before, once it has settled", () => {
		expect(
			dayToCount(MIDNIGHT + DAY_SETTLES_MS - 1, folder),
			"a run that spans midnight may still be writing, so the day before that",
		).toBe("2026-11-11");
		expect(dayToCount(MIDNIGHT + DAY_SETTLES_MS, folder)).toBe(YESTERDAY);
		expect(
			dayToCount(MIDNIGHT + 23 * 3_600_000, folder),
			"late in the day it is still the day before",
		).toBe(YESTERDAY);
	});

	it("is the newest closed day not counted, as far back as home asks", () => {
		const now = MIDNIGHT + DAY_SETTLES_MS;
		counted(YESTERDAY);
		expect(dayToCount(now, folder), "a day it slept through").toBe(
			"2026-11-11",
		);
		for (const day of ["2026-11-11", "2026-11-10", "2026-11-09"]) counted(day);
		expect(dayToCount(now, folder)).toBe("2026-11-08");
		for (const day of ["2026-11-08", "2026-11-07", "2026-11-06"]) counted(day);
		expect(
			dayToCount(now, folder),
			"seven days back are counted, and an eighth is never asked for",
		).toBeUndefined();
	});

	it("is the day before again where an older harness counted it", () => {
		const now = MIDNIGHT + DAY_SETTLES_MS;
		countedByOlder(YESTERDAY);
		expect(dayToCount(now, folder), "no sign of what was offered").toBe(
			YESTERDAY,
		);
		counted(YESTERDAY, CLOSE_OFFERS.slice(0, 1));
		expect(dayToCount(now, folder), "a close that offered fewer").toBe(
			YESTERDAY,
		);
		counted(YESTERDAY);
		countedByOlder("2026-11-11");
		expect(
			dayToCount(now, folder),
			"a day further back keeps the count it has",
		).toBe("2026-11-10");
		claimed(YESTERDAY, COUNT_STARTS_MOST, now - DAY_MS);
		countedByOlder(YESTERDAY);
		expect(
			dayToCount(now, folder),
			"a second count that failed as often as one is started is given up",
		).toBe("2026-11-10");
	});

	it("says a section its close left out as offered all the same", () => {
		const path = idleDayPath(YESTERDAY, folder);
		sayOffered(
			path,
			"## Counts\n\n- waits-on-one: left out: two realms\n- asks-reached: written, 1 rows\n",
		);
		expect(readFileSync(offeredSign(path), "utf8")).toBe(
			"waits-on-one\nasks-reached\n",
		);
	});

	it("passes over a day whose count was started as often as one is", () => {
		const now = MIDNIGHT + DAY_SETTLES_MS;
		claimed(YESTERDAY, COUNT_STARTS_MOST - 1, now - DAY_MS);
		expect(dayToCount(now, folder), "one start is left").toBe(YESTERDAY);
		claimed(YESTERDAY, COUNT_STARTS_MOST, now - DAY_MS);
		expect(dayToCount(now, folder), "given up").toBe("2026-11-11");
	});
});

describe("the claim on a day's count", () => {
	const now = MIDNIGHT + DAY_SETTLES_MS;

	it("is given once, dated as it was asked, in a folder it makes", () => {
		const path = idleDayPath(YESTERDAY, join(folder, "made"));
		expect(claimCount(path, now), "the first to ask").toBe(true);
		const marker = countingMarker(path);
		expect(
			[readFileSync(marker, "utf8"), statSync(marker).mtimeMs],
			"it says one start, at the claim's own clock",
		).toEqual(["1\n", now]);
		expect(claimCount(path, now + 1000), "a count is under way").toBe(false);
		expect(readFileSync(marker, "utf8"), "and its marker stands").toBe("1\n");
	});

	it("is taken over from a count that died, saying one start more", () => {
		const path = idleDayPath(YESTERDAY, folder);
		const marker = claimed(YESTERDAY, 1, now - COUNTING_STALE_MS + 1000);
		expect(claimCount(path, now), "younger than a count that died").toBe(false);
		claimed(YESTERDAY, 1, now - COUNTING_STALE_MS);
		expect(claimCount(path, now), "left by a count that died").toBe(true);
		expect(readFileSync(marker, "utf8")).toBe("2\n");
		expect(
			claimCount(path, now),
			"a second session that saw it stale finds it taken",
		).toBe(false);
	});

	it("is refused where the folder can't be made", () => {
		writeFileSync(join(folder, "file"), "");
		const path = idleDayPath(YESTERDAY, join(folder, "file", "under"));
		expect(claimCount(path, now), "no marker can be made").toBe(false);
	});
});

describe("a session on a worker machine, as a run of its ends", () => {
	/** End runs of a session made with `made`, and say what each start was given. */
	function endsARun(
		made: { env?: NodeJS.ProcessEnv; now?: number; runs?: number } = {},
		start?: (day: string, log: string) => void,
	): [day: string, log: string][] {
		const started: [string, string][] = [];
		const pi = fakePi();
		countsItsDay(pi, {
			env: made.env ?? WORKER,
			now: () => made.now ?? MIDNIGHT + DAY_SETTLES_MS,
			folder,
			start: start ?? ((day, log) => started.push([day, log])),
		});
		for (let run = 0; run < (made.runs ?? 1); run += 1) {
			for (const handler of pi.recorded.handlers.get("agent_end") ?? []) {
				void handler({}, {});
			}
		}
		return started;
	}

	it("starts the count of the day before once, its words kept beside the day", () => {
		expect(endsARun({ runs: 3 })).toEqual([
			[YESTERDAY, join(folder, `${YESTERDAY}.log`)],
		]);
	});

	it("starts none where another session's count is under way", () => {
		claimed(YESTERDAY, 1, MIDNIGHT + DAY_SETTLES_MS);
		expect(endsARun()).toEqual([]);
	});

	it("starts the count of an older day once the newer is counted", () => {
		counted(YESTERDAY);
		expect(endsARun().map(([day]) => day)).toEqual(["2026-11-11"]);
	});

	it("ends its run as ever where the start throws", () => {
		expect(
			endsARun({}, () => {
				throw new Error("no such program");
			}),
		).toEqual([]);
	});

	it.each([
		["at home, where a timer counts", {}],
		[
			"in a pi a session's command started, which ends with it",
			{ ...WORKER, PI_BASH_CALL: "call-1" },
		],
	])("starts none %s", (_where, env) => {
		const pi = fakePi();
		countsItsDay(pi, { env, folder, start: () => undefined });
		expect(pi.recorded.handlers.get("agent_end") ?? []).toEqual([]);
	});
});

describe("the count a session starts", () => {
	it("runs apart from it, as the day's count, what it prints kept in the log", async () => {
		// A stand-in for the count's script, which says what it was run
		// with and prints to both of its streams.
		const script = join(folder, "count.mjs");
		const ran = join(folder, "ran.json");
		writeFileSync(
			script,
			`import { writeFileSync } from "node:fs";
console.log("counted");
console.error("and why not");
writeFileSync(${JSON.stringify(ran)}, JSON.stringify(process.argv.slice(2)));
`,
		);
		const log = countLog(idleDayPath(YESTERDAY, folder));

		startCount(YESTERDAY, log, script);

		await until("the count to have run", () => existsSync(ran));
		expect(JSON.parse(readFileSync(ran, "utf8"))).toEqual([
			"--day",
			YESTERDAY,
			"--sums",
		]);
		await until("its words to be kept", () =>
			readFileSync(log, "utf8").includes("and why not"),
		);
		expect(readFileSync(log, "utf8")).toContain("counted\n");
	});
});
