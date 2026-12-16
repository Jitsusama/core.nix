import {
	existsSync,
	mkdtempSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	COUNTING_STALE_MS,
	claimCount,
	countingMarker,
	countsItsDay,
	DAY_SETTLES_MS,
	dayToCount,
	idleDayPath,
} from "../../../extensions/observability-workflow/idle-day.ts";
import { fakePi } from "../../support/fake-pi.ts";

/** Midnight as 13 November 2026 begins, UTC. */
const MIDNIGHT = Date.parse("2026-11-13T00:00:00.000Z");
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

/** End a run of a session made with `made`, and say which days it began counting. */
function endsARun(made: {
	env?: NodeJS.ProcessEnv;
	now?: number;
	runs?: number;
}): string[] {
	const started: string[] = [];
	const pi = fakePi();
	countsItsDay(pi, {
		env: made.env ?? WORKER,
		now: () => made.now ?? MIDNIGHT + DAY_SETTLES_MS,
		folder,
		start: (day) => started.push(day),
	});
	for (let run = 0; run < (made.runs ?? 1); run += 1) {
		for (const handler of pi.recorded.handlers.get("agent_end") ?? []) {
			void handler({}, {});
		}
	}
	return started;
}

describe("the day a worker machine counts", () => {
	it("is the UTC day before, once it has settled", () => {
		expect(dayToCount(MIDNIGHT + DAY_SETTLES_MS, folder)).toBe(YESTERDAY);
		expect(
			dayToCount(MIDNIGHT + DAY_SETTLES_MS - 1, folder),
			"a run that spans midnight may still be writing",
		).toBeUndefined();
		expect(
			dayToCount(MIDNIGHT + 23 * 3_600_000, folder),
			"late in the day it is still the day before",
		).toBe(YESTERDAY);
	});

	it("is none once the day's sums are written", () => {
		writeFileSync(idleDayPath(YESTERDAY, folder), "{}\n");
		expect(dayToCount(MIDNIGHT + DAY_SETTLES_MS, folder)).toBeUndefined();
	});
});

describe("the claim on a day's count", () => {
	const now = MIDNIGHT + DAY_SETTLES_MS;

	it("is given once, and makes the folder its marker stands in", () => {
		const path = idleDayPath(YESTERDAY, join(folder, "made"));
		expect(claimCount(path, now), "the first to ask").toBe(true);
		expect(existsSync(countingMarker(path)), "its marker stands").toBe(true);
		expect(claimCount(path, now), "a count is under way").toBe(false);
	});

	it("is taken over from a count that died, and not from one under way", () => {
		const path = idleDayPath(YESTERDAY, folder);
		const marker = countingMarker(path);
		const made = (at: number) => {
			writeFileSync(marker, "");
			utimesSync(marker, at / 1000, at / 1000);
		};
		made(now - COUNTING_STALE_MS + 1000);
		expect(claimCount(path, now), "younger than a count that died").toBe(false);
		made(now - COUNTING_STALE_MS);
		expect(claimCount(path, now), "left by a count that died").toBe(true);
	});

	it("is refused where the folder can't be made", () => {
		writeFileSync(join(folder, "file"), "");
		const path = idleDayPath(YESTERDAY, join(folder, "file", "under"));
		expect(claimCount(path, now), "no marker can be made").toBe(false);
	});
});

describe("a session on a worker machine, as a run of its ends", () => {
	it("starts the count of the day before, once", () => {
		expect(endsARun({ runs: 3 })).toEqual([YESTERDAY]);
	});

	it("starts none where another session's count is under way", () => {
		const marker = countingMarker(idleDayPath(YESTERDAY, folder));
		writeFileSync(marker, "");
		const at = (MIDNIGHT + DAY_SETTLES_MS) / 1000;
		utimesSync(marker, at, at);
		expect(endsARun({})).toEqual([]);
	});

	it("starts none where the day is counted, or hasn't settled", () => {
		expect(endsARun({ now: MIDNIGHT + 60_000 })).toEqual([]);
		writeFileSync(idleDayPath(YESTERDAY, folder), "{}\n");
		expect(endsARun({})).toEqual([]);
	});

	it("starts none at home, where a timer counts", () => {
		const pi = fakePi();
		countsItsDay(pi, { env: {}, folder, start: () => undefined });
		expect(pi.recorded.handlers.get("agent_end") ?? []).toEqual([]);
		expect(endsARun({ env: {} })).toEqual([]);
	});
});
