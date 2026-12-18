/**
 * A pass ahead of a carry, as it is named and kept
 * (lib/internal/carry/scratch-ahead.ts): what its file says and what
 * is read of one, what a pass sends after those before it, what the
 * machine a session runs on keeps of them, and the sum a scratch is
 * counted by.
 */

import { describe, expect, it } from "vitest";
import {
	A_FOLDER,
	type AheadSaid,
	aheadFileOf,
	aheadFolderOf,
	aheadNamedIn,
	aheadPartOf,
	aheadWritten,
	changedSince,
	GONE_MOST,
	landedAt,
	nextPass,
	PASS_MOST,
	type Sent,
	type Standing,
	sentAfter,
	sentRead,
	sentWritten,
	worthAhead,
} from "../../../../lib/internal/carry/scratch-ahead.ts";

const SESSION = "01a19111-ahead";
const QUEST = "QEST-20261218-AHEAD";

/** The machine the passes are sent to. */
const TO = "osprey";

const SUM = "a".repeat(64);

/**
 * A file as a walk found it, `bytes` long, written for the `nth`
 * time, at a time that many seconds on unless `modified` says one.
 */
const found = (bytes: number, nth = 1, modified = 100 + nth): Standing => ({
	size: bytes,
	signature: `${bytes}.${nth}`,
	modified,
});

/** A folder as a walk found it. */
const folder: Standing = { size: 0, signature: A_FOLDER, modified: 100 };

/** The files a walk found, by path. */
const walk = (files: Record<string, Standing>) =>
	new Map(Object.entries(files));

/** A pass of one part, as its file is to say it. */
const pass = (said: Partial<AheadSaid> = {}): AheadSaid => ({
	pass: 2,
	after: 1,
	to: TO,
	gone: [],
	parts: [{ file: aheadPartOf(SESSION, 2, 1), bytes: 2048, sha256: SUM }],
	...said,
});

/** What is read of the file a pass would write. */
const read = (said: AheadSaid) =>
	aheadNamedIn(JSON.parse(aheadWritten(SESSION, QUEST, said)), SESSION);

/** What is kept once a first pass sent `files`, landed or not. */
function first(files: Record<string, Standing>, landed = true): Sent {
	const now = walk(files);
	const sent = sentAfter(undefined, now, changedSince(now, undefined), {
		to: TO,
		pass: 1,
	});
	return landed ? landedAt(sent, 1) : sent;
}

/** What is kept once the pass after `sent` sent what changed of `files`. */
function next(sent: Sent, files: Record<string, Standing>): Sent {
	const now = walk(files);
	const to = { to: TO, pass: nextPass(sent) };
	return sentAfter(sent, now, changedSince(now, sent), to);
}

describe("a pass's names", () => {
	it("names its file for its session, beside a done file's", () => {
		expect(aheadFileOf(SESSION)).toBe(`${SESSION}.ahead.json`);
	});

	it("names a part for its pass and its place in it", () => {
		expect(aheadPartOf(SESSION, 3, 2)).toBe(`${SESSION}.ahead.3.2.tar`);
	});

	it("lays under the harness's own folder for the machine left", () => {
		expect(aheadFolderOf("/s/Q", "skiff", SESSION)).toBe(
			`/s/Q/bulk/skiff/${SESSION}.ahead`,
		);
	});
});

describe("a pass's file", () => {
	it("says its session and its parts as a done file does", () => {
		const said = JSON.parse(aheadWritten(SESSION, QUEST, pass()));

		expect(said.session).toBe(SESSION);
		expect(said.scratch.parts).toEqual(pass().parts);
		expect(said.ahead).toEqual({ pass: 2, after: 1, to: TO, gone: [] });
	});

	it("is read as the pass it was written from", () => {
		const said = pass({ gone: ["labs/old.bin", "notes/a b.md"] });

		expect(read(said)).toEqual(said);
	});

	it("is read with no part where only paths are gone", () => {
		const said = pass({ parts: [], gone: ["labs/old.bin"] });

		expect(read(said)).toEqual(said);
	});

	it("is no pass of another session's", () => {
		const said = JSON.parse(aheadWritten("another", QUEST, pass()));

		expect(aheadNamedIn(said, SESSION)).toMatch(/not this session's/);
	});

	it("is no pass where a part bears a carry's name", () => {
		const part = { file: `${SESSION}.scratch.1.tar`, bytes: 9, sha256: SUM };

		expect(read(pass({ parts: [part] }))).toMatch(/part 1 as no carry/);
	});

	it("is no pass where a part bears another pass's name", () => {
		const part = { file: aheadPartOf(SESSION, 1, 1), bytes: 9, sha256: SUM };

		expect(read(pass({ parts: [part] }))).toMatch(/part 1 as no carry/);
	});

	it.each([
		["numbered none", { pass: 0, after: 0 }],
		["following itself", { pass: 2, after: 2 }],
		["following a later one", { pass: 2, after: 3 }],
		["numbered past any a pass bears", { pass: PASS_MOST + 1 }],
	])("is no pass %s", (_, numbered) => {
		expect(read(pass(numbered))).toMatch(/numbers its pass/);
	});

	it("is no pass where it holds the scratch whole and names no part of it", () => {
		const emptied = pass({ pass: 9, after: 0, parts: [] });

		expect(read(emptied)).toMatch(/holds the scratch whole and names no part/);
		expect(read({ ...emptied, bare: true })).toEqual({
			...emptied,
			bare: true,
		});
	});

	it.each([
		"../above",
		"/etc/passwd",
		"labs/../../above",
		"labs//twice",
		"labs/",
		"",
	])("is no pass where %j is named gone", (path) => {
		expect(read(pass({ gone: [path] }))).toMatch(/none of a scratch/);
	});

	it("is no pass that names more gone than a pass names", () => {
		const gone = Array.from({ length: GONE_MOST + 1 }, (_, n) => `f${n}`);

		expect(read(pass({ gone }))).toMatch(/in no list a pass writes/);
	});

	it("is no pass for a machine by no machine's name", () => {
		expect(read(pass({ to: "../osprey" }))).toMatch(/no machine/);
	});

	it("is read as a pass that holds nothing of the scratch where it says so", () => {
		const said = pass({ pass: 1, after: 0, parts: [], bare: true });

		expect(JSON.parse(aheadWritten(SESSION, QUEST, said)).ahead).toEqual({
			pass: 1,
			after: 0,
			to: TO,
			gone: [],
			bare: true,
		});
		expect(read(said)).toEqual(said);
	});

	it.each([
		["a part", {}],
		["a pass before it", { parts: [] }],
		["a path gone", { pass: 1, after: 0, parts: [], gone: ["a.md"] }],
	])("is no pass that says it holds nothing beside %s", (_, more) => {
		expect(read(pass({ ...more, bare: true }))).toMatch(
			/holds nothing of the scratch/,
		);
	});

	it("is no pass where what it says of holding nothing is no yes", () => {
		const said = JSON.parse(aheadWritten(SESSION, QUEST, pass()));
		said.ahead.bare = "yes";

		expect(aheadNamedIn(said, SESSION)).toMatch(/holds nothing of the scratch/);
	});

	it("says what its session's trees were named as, after all else", () => {
		const trees = [{ path: "trees/a", branch: "a" }];

		const text = aheadWritten(SESSION, QUEST, pass(), trees);

		expect(JSON.parse(text).trees).toEqual(trees);
		expect(Object.keys(JSON.parse(text)).at(-1)).toBe("trees");
		expect(aheadNamedIn(JSON.parse(text), SESSION)).toEqual(pass());
	});
});

describe("what a pass sends", () => {
	it("is the scratch whole where none went before", () => {
		const now = walk({ "a.md": found(3), "labs/b.bin": found(9) });

		const changed = changedSince(now, undefined);

		expect(changed.after).toBe(0);
		expect([...changed.goes]).toEqual(["a.md", "labs/b.bin"]);
		expect(changed.gone).toEqual([]);
	});

	it("is nothing where nothing was written since the pass that landed", () => {
		const files = { "a.md": found(3), "labs/b.bin": found(9) };

		const changed = changedSince(walk(files), first(files));

		expect(changed).toEqual({ after: 1, goes: new Set(), gone: [] });
	});

	it("is a file written again, and one made since", () => {
		const sent = first({ "a.md": found(3), "labs/b.bin": found(9) });
		const now = walk({
			"a.md": found(3, 2),
			"labs/b.bin": found(9),
			"labs/c.bin": found(5),
		});

		expect([...changedSince(now, sent).goes]).toEqual(["a.md", "labs/c.bin"]);
	});

	it("names a file gone that the scratch no longer holds", () => {
		const sent = first({ "a.md": found(3), "labs/b.bin": found(9) });

		const changed = changedSince(walk({ "a.md": found(3) }), sent);

		expect(changed.gone).toEqual(["labs/b.bin"]);
		expect(changed.goes.size).toBe(0);
	});

	it("is the scratch whole again while the first pass hasn't landed", () => {
		const files = { "a.md": found(3) };

		const changed = changedSince(walk(files), first(files, false));

		expect(changed.after).toBe(0);
		expect([...changed.goes]).toEqual(["a.md"]);
	});

	it("sends again what a pass that hasn't landed sent", () => {
		const one = first({ "a.md": found(3), "b.md": found(4) });
		const files = { "a.md": found(3), "b.md": found(4, 2) };
		const two = next(one, files);

		const changed = changedSince(walk(files), two);

		expect(changed.after).toBe(1);
		expect([...changed.goes]).toEqual(["b.md"]);
	});

	it("sends nothing again once that pass is known to have landed", () => {
		const one = first({ "a.md": found(3), "b.md": found(4) });
		const files = { "a.md": found(3), "b.md": found(4, 2) };
		const two = landedAt(next(one, files), 2);

		expect(changedSince(walk(files), two)).toEqual({
			after: 2,
			goes: new Set(),
			gone: [],
		});
	});

	it("names gone again what a pass that hasn't landed named", () => {
		const one = first({ "a.md": found(3), "b.md": found(4) });
		const files = { "a.md": found(3) };
		const two = next(one, files);

		expect(changedSince(walk(files), two).gone).toEqual(["b.md"]);
		expect(changedSince(walk(files), landedAt(two, 2)).gone).toEqual([]);
	});

	it("sends a file again that came back after it was named gone", () => {
		const one = first({ "a.md": found(3), "b.md": found(4) });
		const two = landedAt(next(one, { "a.md": found(3) }), 2);

		const changed = changedSince(
			walk({ "a.md": found(3), "b.md": found(4) }),
			two,
		);

		expect([...changed.goes]).toEqual(["b.md"]);
	});

	it("takes away first a file whose time went back", () => {
		const sent = first({ "a.md": found(3, 1, 500) });

		const changed = changedSince(walk({ "a.md": found(4, 2, 400) }), sent);

		expect([...changed.goes]).toEqual(["a.md"]);
		expect(changed.gone).toEqual(["a.md"]);
	});

	it("takes it away by the latest time any pass sent it with", () => {
		const one = first({ "a.md": found(3, 1, 500) });
		const two = next(one, { "a.md": found(4, 2, 400) });

		const changed = changedSince(walk({ "a.md": found(5, 3, 450) }), two);

		expect(changed.gone).toEqual(["a.md"]);
	});

	it("takes away first a folder that is now a file, and a file now one", () => {
		const sent = first({
			labs: folder,
			"labs/b.bin": found(9),
			notes: found(2),
		});
		const now = walk({ labs: found(7), notes: folder, "notes/a.md": found(1) });

		const changed = changedSince(now, sent);

		expect([...changed.goes]).toEqual(["labs", "notes", "notes/a.md"]);
		expect(changed.gone).toEqual(["labs", "labs/b.bin", "notes"]);
	});

	it("sends again a file its packing left out, and names it gone if it goes", () => {
		const one = first({ "a.md": found(3), "b.md": found(4) });
		const now = walk({ "a.md": found(3), "b.md": found(4, 2) });
		const to = { to: TO, pass: 2 };
		const left = new Set(["b.md"]);
		const two = landedAt(
			sentAfter(one, now, changedSince(now, one), to, left),
			2,
		);

		expect([...changedSince(now, two).goes]).toEqual(["b.md"]);
		expect(changedSince(walk({ "a.md": found(3) }), two).gone).toEqual([
			"b.md",
		]);
	});

	it("names gone a new file its packing left out, whose part may hold it, once it goes", () => {
		const one = first({ "a.md": found(3) });
		const now = walk({ "a.md": found(3), "out.tmp": found(4) });
		const to = { to: TO, pass: 2 };
		const left = new Set(["out.tmp"]);
		const two = landedAt(
			sentAfter(one, now, changedSince(now, one), to, left),
			2,
		);

		expect([...changedSince(now, two).goes]).toEqual(["out.tmp"]);
		expect(changedSince(walk({ "a.md": found(3) }), two).gone).toEqual([
			"out.tmp",
		]);
	});

	it("keeps nothing of a new folder its packing left out", () => {
		const one = first({ "a.md": found(3) });
		const now = walk({ "a.md": found(3), labs: folder });
		const to = { to: TO, pass: 2 };

		const two = sentAfter(
			one,
			now,
			changedSince(now, one),
			to,
			new Set(["labs"]),
		);

		expect([...two.files.keys()]).toEqual(["a.md"]);
	});

	it("goes whole where more is gone than a pass names", () => {
		const many = Object.fromEntries(
			Array.from({ length: GONE_MOST + 1 }, (_, n) => [`f${n}`, found(1)]),
		);
		const now = walk({ "a.md": found(3) });

		const changed = changedSince(now, first({ ...many, "a.md": found(3) }));

		expect(changed).toEqual({ after: 0, goes: new Set(["a.md"]), gone: [] });
	});

	it("builds on no pass before the last that went whole", () => {
		const one = first({ "a.md": found(3) });
		const now = walk({ "a.md": found(3) });
		const whole = { after: 0, goes: new Set(["a.md"]), gone: [] };
		const two = sentAfter(one, now, whole, { to: TO, pass: 2 });

		expect(two.landed).toBe(0);
		expect(changedSince(now, two).after).toBe(0);
		expect(changedSince(now, landedAt(two, 2)).after).toBe(2);
	});
});

describe("what is kept of the passes sent", () => {
	it("numbers the first pass one, and each after it the next", () => {
		expect(nextPass(undefined)).toBe(1);
		expect(nextPass(first({ "a.md": found(3) }))).toBe(2);
	});

	it("takes no pass as landed that was never written", () => {
		const sent = first({ "a.md": found(3) }, false);

		expect(landedAt(sent, 2).landed).toBe(0);
		expect(landedAt(sent, 1).landed).toBe(1);
	});

	it("is read back as it was written", () => {
		const one = first({ "a.md": found(3), "b c.md": found(4) });
		const two = next(one, { "a.md": found(3, 2) });

		expect(sentRead(sentWritten(two), TO)).toEqual(two);
	});

	it.each([
		["none was written", undefined],
		["it is no record", "{"],
		["it holds another shape", JSON.stringify({ to: TO, pass: 1 })],
	])("remembers nothing where %s", (_, text) => {
		expect(sentRead(text, TO)).toBeUndefined();
	});

	it("remembers nothing of passes sent to another machine", () => {
		const text = sentWritten(first({ "a.md": found(3) }));

		expect(sentRead(text, "tern")).toBeUndefined();
	});
});

describe("whether a scratch is worth a pass", () => {
	it.each([
		["a few notes", 20, 200_000, false],
		["what one archive holds in a few files", 50, 300 * 1024 ** 2, false],
		["a gibibyte", 10, 1024 ** 3, true],
		["thousands of small files", 5000, 10_000_000, true],
	])("says of %s: %s files", (_, files, bytes, worth) => {
		expect(worthAhead(files, bytes)).toBe(worth);
	});
});
