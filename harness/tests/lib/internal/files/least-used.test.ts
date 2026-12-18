/**
 * The pass every cache of compiled code is kept bounded by, as a rule
 * of a cache's own shapes it: which names it takes, whether it enters
 * the folders one level down, and the one line that says what a pass
 * did. What it takes and leaves under each cache's own rule is held
 * beside that cache (fence/temp-code-aging and fence/compile-cache-sweep).
 */
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	ageLeastUsed,
	type LeastUsedRule,
	leastUsedDue,
	leastUsedLine,
	leastUsedStamp,
} from "../../../../lib/internal/files/least-used.ts";

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;

/** A rule that takes any name unused for a day, and bounds nothing else. */
const RULE: LeastUsedRule = {
	idleMs: DAY,
	mostBytes: Number.MAX_SAFE_INTEGER,
	usedLatelyMs: HOUR,
	everyMs: HOUR,
	most: { entries: Number.MAX_SAFE_INTEGER, bytes: Number.MAX_SAFE_INTEGER },
	named: () => true,
};

let folder = "";

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "least-used-"));
});

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

/** A file at `path` in the folder, last read and written so long ago. */
function file(path: string, ago: number): string {
	const at = join(folder, path);
	mkdirSync(join(at, ".."), { recursive: true });
	writeFileSync(at, "compiled");
	utimesSync(at, new Date(Date.now() - ago), new Date(Date.now() - ago));
	return at;
}

describe("ageLeastUsed", () => {
	it("takes only the names its rule names", async () => {
		const named = file("a.code", 2 * DAY);
		const other = file("a.note", 2 * DAY);

		const did = await ageLeastUsed(folder, {
			...RULE,
			named: (name) => name.endsWith(".code"),
		});

		expect(did).toMatchObject({ walked: true, removed: 1, left: 0 });
		expect(existsSync(named), `${named} is gone`).toBe(false);
		expect(existsSync(other), "a name the rule passes by stays").toBe(true);
	});

	it("enters the folders one level down only where its rule says the cache keeps files there", async () => {
		const below = file("version/a", 2 * DAY);

		expect(await ageLeastUsed(folder, RULE)).toMatchObject({ removed: 0 });
		expect(existsSync(below), "a flat cache's folder is not entered").toBe(
			true,
		);

		const did = await ageLeastUsed(
			folder,
			{ ...RULE, within: true },
			Date.now() + HOUR,
		);
		expect(did).toMatchObject({ removed: 1, folders: 1 });
		expect(existsSync(join(folder, "version")), "and it goes whole").toBe(
			false,
		);
	});

	it("holds the folder by an empty file while it walks, and stamps what it did", async () => {
		file("a", 2 * DAY);
		const now = Date.now();

		expect(await leastUsedDue(folder, now, HOUR), "never passed over").toBe(
			true,
		);
		const did = await ageLeastUsed(folder, RULE, now);

		expect(existsSync(join(folder, ".aging")), "the hold is let go").toBe(
			false,
		);
		expect(
			JSON.parse(readFileSync(leastUsedStamp(folder), "utf8")),
		).toMatchObject({ began: now, removed: did.removed, left: 0 });
		expect(
			await leastUsedDue(folder, now + HOUR - 1, HOUR),
			"a pass began within the hour",
		).toBe(false);
	});
});

describe("leastUsedLine", () => {
	it("says a pass in one line: the folder, what went, what is left and when more goes", () => {
		expect(
			leastUsedLine("/tmp/jiti", {
				walked: true,
				removed: 20_000,
				bytes: 201 * 1024 ** 2,
				left: 390_550,
				leftBytes: 3.75 * 1024 ** 3,
				full: true,
			}),
		).toBe(
			"/tmp/jiti: 20000 files and 201 MiB of compiled code removed, 390550 files and 3840 MiB left; it stopped at the most a pass takes, and the next takes more within the hour",
		);
		expect(
			leastUsedLine("/tmp/jiti", {
				walked: true,
				removed: 0,
				bytes: 0,
				left: 12,
				leftBytes: 1024 ** 2,
			}),
		).toBe(
			"/tmp/jiti: 0 files and 0 MiB of compiled code removed, 12 files and 1 MiB left",
		);
	});

	it("says the folders that went with their files", () => {
		expect(
			leastUsedLine("/run/user/1000/pi-compile/node", {
				walked: true,
				removed: 33_028,
				bytes: 172 * 1024 ** 2,
				left: 7_994,
				leftBytes: 53 * 1024 ** 2,
				folders: 2,
			}),
		).toBe(
			"/run/user/1000/pi-compile/node: 33028 files and 172 MiB of compiled code removed, 2 folders with nothing left in them removed, 7994 files and 53 MiB left",
		);
		expect(
			leastUsedLine("/run/user/1000/pi-compile/node", {
				walked: true,
				removed: 1,
				bytes: 0,
				left: 0,
				leftBytes: 0,
				folders: 1,
			}),
		).toBe(
			"/run/user/1000/pi-compile/node: 1 file and 0 MiB of compiled code removed, 1 folder with nothing left in it removed, 0 files and 0 MiB left",
		);
	});

	it("says why a pass walked nothing, and what comes next", () => {
		expect(
			leastUsedLine("/tmp/jiti", {
				walked: false,
				why: "held-off",
				removed: 0,
				bytes: 0,
				left: 0,
				leftBytes: 0,
			}),
		).toBe(
			"/tmp/jiti: nothing removed, since a pass began there within the hour; the next start of this program after that takes its turn",
		);
	});
});
