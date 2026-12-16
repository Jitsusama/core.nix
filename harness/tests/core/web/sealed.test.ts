/**
 * Where the person's cookies lie outside their browser: one folder of
 * pi's state the fence hides, never the temporary folder, which with a
 * hypha loaded is its scratch, where every fenced command reads.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { profileRoot } from "../../../lib/core/web/browser/profile.ts";
import { copiedAside } from "../../../lib/core/web/cookies/extract.ts";
import {
	liesSealed,
	sealedDir,
	sealedFolder,
} from "../../../lib/core/web/sealed.ts";

let state: string;

beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "sealed-"));
	vi.stubEnv("XDG_STATE_HOME", state);
});

afterEach(() => {
	vi.unstubAllEnvs();
	chmodSync(state, 0o700);
	rmSync(state, { recursive: true, force: true });
});

/** Makes pi's state a folder nothing can be made in, as a fence shows it. */
function closed(): void {
	mkdirSync(sealedDir(), { recursive: true });
	chmodSync(sealedDir(), 0o500);
}

describe("the folder of pi's state the person's cookies lie in", () => {
	it("makes a folder within it, the person's alone", () => {
		const made = sealedFolder("chrome");

		expect(made).toBe(join(sealedDir(), "chrome"));
		expect(statSync(made ?? "").mode & 0o777).toBe(0o700);
		expect(
			liesSealed(join(made ?? "", "1-ab")),
			"a profile in it counts as sealed",
		).toBe(true);
	});

	it("makes none where pi's state can't be written, as in a fence", () => {
		closed();

		expect(sealedFolder("chrome")).toBe(undefined);
		chmodSync(sealedDir(), 0o700);
	});

	it("counts no path beside it as within it", () => {
		expect(
			liesSealed(`${sealedDir()}-beside/chrome`),
			"a folder whose name only begins as the sealed one's",
		).toBe(false);
		expect(
			liesSealed(join(tmpdir(), "pi-web-chrome/1-ab")),
			"a profile in the temporary folder",
		).toBe(false);
	});
});

describe("the profile of the browser a tool drives", () => {
	it("lies in the sealed folder, not the temporary one", () => {
		expect(profileRoot()).toBe(join(sealedDir(), "chrome"));
	});

	// A pi that itself runs in a fence still drives a browser: it reads
	// none of the person's cookies, so its profile holds none.
	it("stays in the temporary folder where pi's state can't be written", () => {
		closed();

		expect(profileRoot()).toBe(join(tmpdir(), "pi-web-chrome"));
		chmodSync(sealedDir(), 0o700);
	});
});

describe("the copy of Chrome's cookie file pi queries", () => {
	let cookies: string;

	beforeEach(() => {
		cookies = join(state, "Cookies");
		writeFileSync(cookies, "sealed\n");
		writeFileSync(`${cookies}-wal`, "more\n");
	});

	it("is made in a folder of its own within the sealed folder, and goes with it", () => {
		const before = readdirSync(tmpdir());

		const copy = copiedAside(cookies);

		expect(liesSealed(copy?.db ?? ""), "the copy lies sealed").toBe(true);
		expect(existsSync(`${copy?.db}-wal`), "its log beside it").toBe(true);
		expect(
			statSync(join(copy?.db ?? "", "..")).mode & 0o777,
			"the person's alone",
		).toBe(0o700);
		expect(readdirSync(tmpdir()), "nothing in the temporary folder").toEqual(
			before,
		);
		copy?.remove();
		expect(readdirSync(join(sealedDir(), "cookies"))).toEqual([]);
	});

	it("is not made at all where the sealed folder can't be written", () => {
		closed();
		const before = readdirSync(tmpdir());

		expect(copiedAside(cookies)).toBe(undefined);
		expect(readdirSync(tmpdir())).toEqual(before);
		chmodSync(sealedDir(), 0o700);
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
});
