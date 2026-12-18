/**
 * What a machine's pi-carry says its arrival takes, and how a leaving
 * side reads that word where a carry's order holds it: a room's own,
 * so a room that says nothing, or nothing that reads, is never taken
 * to make a tree in the trees its sessions share.
 */

import { describe, expect, it } from "vitest";
import {
	landsParkedSaid,
	roomTreesSaid,
	scratchAheadSaid,
	scratchGzippedSaid,
	scratchHiddenNamesSaid,
	sessionParentSaid,
	takesKept,
	takesSaid,
	UNREAD,
	UNSAID,
} from "../../../../lib/internal/carry/arrival-takes.ts";

/** A disk on which only `folders` are folders. */
const diskOf = (...folders: string[]) => ({
	isFolder: (path: string) => folders.includes(path),
});

const ROOM = diskOf("/wharf", "/wharf/wharf.git/objects", "/wharf/trees");

describe("what a pi-carry says its arrival takes", () => {
	// Under both keys: a leaving harness from before the newer one
	// reads only the older, and takes a line without it for no word.
	it("says on a room's disk that it makes a tree in the room's shared trees, on one line, under its newer key and its older", () => {
		expect(takesSaid(ROOM)).toBe(
			'{"takes":1,"roomTrees":true,"sharedTrees":true,"wants":true,"scratchParts":true,"scratchPartsAwaited":true,"sessionParent":true,"scratchHiddenNames":true,"scratchGzipped":true,"scratchAhead":true,"packsParked":true,"landsParked":true}',
		);
	});

	// A node asks the pack's words only of a machine that says so.
	it("says it packs a parked session where it lies, on any disk", () => {
		const said = [takesSaid(ROOM), takesSaid(diskOf())];

		expect(
			said.map((line) => JSON.parse(line).packsParked),
			"a room's disk and one that is none",
		).toEqual([true, true]);
	});

	// A pi-carry from before the key refuses `--parked` as an option it
	// doesn't know, so a node offers a parked landing only where it is
	// said, and wakes a resting session to carry it anywhere else.
	it("says an arrival asked --parked lands a session at rest parked, on any disk, which a leaving side reads only said so", () => {
		const said = [takesSaid(ROOM), takesSaid(diskOf())];

		expect(said.map(landsParkedSaid)).toEqual([true, true]);
		const others = [
			undefined,
			"",
			"unsaid",
			'{"takes":1,"scratchAhead":true}',
			'{"takes":1,"landsParked":"true"}',
			'{"takes":2,"landsParked":true}',
		];
		expect(others.map(landsParkedSaid)).toEqual(others.map(() => false));
	});

	// A pi-carry from before the key lays a carry's one archive as the
	// scratch whole, so a leaving side brings only what changed since
	// a pass sent ahead where the arrival said it places one.
	it("says an arrival places a scratch sent ahead, on any disk, which a leaving side reads only said so", () => {
		const said = [takesSaid(ROOM), takesSaid(diskOf())];

		expect(said.map(scratchAheadSaid)).toEqual([true, true]);
		const others = [
			undefined,
			"",
			"unsaid",
			'{"takes":1,"scratchParts":true,"scratchGzipped":true}',
			'{"takes":1,"scratchAhead":1}',
			'{"takes":2,"scratchAhead":true}',
		];
		expect(others.map(scratchAheadSaid)).toEqual(others.map(() => false));
	});

	// A pi-carry from before the key reads a gzipped archive's name as
	// no archive's, so a leaving side gzips one only said so.
	it("says an arrival unzips a scratch's archive that crossed gzipped, on any disk, which a leaving side reads only said so", () => {
		const said = [takesSaid(ROOM), takesSaid(diskOf())];

		expect(said.map(scratchGzippedSaid)).toEqual([true, true]);
		const others = [
			undefined,
			"",
			"unsaid",
			'{"takes":1,"scratchParts":true,"scratchHiddenNames":true}',
			'{"takes":1,"scratchGzipped":"yes"}',
			'{"takes":2,"scratchGzipped":true}',
		];
		expect(others.map(scratchGzippedSaid)).toEqual(others.map(() => false));
	});

	// A pi-carry from before the key ends its laying at the first hidden
	// name an archive brings, so a leaving side packs one only said so.
	it("says an arrival lays a hidden name below a scratch's top, on any disk, which a leaving side reads only said so", () => {
		const said = [takesSaid(ROOM), takesSaid(diskOf())];

		expect(said.map(scratchHiddenNamesSaid)).toEqual([true, true]);
		const others = [
			undefined,
			"",
			"unsaid",
			'{"takes":1,"scratchParts":true,"sessionParent":true}',
			'{"takes":1,"scratchHiddenNames":"yes"}',
			'{"takes":2,"scratchHiddenNames":true}',
		];
		expect(others.map(scratchHiddenNamesSaid)).toEqual(others.map(() => false));
	});

	it("says an arrival starts a session on a rolled log and lays the whole log that follows, on any disk, which a leaving side reads only said so", () => {
		const said = [takesSaid(ROOM), takesSaid(diskOf())];

		expect(said.map(sessionParentSaid)).toEqual([true, true]);
		const older = '{"takes":1,"scratchParts":true,"scratchPartsAwaited":true}';
		const others = [
			undefined,
			"",
			"unsaid",
			older,
			'{"takes":1,"sessionParent":"yes"}',
			'{"takes":2,"sessionParent":true}',
		];
		expect(others.map(sessionParentSaid)).toEqual(others.map(() => false));
	});

	it("says an arrival lays a scratch's parts that land after its session started, on any disk", () => {
		const said = [takesSaid(ROOM), takesSaid(diskOf())].map(
			(line) => JSON.parse(line).scratchPartsAwaited,
		);

		expect(said).toEqual([true, true]);
	});

	it("says an arrival lays again what its session had standing to its person, on any disk", () => {
		const said = [takesSaid(ROOM), takesSaid(diskOf())].map(
			(line) => JSON.parse(line).wants,
		);

		expect(said).toEqual([true, true]);
	});

	it("says it makes none where the disk is no room's", () => {
		const none =
			'{"takes":1,"roomTrees":false,"sharedTrees":false,"wants":true,"scratchParts":true,"scratchPartsAwaited":true,"sessionParent":true,"scratchHiddenNames":true,"scratchGzipped":true,"scratchAhead":true,"packsParked":true,"landsParked":true}';
		expect(takesSaid(diskOf("/wharf", "/wharf/trees")), "no store").toBe(none);
		expect(
			takesSaid(diskOf("/wharf/wharf.git/objects", "/wharf/trees")),
			"no root that is a folder",
		).toBe(none);
		expect(takesSaid(diskOf()), "neither mark").toBe(none);
	});
});

describe("a room's word as a leaving side reads it", () => {
	it("reads what the room's own pi-carry printed", () => {
		expect(roomTreesSaid(takesSaid(ROOM))).toBe("made");
		expect(roomTreesSaid(takesSaid(diskOf()))).toBe("not made");
	});

	it("reads the newer key alone, the older alone, and the two where they agree", () => {
		const said = (line: object) => roomTreesSaid(JSON.stringify(line));

		expect(said({ takes: 1, sharedTrees: true }), "newer").toBe("made");
		expect(said({ takes: 1, sharedTrees: false }), "newer, none").toBe(
			"not made",
		);
		expect(said({ takes: 1, roomTrees: true }), "older").toBe("made");
		expect(
			said({ takes: 1, roomTrees: false, sharedTrees: false }),
			"both, none",
		).toBe("not made");
	});

	// A line that says yes under one key and no under the other, or
	// one of whose keys is no boolean, is vouched for by neither.
	it.each([
		["a yes under the older key and a no under the newer", true, false],
		["a no under the older key and a yes under the newer", false, true],
		["a newer key that is no boolean beside a yes", true, "true"],
		["a newer key that is null beside a yes", true, null],
		["an older key that is no boolean beside a yes", "true", true],
		["an older key that is null beside a no", null, false],
	])("reads %s as a word it can't read", (_, roomTrees, sharedTrees) => {
		expect(
			roomTreesSaid(JSON.stringify({ takes: 1, roomTrees, sharedTrees })),
		).toBe("unread");
	});

	it("passes over what else the line holds", () => {
		expect(
			roomTreesSaid('{"takes":1,"harness":"0.1.0-abc","roomTrees":true}'),
		).toBe("made");
	});

	it("reads a room that declared nothing, or an empty line, as having said nothing", () => {
		expect(roomTreesSaid(UNSAID)).toBe("unsaid");
		expect(roomTreesSaid(""), "an empty line").toBe("unsaid");
		expect(roomTreesSaid(" \n"), "a blank one").toBe("unsaid");
	});

	// A word copied out of a file comes with the file's line end, and
	// the line itself is read past one, so the word is too.
	it("reads the word for a room that declared nothing past the space around it", () => {
		expect(roomTreesSaid(`${UNSAID}\n`), "with a line's end").toBe("unsaid");
		expect(roomTreesSaid(` ${UNSAID} `), "with spaces").toBe("unsaid");
		expect(
			roomTreesSaid('{"takes":1,"roomTrees":true}\n'),
			"a line with its end",
		).toBe("made");
	});

	// The node asked and the room answered: an answer that can't be
	// vouched for is no word that its arrival makes such a tree, and is
	// told apart from a room that declared none, since what mends it
	// lies with whoever wrote the word, not with the room's declaration.
	it.each([
		["no JSON", "roomTrees"],
		["a list", '[{"takes":1,"roomTrees":true}]'],
		["null", "null"],
		["a bare yes", "true"],
		["the word for none, written out twice", '"unsaid"'],
		["a word of another shape", '{"takes":2,"roomTrees":true}'],
		["no word of what it takes", '{"roomTrees":true}'],
		["a yes that is no boolean", '{"takes":1,"roomTrees":"true"}'],
		["nothing said of such trees", '{"takes":1}'],
		["the word an order keeps for one it couldn't keep", UNREAD],
		[
			"a line far longer than any pi-carry prints",
			`{"takes":1,"roomTrees":true,"more":"${"x".repeat(400)}"}`,
		],
	])("reads %s as a word it can't read", (_, said) => {
		expect(roomTreesSaid(said)).toBe("unread");
	});

	/** A line saying yes, padded to `length` characters. */
	const yesOf = (length: number) => {
		const bare = '{"takes":1,"roomTrees":true,"more":""}';
		return bare.replace('""', `"${"x".repeat(length - bare.length)}"`);
	};

	it("reads a line of 400 characters, the longest it takes, and none of 401", () => {
		expect(yesOf(400)).toHaveLength(400);
		expect(roomTreesSaid(yesOf(400)), "at the limit").toBe("made");
		expect(roomTreesSaid(yesOf(401)), "past it").toBe("unread");
	});
});

describe("a room's word as an order keeps it", () => {
	it("keeps a line as it came, up to 400 characters, and an empty one", () => {
		expect(takesKept("x".repeat(400))).toBe("x".repeat(400));
		expect(takesKept(""), "never a node that wrote none").toBe("");
		expect(takesKept(UNSAID)).toBe(UNSAID);
	});

	it.each([
		["a longer line", "x".repeat(401)],
		["an object", { takes: 1, roomTrees: true }],
		["a yes", true],
		["null", null],
	])("keeps %s as a word it couldn't read", (_, takes) => {
		expect(takesKept(takes)).toBe(UNREAD);
	});
});
