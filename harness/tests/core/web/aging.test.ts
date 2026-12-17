/**
 * A capture goes a while after anything was last written in it,
 * whoever owns the folder it lies in.
 */

import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	agedBundlesStamp,
	ageStoredBundles,
	countedBundlesMark,
} from "../../../lib/core/web/aging.ts";
import { diskSink } from "../../../lib/core/web/envelope/sink.ts";
import { removeTree } from "../../../lib/internal/files/remove-tree.ts";

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;
const WEEK = 7 * DAY;

describe("ageStoredBundles", () => {
	let root: string;

	beforeEach(() => {
		root = fs.mkdtempSync(path.join(os.tmpdir(), "bundle-aging-"));
		// A machine one of whose passes counted a capture past the bound
		// and ended: until then a pass takes nothing.
		const before = Date.now() - 2 * DAY;
		fs.writeFileSync(
			agedBundlesStamp(root),
			JSON.stringify({ began: before, ended: before }),
		);
		fs.writeFileSync(
			countedBundlesMark(root),
			JSON.stringify({ counted: before }),
		);
	});

	afterEach(() => {
		removeTree(root);
	});

	/** Date `at` as written `days` ago. */
	function dated(at: string, days: number): void {
		const when = new Date(Date.now() - days * DAY);
		fs.lutimesSync(at, when, when);
	}

	/** A capture in a session's folder, each of its files written `days` ago. */
	function capture(session: string, name: string, days: number): string {
		const dir = path.join(root, session, name);
		fs.mkdirSync(dir, { recursive: true });
		for (const file of ["dom.html", "tile-0.png"]) {
			fs.writeFileSync(path.join(dir, file), "x".repeat(100));
			dated(path.join(dir, file), days);
		}
		dated(dir, days);
		return dir;
	}

	const pass = (
		more: Partial<Parameters<typeof ageStoredBundles>[0]> = {},
	): ReturnType<typeof ageStoredBundles> =>
		ageStoredBundles({ root, olderThanMs: WEEK, everyMs: DAY, ...more });

	it("takes a capture last written over the bound ago, in any session's folder", async () => {
		const stale = capture("one", "r-aaaaaa", 8);
		const other = capture("two", "r-bbbbbb", 30);
		const fresh = capture("two", "r-cccccc", 6);

		const took = await pass();

		expect(took, "what the pass took").toEqual({
			folders: 2,
			captures: 2,
			bytes: 400,
			stuck: 0,
			listed: 0,
		});
		expect(fs.existsSync(stale), `${stale} is gone`).toBe(false);
		expect(fs.existsSync(other), `${other} is gone`).toBe(false);
		expect(fs.existsSync(fresh), `${fresh} is kept`).toBe(true);
	});

	it("takes nothing until a pass has counted a capture past the bound, however many passes found none", async () => {
		fs.rmSync(agedBundlesStamp(root));
		fs.rmSync(countedBundlesMark(root));
		const young = capture("one", "r-aaaaaa", 5);
		const at = (days: number) => ({ now: () => Date.now() + days * DAY });

		// Two passes with nothing past the bound: neither is the count
		// a taking may follow.
		expect(await pass()).toMatchObject({ captures: 0, listed: 0 });
		expect(await pass(at(1.1))).toMatchObject({ captures: 0, listed: 0 });
		expect(
			fs.existsSync(countedBundlesMark(root)),
			"a pass that counted nothing leaves no mark",
		).toBe(false);

		expect(await pass(at(3.3)), "the pass that first finds one").toMatchObject({
			captures: 0,
			listed: 1,
		});
		expect(fs.existsSync(young), `${young} stands a pass more`).toBe(true);

		expect(await pass(at(4.4))).toMatchObject({ captures: 1, listed: 0 });
		expect(fs.existsSync(young), `${young} is gone`).toBe(false);
	});

	it("counts and leaves where the mark of a count is no file of its own", async () => {
		fs.rmSync(countedBundlesMark(root));
		fs.symlinkSync(agedBundlesStamp(root), countedBundlesMark(root));
		const stale = capture("one", "r-aaaaaa", 8);

		expect(await pass()).toMatchObject({ captures: 0, listed: 1 });
		expect(fs.existsSync(stale), `${stale} stands`).toBe(true);
	});

	it("counts and leaves what is past the bound on a machine's first pass, and takes it on the next", async () => {
		fs.rmSync(agedBundlesStamp(root));
		fs.rmSync(countedBundlesMark(root));
		const stale = capture("one", "r-aaaaaa", 8);
		capture("one", "r-bbbbbb", 2);

		const first = await pass();

		expect(first, "what the first pass says").toEqual({
			folders: 1,
			captures: 0,
			bytes: 200,
			stuck: 0,
			listed: 1,
		});
		expect(fs.existsSync(stale), `${stale} stands a pass more`).toBe(true);

		const tomorrow = Date.now() + DAY + HOUR;
		const next = await pass({ now: () => tomorrow });
		expect(next).toMatchObject({ captures: 1, listed: 0 });
		expect(fs.existsSync(stale), `${stale} is gone`).toBe(false);
	});

	it("counts and leaves again after a pass that never said it ended", async () => {
		fs.writeFileSync(
			agedBundlesStamp(root),
			JSON.stringify({ began: Date.now() - 2 * DAY }),
		);
		const stale = capture("one", "r-aaaaaa", 8);

		expect(await pass()).toMatchObject({ captures: 0, listed: 1 });
		expect(fs.existsSync(stale), `${stale} stands`).toBe(true);
	});

	it("keeps a capture one of whose files was written within the bound", async () => {
		const added = capture("one", "r-aaaaaa", 20);
		fs.writeFileSync(path.join(added, "tile-1.png"), "later");
		dated(added, 20);

		await pass();

		expect(
			fs.existsSync(added),
			"a capture a browser tool still writes in stays, whatever its folder's date",
		).toBe(true);
	});

	it("keeps a capture whose folder was written within the bound, old though its files are, or with none yet", async () => {
		const opened = capture("one", "r-aaaaaa", 20);
		dated(opened, 1);
		const empty = path.join(root, "one", "r-bbbbbb");
		fs.mkdirSync(empty);

		const took = await pass();

		expect(took?.captures).toBe(0);
		expect(fs.existsSync(opened), "a file came or went there lately").toBe(
			true,
		);
		expect(fs.existsSync(empty), "one a sink has only just made").toBe(true);
	});

	it("leaves a long-held sink writing after its capture was aged out under it", async () => {
		const session = path.join(root, "one");
		const sink = diskSink(session);
		sink.writeText("dom.html", "<p/>");
		dated(path.join(sink.dir, "dom.html"), 8);
		dated(sink.dir, 8);

		const took = await pass();
		expect(took?.captures, "an idle week takes it").toBe(1);
		expect(fs.existsSync(sink.dir), "its folder with it").toBe(false);

		const written = sink.writeText("later.html", "<p>later</p>");
		expect(fs.readFileSync(written, "utf8")).toBe("<p>later</p>");
		expect(
			fs.readFileSync(
				sink.writeBinary("tile.png", Buffer.from("png").toString("base64")),
				"utf8",
			),
		).toBe("png");
	});

	it("takes nothing that is not a capture, and no session's folder", async () => {
		const session = path.join(root, "one");
		fs.mkdirSync(session);
		const owner = path.join(session, "owner.json");
		fs.writeFileSync(owner, "{}");
		const loose = path.join(session, "r-looses");
		fs.writeFileSync(loose, "a file named as a capture is");
		const hand = path.join(session, "kept-by-hand");
		fs.mkdirSync(hand);
		const elsewhere = fs.mkdtempSync(path.join(os.tmpdir(), "bundle-else-"));
		fs.writeFileSync(path.join(elsewhere, "theirs"), "another folder's file");
		const link = path.join(session, "r-linked");
		fs.symlinkSync(elsewhere, link);
		// A link where a session's folder stands, to a folder holding what
		// reads as an old capture: the one place a pass could leave its root.
		const theirs = path.join(elsewhere, "r-eeeeee");
		fs.mkdirSync(theirs);
		dated(theirs, 40);
		fs.symlinkSync(elsewhere, path.join(root, "linked-session"));
		// What lies under a dot is the root's own, and is no session's.
		const aside = capture(".kept", "r-ffffff", 40);
		const emptied = capture("emptied", "r-dddddd", 40);
		for (const at of [owner, loose, hand, link, session]) dated(at, 40);

		try {
			const took = await pass();

			expect(took?.captures, "only the one capture went").toBe(1);
			expect(took?.folders, "the two sessions' folders alone are read").toBe(2);
			expect(fs.existsSync(theirs), "nothing past a linked session").toBe(true);
			expect(fs.existsSync(aside), "nor what lies under a dot").toBe(true);
			expect(fs.existsSync(emptied), `${emptied} is gone`).toBe(false);
			for (const kept of [owner, loose, hand, session]) {
				expect(fs.existsSync(kept), `${kept} is kept`).toBe(true);
			}
			expect(
				fs.existsSync(path.join(elsewhere, "theirs")),
				"what a link named as a capture leads to is untouched",
			).toBe(true);
			expect(
				fs.existsSync(path.join(root, "emptied")),
				"a session's folder stays, for the reaping of dead sessions to read",
			).toBe(true);
		} finally {
			removeTree(elsewhere);
		}
	});

	it("walks once in a while for the whole machine, by a stamp in the root", async () => {
		capture("one", "r-aaaaaa", 8);
		expect(await pass(), "a pass two days after the last walks").toBeDefined();
		const later = capture("one", "r-bbbbbb", 8);

		expect(
			await pass(),
			"a second start within the interval walks nothing",
		).toBeUndefined();
		expect(fs.existsSync(later), `${later} waits for the next pass`).toBe(true);

		const tomorrow = Date.now() + DAY + HOUR;
		const took = await pass({ now: () => tomorrow });
		expect(took?.captures, "a day on, the pass walks again").toBe(1);
	});

	it("stops at the most a pass takes, and says it stopped full", async () => {
		capture("one", "r-aaaaaa", 8);
		capture("one", "r-bbbbbb", 8);
		capture("two", "r-cccccc", 8);

		// A capture here weighs three entries, its folder and two files:
		// the second reaches the most, and is taken whole.
		const took = await pass({ most: { entries: 4, bytes: 1024 * 1024 } });

		expect(took?.captures, "it took its most and no more").toBe(2);
		expect(took?.full, "and said it stopped full").toBe(true);
		const stamped: unknown = JSON.parse(
			fs.readFileSync(agedBundlesStamp(root), "utf8"),
		);
		expect(
			stamped,
			"the stamp says so, which brings the next pass on",
		).toMatchObject({ captures: 2, full: true, stuck: 0 });
		const left = ["one/r-aaaaaa", "one/r-bbbbbb", "two/r-cccccc"].filter((at) =>
			fs.existsSync(path.join(root, at)),
		);
		expect(left.length, "one capture waits for the pass after").toBe(1);
	});

	it("counts a capture past the bound that won't go, and takes the rest", async () => {
		const stuck = capture("one", "r-aaaaaa", 8);
		const goes = capture("one", "r-bbbbbb", 8);
		// A folder its owner can't write holds what rm can't unlink.
		fs.chmodSync(stuck, 0o500);
		dated(stuck, 8);

		try {
			const took = await pass();

			expect(took).toMatchObject({ captures: 1, stuck: 1 });
			expect(fs.existsSync(stuck), `${stuck} stands`).toBe(true);
			expect(fs.existsSync(goes), `${goes} is gone`).toBe(false);
		} finally {
			fs.chmodSync(stuck, 0o700);
		}
	});

	it("keeps every capture where the stamp can be neither read nor written", async () => {
		const stale = capture("one", "r-aaaaaa", 8);
		fs.rmSync(agedBundlesStamp(root));
		fs.mkdirSync(agedBundlesStamp(root));

		const took = await pass();

		expect(took, "no pass is known to have ended, so it counts").toMatchObject({
			captures: 0,
			listed: 1,
		});
		expect(fs.existsSync(stale), `${stale} stands`).toBe(true);
	});

	it("answers nothing, and makes no folder, where no root stands", async () => {
		const none = path.join(root, "never-made");

		expect(
			await ageStoredBundles({ root: none, olderThanMs: WEEK, everyMs: DAY }),
		).toBeUndefined();
		expect(fs.existsSync(none), "the pass made no root").toBe(false);
	});
});
