/**
 * Where the person's cookies lie outside their browser: one folder of
 * pi's state the fence hides, never the temporary folder, which with a
 * hypha loaded is its scratch, where every fenced command reads and
 * writes.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	statSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	profileRoot,
	reapOrphanProfiles,
} from "../../../lib/core/web/browser/profile.ts";
import { copiedAside } from "../../../lib/core/web/cookies/extract.ts";
import { sealedDir, sealedFolder } from "../../../lib/core/web/sealed.ts";

/** A mode keeps nothing from root, so a case that stands on one is no case for it. */
const asRoot = process.getuid?.() === 0;

/** No process bears it: past the most pids a machine gives out. */
const DEAD_PID = 2 ** 31 - 2;

let home: string;
let temp: string;

beforeEach(() => {
	home = mkdtempSync(join(tmpdir(), "sealed-"));
	temp = join(home, "temp");
	mkdirSync(temp);
	vi.stubEnv("HOME", home);
	vi.stubEnv("XDG_STATE_HOME", "");
	// Its own, since every worker of a run writes the shared one.
	vi.stubEnv("TMPDIR", temp);
});

afterEach(() => {
	for (const closed of [sealedDir(), join(sealedDir(), "chrome")]) {
		if (existsSync(closed)) chmodSync(closed, 0o700);
	}
	vi.unstubAllEnvs();
	rmSync(home, { recursive: true, force: true });
});

/** Makes pi's state a folder nothing can be made in, as a fence shows it. */
function closed(): void {
	mkdirSync(sealedDir(), { recursive: true });
	chmodSync(sealedDir(), 0o500);
}

/** Lays a profile in `root` as the pid `owner` would have left it. */
function profileOf(root: string, owner: number): string {
	const profile = join(root, `${owner}-0123456789ab`);
	mkdirSync(profile, { recursive: true });
	writeFileSync(
		join(profile, "owner.json"),
		JSON.stringify({ ownerPid: owner }),
	);
	return profile;
}

describe("the folder of pi's state the person's cookies lie in", () => {
	it("makes a folder within it, the person's alone", () => {
		const made = sealedFolder("chrome");

		expect(made).toBe(join(sealedDir(), "chrome"));
		expect(statSync(made ?? "").mode & 0o777).toBe(0o700);
		expect(readdirSync(made ?? ""), "what trying it left").toEqual([]);
	});

	it.skipIf(asRoot)(
		"makes none where pi's state can't be written, as in a fence",
		() => {
			closed();

			expect(sealedFolder("chrome")).toBe(undefined);
		},
	);

	it.skipIf(asRoot)(
		"makes none where the folder stands and can't be written",
		() => {
			chmodSync(sealedFolder("chrome") ?? "", 0o500);

			expect(sealedFolder("chrome")).toBe(undefined);
			expect(profileRoot()).toBe(join(temp, "pi-web-chrome"));
		},
	);

	// The fence's row names the folder from the home folder, so state
	// kept elsewhere is hidden from no command.
	it("makes none where pi's state lies outside the home's own", () => {
		vi.stubEnv("XDG_STATE_HOME", join(home, "elsewhere"));

		expect(sealedFolder("chrome")).toBe(undefined);
		expect(existsSync(join(home, "elsewhere")), "anything made there").toBe(
			false,
		);
	});
});

describe("the profile of the browser a tool drives", () => {
	it("lies in the sealed folder, not the temporary one", () => {
		expect(profileRoot()).toBe(join(sealedDir(), "chrome"));
	});

	// A pi that itself runs in a fence still drives a browser: it reads
	// none of the person's cookies, so its browser carries none.
	it.skipIf(asRoot)(
		"stays in the temporary folder where pi's state can't be written",
		() => {
			closed();

			expect(profileRoot()).toBe(join(temp, "pi-web-chrome"));
		},
	);

	it("is swept of a dead pi's, and not of a live one's", () => {
		const dead = profileOf(profileRoot(), DEAD_PID);
		const live = profileOf(profileRoot(), process.pid);

		reapOrphanProfiles();

		expect(existsSync(dead), "the dead pi's profile").toBe(false);
		expect(existsSync(live), "the live pi's profile").toBe(true);
	});

	// The sweep removes by path, and a fenced command writes the
	// temporary folder: a link at the profiles' name there had pi remove
	// what it led to, each entry no live pid began the name of.
	it("is not swept in the temporary folder, where a command may lay a link", () => {
		const led = join(home, "led-to");
		mkdirSync(join(led, "kept"), { recursive: true });
		symlinkSync(led, join(temp, "pi-web-chrome"));
		const left = profileOf(join(temp, "pi-web-chrome"), DEAD_PID);

		reapOrphanProfiles();

		expect(existsSync(join(led, "kept")), "what the link led to").toBe(true);
		expect(existsSync(left), "a profile left through it").toBe(true);
	});
});

describe("the copy of Chrome's cookie file pi queries", () => {
	let cookies: string;

	beforeEach(() => {
		cookies = join(home, "Cookies");
		writeFileSync(cookies, "sealed\n");
		writeFileSync(`${cookies}-wal`, "more\n");
	});

	it("is made in a folder of its own within the sealed folder, and goes with it", () => {
		const copy = copiedAside(cookies);

		expect(dirname(dirname(copy?.db ?? ""))).toBe(join(sealedDir(), "cookies"));
		expect(existsSync(`${copy?.db}-wal`), "its log beside it").toBe(true);
		expect(
			statSync(join(copy?.db ?? "", "..")).mode & 0o777,
			"the person's alone",
		).toBe(0o700);
		expect(readdirSync(temp), "in the temporary folder").toEqual([]);
		copy?.remove();
		expect(readdirSync(join(sealedDir(), "cookies"))).toEqual([]);
	});

	it.skipIf(asRoot)(
		"is not made at all where the sealed folder can't be written",
		() => {
			closed();

			expect(copiedAside(cookies)).toBe(undefined);
			expect(readdirSync(temp), "in the temporary folder").toEqual([]);
		},
	);

	it("leaves no folder where the file can't be copied", () => {
		expect(() => copiedAside(join(home, "absent"))).toThrow(/ENOENT/);

		expect(readdirSync(join(sealedDir(), "cookies"))).toEqual([]);
	});

	// A pi killed mid-query leaves its copy; another's, a moment old,
	// is still being read.
	it("takes with it a copy an earlier pi left an hour ago, and no newer one", () => {
		const left = join(sealedFolder("cookies") ?? "", "query-left");
		const fresh = join(sealedFolder("cookies") ?? "", "query-fresh");
		for (const folder of [left, fresh]) {
			mkdirSync(folder);
			writeFileSync(join(folder, "Cookies"), "sealed\n");
		}
		const anHourAgo = new Date(Date.now() - 61 * 60_000);
		utimesSync(left, anHourAgo, anHourAgo);

		const copy = copiedAside(cookies);

		expect(existsSync(left), "the old copy").toBe(false);
		expect(existsSync(fresh), "the newer one").toBe(true);
		copy?.remove();
	});

	// Until 16 December 2026 the copy lay in the temporary folder, and
	// a pi killed mid-query left every site's cookies there.
	it("takes the copies an earlier pi left in the temporary folder", () => {
		const former = join(temp, "pi-chrome-cookies-1796000000000.db");
		const beside = join(temp, "pi-chrome-cookies-notes.txt");
		for (const file of [former, `${former}-wal`, beside]) {
			writeFileSync(file, "sealed\n");
		}

		copiedAside(cookies)?.remove();

		expect(existsSync(former), "the former copy").toBe(false);
		expect(existsSync(`${former}-wal`), "its log").toBe(false);
		expect(existsSync(beside), "another file named alike").toBe(true);
	});
});
