/**
 * Keeping the compiled code pis share in the temporary folder bounded:
 * what nothing read or wrote for a week goes, what lies past the most
 * the folder may hold goes least lately used first, and nothing goes
 * that was used within the hour, that jiti didn't write, that lies
 * outside the folder, or while another pass runs.
 */
import {
	existsSync,
	lstatSync,
	lutimesSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	AGE_TEMP_EVERY_MS,
	agedTempCodeStamp,
	ageTempCode,
	IDLE_IN_TEMP_MS,
	TEMP_CODE_MOST_BYTES,
	tempCodeLine,
	tempCodePassDue,
	USED_LATELY_MS,
} from "../../../../lib/internal/fence/temp-code-aging.ts";
import { TAKEN_UP_AFTER_MS } from "../../../../lib/internal/files/pass.ts";

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;

/** What a compiled file holds here: sixteen blocks of a disk's four kilobytes. */
const COMPILED = "x".repeat(64 * 1024);

let base = "";
let folder = "";
let outside = "";

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "temp-code-"));
	folder = join(base, "jiti");
	outside = join(base, "outside");
	mkdirSync(folder);
	mkdirSync(outside);
});

afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

/** Date `path` as read and written so long ago. */
function dated(path: string, readAgo: number, writtenAgo = readAgo): void {
	utimesSync(
		path,
		new Date(Date.now() - readAgo),
		new Date(Date.now() - writtenAgo),
	);
}

/** A file as jiti names one, read and written so long ago. */
function compiled(
	name: string,
	readAgo: number,
	writtenAgo = readAgo,
	within = folder,
): string {
	const at = join(within, `lib-${name}.0a1b2c3d.mjs`);
	writeFileSync(at, COMPILED);
	dated(at, readAgo, writtenAgo);
	return at;
}

/** The names left in the folder that jiti wrote, sorted. */
function left(): string[] {
	return readdirSync(folder)
		.filter((name) => name.endsWith(".mjs"))
		.sort();
}

describe("ageTempCode", () => {
	it("holds the bounds: a week unused, 2 GiB, an hour between passes and an hour since a use", () => {
		expect(IDLE_IN_TEMP_MS).toBe(7 * DAY);
		expect(TEMP_CODE_MOST_BYTES).toBe(2 * 1024 ** 3);
		expect(AGE_TEMP_EVERY_MS).toBe(HOUR);
		expect(USED_LATELY_MS).toBe(HOUR);
	});

	it("takes what nothing read or wrote for a week, and leaves what was read or written since", async () => {
		const idle = compiled("idle", 8 * DAY);
		const written = compiled("written", 30 * DAY, 6 * DAY);
		const read = compiled("read", 6 * DAY, 30 * DAY);

		const did = await ageTempCode(folder);

		expect(did).toMatchObject({ walked: true, removed: 1, left: 2 });
		expect(did.bytes, "what the disk gave back").toBeGreaterThanOrEqual(
			COMPILED.length,
		);
		expect(existsSync(idle), `${idle} is gone`).toBe(false);
		expect(existsSync(written), "one written this week stays").toBe(true);
		expect(existsSync(read), "one read this week stays").toBe(true);
	});

	it("takes the least lately used first where the folder holds more than it may, down to that", async () => {
		for (const [name, hours] of [
			["a", 2],
			["b", 30],
			["c", 5],
			["d", 50],
			["e", 3],
		] as const) {
			compiled(name, hours * HOUR);
		}

		// Room for two and a half of them, however the disk rounds one.
		const did = await ageTempCode(folder, {
			mostBytes: 2.5 * COMPILED.length,
		});

		expect(left()).toEqual(["lib-a.0a1b2c3d.mjs", "lib-e.0a1b2c3d.mjs"]);
		expect(did).toMatchObject({ walked: true, removed: 3, left: 2 });
		expect(did.leftBytes).toBeLessThanOrEqual(2.5 * COMPILED.length);
	});

	it("leaves a file a live pi is writing, and any used within the hour, however much the folder holds", async () => {
		const writing = compiled("writing", 0);
		const lately = compiled("lately", 20 * 60 * 1000);
		const before = compiled("before", 2 * HOUR);

		const did = await ageTempCode(folder, { mostBytes: 1 });

		expect(existsSync(writing), "one written just now stays").toBe(true);
		expect(existsSync(lately), "one used within the hour stays").toBe(true);
		expect(existsSync(before), "one used before that goes").toBe(false);
		expect(did).toMatchObject({ removed: 1, left: 2 });
	});

	it("never follows a link out of the folder, and enters no folder in it", async () => {
		const target = compiled("target", 30 * DAY, 30 * DAY, outside);
		const link = join(folder, "lib-link.0a1b2c3d.mjs");
		symlinkSync(target, link);
		const away = join(folder, "lib-away.0a1b2c3d.mjs");
		symlinkSync(outside, away);
		// Each link as old as what it leads to, by its own times.
		const longAgo = new Date(Date.now() - 30 * DAY);
		for (const one of [link, away]) lutimesSync(one, longAgo, longAgo);
		const within = join(folder, "kept");
		mkdirSync(within);
		const deeper = compiled("deeper", 30 * DAY, 30 * DAY, within);

		const did = await ageTempCode(folder, { mostBytes: 1 });

		expect(did).toMatchObject({ walked: true, removed: 0 });
		expect(lstatSync(link).isSymbolicLink(), "a link stays a link").toBe(true);
		expect(existsSync(target), "what a link leads to stays").toBe(true);
		expect(readdirSync(outside)).toEqual(["lib-target.0a1b2c3d.mjs"]);
		expect(existsSync(deeper), "a folder in it is not entered").toBe(true);
	});

	it("leaves a folder that is a link, or no folder, as it found it", async () => {
		const target = compiled("target", 30 * DAY, 30 * DAY, outside);
		const linked = join(base, "linked");
		symlinkSync(outside, linked);

		expect(await ageTempCode(linked)).toMatchObject({
			walked: false,
			why: "no-folder",
		});
		expect(await ageTempCode(join(base, "none"))).toMatchObject({
			walked: false,
			why: "no-folder",
		});
		expect(await ageTempCode(target)).toMatchObject({ walked: false });
		expect(existsSync(target), "what the link leads to stays").toBe(true);
		expect(readdirSync(outside), "and no stamp is laid there").toEqual([
			"lib-target.0a1b2c3d.mjs",
		]);
	});

	it("takes only what jiti names as it names a compiled file", async () => {
		const names = [
			"made-ahead",
			"notes.txt",
			"lib-odd.0a1b2c3.mjs",
			"lib-other.0a1b2c3d.js",
		];
		for (const name of names) {
			writeFileSync(join(folder, name), COMPILED);
			dated(join(folder, name), 30 * DAY);
		}
		const typed = join(folder, "lib-view+map.i.0a1b2c3d.cjsx");
		writeFileSync(typed, COMPILED);
		dated(typed, 30 * DAY);

		const did = await ageTempCode(folder);

		expect(did).toMatchObject({ removed: 1 });
		expect(existsSync(typed), "every form jiti names goes").toBe(false);
		for (const name of names) {
			expect(existsSync(join(folder, name)), `${name} stays`).toBe(true);
		}
	});

	it("walks nothing while another pass holds the folder, and takes over a hold an hour old", async () => {
		const idle = compiled("idle", 8 * DAY);
		const hold = join(folder, ".aging");
		writeFileSync(hold, "4242\n");

		expect(await ageTempCode(folder)).toMatchObject({
			walked: false,
			why: "held",
		});
		expect(existsSync(idle), "nothing went under another's hold").toBe(true);
		expect(existsSync(agedTempCodeStamp(folder)), "and no stamp").toBe(false);

		dated(hold, TAKEN_UP_AFTER_MS + 60_000);
		expect(await ageTempCode(folder)).toMatchObject({
			walked: true,
			removed: 1,
		});
		expect(existsSync(hold), "a pass that ended holds nothing").toBe(false);
	});

	it("walks once an hour, as its stamp says, whichever process asks", async () => {
		compiled("idle", 8 * DAY);
		const now = Date.now();
		expect(
			await tempCodePassDue(folder, now),
			"a folder never walked is due a pass",
		).toBe(true);
		expect(await ageTempCode(folder, { now })).toMatchObject({ removed: 1 });
		const later = compiled("later", 8 * DAY);

		expect(
			await tempCodePassDue(folder, now + HOUR - 1),
			"none is due within the hour of one that began",
		).toBe(false);
		expect(await ageTempCode(folder, { now: now + HOUR - 1 })).toMatchObject({
			walked: false,
			why: "held-off",
		});
		expect(existsSync(later), "a pass held off takes nothing").toBe(true);

		expect(
			await tempCodePassDue(folder, now + HOUR),
			"one is due an hour after the last began",
		).toBe(true);
		expect(await ageTempCode(folder, { now: now + HOUR })).toMatchObject({
			walked: true,
			removed: 1,
		});
	});

	it("says no pass is due where no folder stands", async () => {
		expect(
			await tempCodePassDue(join(base, "none"), Date.now()),
			"no pass is due over a folder that is not there",
		).toBe(false);
	});

	it("stops at the most a pass takes, and says in its stamp what it took and what is left", async () => {
		for (const name of ["a", "b", "c", "d", "e"]) compiled(name, 8 * DAY);
		compiled("fresh", 0);

		const did = await ageTempCode(folder, {
			most: { entries: 2, bytes: Number.MAX_SAFE_INTEGER },
		});

		expect(did).toMatchObject({ removed: 2, left: 4, full: true });
		expect(left()).toHaveLength(4);
		const stamp = JSON.parse(readFileSync(agedTempCodeStamp(folder), "utf8"));
		expect(stamp).toMatchObject({
			removed: 2,
			bytes: did.bytes,
			left: 4,
			leftBytes: did.leftBytes,
			full: true,
		});
		expect(stamp.ended).toBeGreaterThanOrEqual(stamp.began);
	});

	it("says a pass in one line: the folder, what went, what is left and when more goes", async () => {
		expect(
			tempCodeLine("/tmp/jiti", {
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
			tempCodeLine("/tmp/jiti", {
				walked: true,
				removed: 0,
				bytes: 0,
				left: 12,
				leftBytes: 1024 ** 2,
			}),
		).toBe(
			"/tmp/jiti: 0 files and 0 MiB of compiled code removed, 12 files and 1 MiB left",
		);
		expect(
			tempCodeLine("/tmp/jiti", {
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
