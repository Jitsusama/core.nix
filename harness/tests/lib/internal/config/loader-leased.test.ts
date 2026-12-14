/**
 * The package config read while a lease is held on it. The system ends
 * an open that won't wait with EAGAIN for as long as the lease is held,
 * which no test can hold without a program of its own, so the two opens
 * are stood in for here: the one that won't wait ends so on the leased
 * path, and every other open is the system's.
 */

import { constants } from "node:fs";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	afterEach,
	beforeAll,
	beforeEach,
	describe,
	expect,
	it,
	vi,
} from "vitest";

type Loader = typeof import("../../../../lib/internal/config/loader.ts");

/** The path a lease is held on, the path watched, and how each open of that was asked. */
const lease = vi.hoisted(
	(): { held?: string; watched?: string; asked: number[] } => ({ asked: [] }),
);

/** What the system throws from an open that won't wait on a leased file. */
const held = (): never => {
	throw Object.assign(new Error("resource temporarily unavailable"), {
		code: "EAGAIN",
	});
};

/** Note an open of the watched path, ending one of the leased path that won't wait as held. */
const asked = (path: unknown, flags: unknown): void => {
	if (typeof flags !== "number") return;
	if (path === lease.watched) lease.asked.push(flags);
	if (path === lease.held && (flags & constants.O_NONBLOCK) !== 0) held();
};

vi.mock("node:fs", async (importOriginal) => {
	const fs = await importOriginal<typeof import("node:fs")>();
	return {
		...fs,
		openSync: ((path: string, flags: number) => {
			asked(path, flags);
			return fs.openSync(path, flags);
		}) as typeof fs.openSync,
	};
});

vi.mock("node:fs/promises", async (importOriginal) => {
	const fs = await importOriginal<typeof import("node:fs/promises")>();
	return {
		...fs,
		open: (async (path: string, flags: number) => {
			asked(path, flags);
			return fs.open(path, flags);
		}) as typeof fs.open,
	};
});

describe("the package config read while a lease is held on it", () => {
	let dir = "";
	let path = "";
	let loadPackageConfig: Loader["loadPackageConfig"];
	let loadPackageConfigSync: Loader["loadPackageConfigSync"];

	// The suite's setup has loaded the reader with the system's opens,
	// so it is loaded again here to take the stood-in ones.
	beforeAll(async () => {
		vi.resetModules();
		({ loadPackageConfig, loadPackageConfigSync } = await import(
			"../../../../lib/internal/config/loader.ts"
		));
	});

	const NAMED = { version: 1, sections: { some: { key: 1 } } };

	/** The open that won't wait, and the two a read past a lease makes. */
	const AT_ONCE = constants.O_RDONLY | constants.O_NONBLOCK;
	const TWICE = [AT_ONCE, constants.O_RDONLY];

	/** Hold a lease on `leased`, watching its opens. */
	const holding = (leased: string | undefined, watched = leased): void => {
		lease.held = leased;
		lease.watched = watched;
		lease.asked = [];
	};

	beforeEach(async () => {
		dir = await mkdtemp(join(tmpdir(), "pkg-config-leased-"));
		path = join(dir, "config.json");
		await writeFile(path, JSON.stringify(NAMED), "utf8");
		holding(path);
	});

	afterEach(async () => {
		holding(undefined);
		await rm(dir, { recursive: true, force: true });
	});

	// A reader that failed on the lease would load a config it can't
	// read, which readers that fall back to their defaults take for one
	// that names nothing: whoever holds a lease would turn them all off.
	it("is read at once by waiting the lease out, not failed as unreadable", () => {
		expect(loadPackageConfigSync(path)).toEqual({
			ok: true,
			path,
			config: NAMED,
		});
		expect(lease.asked, "one open without waiting, then one waiting").toEqual(
			TWICE,
		);
	});

	it("is read in time by waiting the lease out as well", async () => {
		expect(await loadPackageConfig(path)).toEqual({
			ok: true,
			path,
			config: NAMED,
		});
		expect(lease.asked, "one open without waiting, then one waiting").toEqual(
			TWICE,
		);
	});

	// The second open is asked what it opened as the first is: a folder
	// laid there since is still said as what it is, and never read.
	it("still says what isn't a plain file after waiting", async () => {
		holding(dir);

		const atOnce = loadPackageConfigSync(dir);

		expect(atOnce).toEqual({
			ok: false,
			path: dir,
			error: `Could not read package config at ${dir}: it isn't a plain file`,
			how: "kind",
		});
		expect(await loadPackageConfig(dir)).toEqual(atOnce);
	});

	// Any other failure of the open that won't wait is the file's own,
	// and is said without a second open that might wait on it.
	it("opens once where the open fails for another reason", async () => {
		const gone = join(dir, "osprey", "config.json");
		holding(undefined, gone);

		const atOnce = loadPackageConfigSync(gone);

		expect(atOnce).toEqual({
			ok: true,
			path: gone,
			config: { version: 1, sections: {} },
		});
		expect(await loadPackageConfig(gone)).toEqual(atOnce);
		expect(
			lease.asked,
			"each reader opens a file that isn't there once",
		).toEqual([AT_ONCE, AT_ONCE]);
	});
});
