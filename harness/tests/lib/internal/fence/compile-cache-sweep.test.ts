/**
 * Sweeping node's compile cache in the runtime folder, which is
 * memory: what nothing read or wrote for a day goes, what lies past
 * the most the cache may hold goes least lately used first, a
 * version's folder nothing used goes whole, and nothing goes that was
 * used within the hour, that lies outside the cache, or while another
 * pass runs.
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
	IDLE_COMPILED_MS,
	RUNTIME_CODE_MOST_BYTES,
	runtimeCodeMost,
	runtimeCompiledDue,
	SWEEP_EVERY_MS,
	SWEEP_MOST,
	sweepRuntimeCompiled,
} from "../../../../lib/internal/fence/compile-cache-sweep.ts";
import { leastUsedStamp } from "../../../../lib/internal/files/least-used.ts";
import { TAKEN_UP_AFTER_MS } from "../../../../lib/internal/files/pass.ts";

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;
const GIB = 1024 ** 3;

/** What an entry holds here: sixteen blocks of a disk's four kilobytes. */
const COMPILED = "x".repeat(64 * 1024);

/** Two versions of node, as node names each one's folder. */
const V24 = "v24.22.2-x64-964aae3f-1001";
const V22 = "v22.23.5-x64-9de703df-1001";

let base = "";
let folder = "";
let outside = "";

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "compile-sweep-"));
	folder = join(base, "node");
	outside = join(base, "outside");
	mkdirSync(folder);
	mkdirSync(outside);
});

afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

/** Date `path` as read and written so long ago, itself and no link's end. */
function dated(path: string, readAgo: number, writtenAgo = readAgo): void {
	lutimesSync(
		path,
		new Date(Date.now() - readAgo),
		new Date(Date.now() - writtenAgo),
	);
}

/** An entry at `path` under `within`, read and written so long ago. */
function entry(
	path: string,
	readAgo: number,
	writtenAgo = readAgo,
	within = folder,
): string {
	const at = join(within, path);
	mkdirSync(join(at, ".."), { recursive: true });
	writeFileSync(at, COMPILED);
	utimesSync(
		at,
		new Date(Date.now() - readAgo),
		new Date(Date.now() - writtenAgo),
	);
	return at;
}

/** The entries left under each version's folder, as `version/name`, sorted. */
function left(): string[] {
	return readdirSync(folder, { withFileTypes: true })
		.filter((one) => one.isDirectory())
		.flatMap((one) =>
			readdirSync(join(folder, one.name)).map((name) => `${one.name}/${name}`),
		)
		.sort();
}

describe("sweepRuntimeCompiled", () => {
	it("holds the bounds: a day unused, an hour between passes, and half a million entries or 4 GiB a pass", () => {
		expect(IDLE_COMPILED_MS).toBe(DAY);
		expect(SWEEP_EVERY_MS).toBe(HOUR);
		expect(SWEEP_MOST).toEqual({ entries: 500_000, bytes: 4 * GIB });
	});

	it("lets the cache hold an eighth of the memory it lies in, and never more than 2 GiB", () => {
		expect(RUNTIME_CODE_MOST_BYTES).toBe(2 * GIB);
		expect(runtimeCodeMost(36 * GIB), "a large machine's").toBe(2 * GIB);
		expect(runtimeCodeMost(16 * GIB), "the least that reaches it").toBe(
			2 * GIB,
		);
		expect(runtimeCodeMost(1.6 * GIB), "a small machine's").toBe(0.2 * GIB);
	});

	it("takes what nothing read or wrote for a day in each version's folder, and leaves what was", async () => {
		const idle = entry(`${V24}/0a1b2c3d`, 2 * DAY);
		const written = entry(`${V24}/1a1b2c3d`, 9 * DAY, HOUR);
		const read = entry(`${V22}/2a1b2c3d`, HOUR, 9 * DAY);

		const did = await sweepRuntimeCompiled(folder);

		expect(did).toMatchObject({ walked: true, removed: 1, left: 2 });
		expect(did.bytes, "what the memory gave back").toBeGreaterThanOrEqual(
			COMPILED.length,
		);
		expect(existsSync(idle), `${idle} is gone`).toBe(false);
		expect(existsSync(written), "one written today stays").toBe(true);
		expect(existsSync(read), "one read today stays").toBe(true);
	});

	it("takes the least lately used first where the cache holds more than it may, across versions, down to that", async () => {
		entry(`${V24}/a`, 2 * HOUR);
		entry(`${V22}/b`, 20 * HOUR);
		entry(`${V24}/c`, 5 * HOUR);
		entry(`${V24}/d`, 22 * HOUR);
		entry(`${V22}/e`, 3 * HOUR);

		// Room for two and a half of them, however the disk rounds one.
		const did = await sweepRuntimeCompiled(folder, {
			mostBytes: 2.5 * COMPILED.length,
		});

		expect(left()).toEqual([`${V22}/e`, `${V24}/a`]);
		expect(did).toMatchObject({ walked: true, removed: 3, left: 2 });
		expect(did.leftBytes).toBeLessThanOrEqual(2.5 * COMPILED.length);
	});

	it("leaves what a live node is writing, and any used within the hour, however much the cache holds", async () => {
		const writing = entry(`${V24}/writing`, 0);
		const lately = entry(`${V24}/lately`, 20 * 60 * 1000);
		const before = entry(`${V24}/before`, 2 * HOUR);

		const did = await sweepRuntimeCompiled(folder, { mostBytes: 1 });

		expect(existsSync(writing), "one written just now stays").toBe(true);
		expect(existsSync(lately), "one used within the hour stays").toBe(true);
		expect(existsSync(before), "one used before that goes").toBe(false);
		expect(did).toMatchObject({ removed: 1, left: 2 });
	});

	it("takes whole the folder of a version nothing used for a day, and leaves one in use", async () => {
		entry(`${V22}/0a1b2c3d`, 3 * DAY);
		entry(`${V22}/1a1b2c3d`, 2 * DAY);
		const unused = join(folder, "v20.1.0-x64-00000000-1001");
		mkdirSync(unused);
		dated(unused, 2 * DAY);
		const made = join(folder, "v25.0.0-x64-00000000-1001");
		mkdirSync(made);
		entry(`${V24}/0a1b2c3d`, 2 * DAY);
		entry(`${V24}/1a1b2c3d`, HOUR);

		const did = await sweepRuntimeCompiled(folder);

		expect(did).toMatchObject({ removed: 3, folders: 2, left: 1 });
		expect(existsSync(join(folder, V22)), "one whose every entry went").toBe(
			false,
		);
		expect(existsSync(unused), "one empty and unchanged for a day").toBe(false);
		expect(existsSync(made), "one node made just now stays").toBe(true);
		expect(left()).toEqual([`${V24}/1a1b2c3d`]);
	});

	it("keeps a version's folder that the most a pass takes left entries in", async () => {
		for (const name of ["a", "b", "c"]) entry(`${V22}/${name}`, 2 * DAY);

		const did = await sweepRuntimeCompiled(folder, {
			most: { entries: 2, bytes: Number.MAX_SAFE_INTEGER },
		});

		expect(did).toMatchObject({ removed: 2, left: 1, full: true });
		expect(did.folders, "no folder went").toBeUndefined();
		expect(left()).toHaveLength(1);
	});

	it("never follows a link out of the cache, and removes none", async () => {
		const target = entry("target", 9 * DAY, 9 * DAY, outside);
		const link = join(folder, V24, "0a1b2c3d");
		mkdirSync(join(folder, V24));
		symlinkSync(target, link);
		dated(link, 9 * DAY);
		// A version's folder that is a link to a folder elsewhere.
		const away = join(folder, V22);
		symlinkSync(outside, away);
		dated(away, 9 * DAY);
		dated(join(folder, V24), 9 * DAY);

		const did = await sweepRuntimeCompiled(folder, { mostBytes: 1 });

		expect(did).toMatchObject({ walked: true, removed: 0 });
		expect(did.folders, "a folder a link lies in stays").toBeUndefined();
		expect(lstatSync(link).isSymbolicLink(), "a link stays a link").toBe(true);
		expect(
			lstatSync(away).isSymbolicLink(),
			"and so does one to a folder",
		).toBe(true);
		expect(readdirSync(outside), "what the links lead to stays").toEqual([
			"target",
		]);
	});

	it("enters no folder below a version's", async () => {
		const deeper = entry(`${V24}/kept/0a1b2c3d`, 9 * DAY);

		const did = await sweepRuntimeCompiled(folder, { mostBytes: 1 });

		expect(did).toMatchObject({ walked: true, removed: 0 });
		expect(existsSync(deeper), `${deeper} stays`).toBe(true);
	});

	it("leaves a cache that is a link, or no folder, as it found it", async () => {
		const target = entry(`${V24}/0a1b2c3d`, 9 * DAY, 9 * DAY, outside);
		const linked = join(base, "linked");
		symlinkSync(outside, linked);

		expect(await sweepRuntimeCompiled(linked)).toMatchObject({
			walked: false,
			why: "no-folder",
		});
		expect(await sweepRuntimeCompiled(join(base, "none"))).toMatchObject({
			walked: false,
			why: "no-folder",
		});
		expect(existsSync(target), "what the link leads to stays").toBe(true);
		expect(readdirSync(outside), "and no stamp is laid there").toEqual([V24]);
	});

	it("takes the stamp an earlier harness swept by once it is a day old, and keeps its own", async () => {
		const earlier = entry(".swept", 2 * DAY);

		await sweepRuntimeCompiled(folder);

		expect(existsSync(earlier), `${earlier} is gone`).toBe(false);
		expect(existsSync(leastUsedStamp(folder)), "its own stamp stands").toBe(
			true,
		);
	});

	it("walks nothing while another pass holds the cache, and takes over a hold an hour old", async () => {
		const idle = entry(`${V24}/0a1b2c3d`, 2 * DAY);
		const hold = join(folder, ".aging");
		writeFileSync(hold, "4242\n");

		expect(await sweepRuntimeCompiled(folder)).toMatchObject({
			walked: false,
			why: "held",
		});
		expect(existsSync(idle), "nothing went under another's hold").toBe(true);
		expect(existsSync(leastUsedStamp(folder)), "and no stamp").toBe(false);

		dated(hold, TAKEN_UP_AFTER_MS + 60_000);
		expect(await sweepRuntimeCompiled(folder)).toMatchObject({
			walked: true,
			removed: 1,
		});
		expect(existsSync(hold), "a pass that ended holds nothing").toBe(false);
	});

	it("walks once an hour, as its stamp says, whichever process asks", async () => {
		entry(`${V24}/0a1b2c3d`, 2 * DAY);
		const now = Date.now();
		expect(await runtimeCompiledDue(folder, now), "never swept").toBe(true);
		expect(await sweepRuntimeCompiled(folder, { now })).toMatchObject({
			removed: 1,
		});
		const later = entry(`${V24}/1a1b2c3d`, 2 * DAY);

		expect(
			await runtimeCompiledDue(folder, now + HOUR - 1),
			"a pass began within the hour",
		).toBe(false);
		expect(
			await sweepRuntimeCompiled(folder, { now: now + HOUR - 1 }),
		).toMatchObject({ walked: false, why: "held-off" });
		expect(existsSync(later), `${later} stays until the hour is up`).toBe(true);

		expect(await runtimeCompiledDue(folder, now + HOUR), "the hour is up").toBe(
			true,
		);
		expect(
			await sweepRuntimeCompiled(folder, { now: now + HOUR }),
		).toMatchObject({ walked: true, removed: 1 });
	});

	it("says no pass is due where no cache stands", async () => {
		expect(
			await runtimeCompiledDue(join(base, "none"), Date.now()),
			"nothing to sweep",
		).toBe(false);
	});

	it("stops at the most a pass takes, and says in its stamp what it took and what is left", async () => {
		for (const name of ["a", "b", "c", "d", "e"])
			entry(`${V24}/${name}`, 2 * DAY);
		entry(`${V24}/fresh`, 0);

		const did = await sweepRuntimeCompiled(folder, {
			most: { entries: 2, bytes: Number.MAX_SAFE_INTEGER },
		});

		expect(did).toMatchObject({ removed: 2, left: 4, full: true });
		expect(left()).toHaveLength(4);
		const stamp = JSON.parse(readFileSync(leastUsedStamp(folder), "utf8"));
		expect(stamp).toMatchObject({
			removed: 2,
			bytes: did.bytes,
			left: 4,
			leftBytes: did.leftBytes,
			full: true,
		});
		expect(stamp.ended).toBeGreaterThanOrEqual(stamp.began);
	});
});
