/**
 * A session asks its node whose ask its start was, and takes only a
 * start the node says the person asked, whole.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	cellAloneStarted,
	cellStartedIn,
	cellStartedOwn,
	cellStartedWholeIn,
	personAskedIn,
	personAskedStart,
	startUnattended,
	unattendedIn,
} from "../../../lib/mesh/started-own.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";

const HASH = "a".repeat(64);
const AT = 1_796_763_809_000;

/** What a node answers of a start the person asked at home. */
const started = (asked?: unknown) => ({
	Ok: {
		StartedOwn: {
			held: "hold-7",
			by: "unknown",
			at: AT + 40,
			relayed_from: "home",
			...(asked === undefined ? {} : { asked }),
		},
	},
});

const persons = { by: "person", at: AT, words: HASH, from: "home" };

/**
 * What a node answers of a start still going: its line is kept only
 * once the start is done, so it says the hold and nothing of when.
 */
const going = { Ok: { StartedOwn: { held: "hold-7", by: "unknown" } } };

describe("whose ask a start was, as a node's answer says", () => {
	it("is the person's where the node says so, with when, what and which machine", () => {
		expect(personAskedIn(started(persons))).toEqual({
			at: AT,
			words: HASH,
			from: "home",
		});
	});

	it.each([
		["the node says nobody asked", undefined],
		["a cell asked", { ...persons, by: { cell: "AAAAAA" } }],
		["the node can't name who", { ...persons, by: "unknown" }],
		["no machine said so", { by: "person", at: AT, words: HASH }],
		["the machine has no name", { ...persons, from: "" }],
		["the machine's name holds a space", { ...persons, from: "home now" }],
		[
			"the machine's name holds a line feed",
			{ ...persons, from: "home\nPost" },
		],
		["the machine's name holds a quote", { ...persons, from: 'home"' }],
		["the machine's name opens with a dash", { ...persons, from: "-home" }],
		["the machine's name opens with a dot", { ...persons, from: ".home" }],
		["the machine's name runs past 64", { ...persons, from: "h".repeat(65) }],
		["the hash is no hash", { ...persons, words: "review it" }],
		["the hash is in capitals", { ...persons, words: "A".repeat(64) }],
		["no second is said", { by: "person", words: HASH, from: "home" }],
		["the second is no number", { ...persons, at: "now" }],
		["the second is none a clock reads", { ...persons, at: -1 }],
		["the ask is a list", [persons]],
	])("is nobody's where %s", (_what, asked) => {
		expect(personAskedIn(started(asked))).toBeUndefined();
	});

	it.each([
		["a refusal", { Err: "not an ask of the worker socket: unknown" }],
		["another answer", { Ok: { Named: { held: "hold-7" } } }],
		["an ask handed beside the answer", { Ok: {}, asked: persons }],
		["no answer at all", undefined],
		["words", "person"],
	])("is nobody's in %s", (_what, answer) => {
		expect(personAskedIn(answer)).toBeUndefined();
	});
});

/** What a node answers of a start it counted itself: no machine relayed it. */
const counted = (asked: unknown) => ({
	Ok: { StartedOwn: { held: "hold-7", by: "unknown", at: AT + 40, asked } },
});

describe("a start the person asked from a surface a node proved", () => {
	const own = { by: "person", at: AT, words: HASH, surface: "launcher" };

	it("is theirs with no machine said, as this machine's own node's word", () => {
		expect(personAskedIn(counted(own))).toEqual({
			at: AT,
			words: HASH,
			from: "this machine",
			surface: "launcher",
		});
	});

	// A portal's ask for new work goes through the same daemon as the
	// launcher's, which says which program asked and where it was put,
	// and of neither that the words were the person's.
	it("is theirs from a portal as from the launcher, counted here or relayed", () => {
		const typed = { ...own, surface: "portal" };

		expect(personAskedIn(counted(typed))).toEqual({
			at: AT,
			words: HASH,
			from: "this machine",
			surface: "portal",
		});
		expect(personAskedIn(started({ ...typed, from: "home" }))).toEqual({
			at: AT,
			words: HASH,
			from: "home",
			surface: "portal",
		});
	});

	// `mycelium sprout` says its own word where the person asks it
	// and no session does, typed or run by a unit of theirs, and a
	// node proves it of any process of theirs. A node from before the
	// word said no surface of such a start, which a machine it was
	// relayed to read as theirs; one that says the word must not cost
	// the start its person.
	it("is theirs from the sprout command where a machine relayed it", () => {
		const typed = { ...own, surface: "command" };

		expect(personAskedIn(started({ ...typed, from: "home" }))).toEqual({
			at: AT,
			words: HASH,
			from: "home",
			surface: "command",
		});
	});

	it("is nobody's from the command where a machine relayed it and its ask names none", () => {
		const typed = { ...own, surface: "command" };

		expect(personAskedIn(started(typed))).toBeUndefined();
	});

	// A node proves the command's word of any process it judges the
	// person's, where it proves a launcher's of one declared program.
	// A process that shed a session's marks is judged so and says the
	// word as easily, so the word makes no start theirs that named no
	// surface before it: one this machine's own node counted stays
	// nobody's, as it was.
	it("is nobody's from the command where this machine's own node counted it", () => {
		const typed = { ...own, surface: "command" };

		expect(personAskedIn(counted(typed))).toBeUndefined();
	});

	it("is nobody's from a portal where a machine relayed it and its ask names none", () => {
		const typed = { ...own, surface: "portal" };

		expect(personAskedIn(started(typed))).toBeUndefined();
	});

	it("keeps the surface beside the machine that relayed it", () => {
		expect(personAskedIn(started({ ...own, from: "home" }))).toEqual({
			at: AT,
			words: HASH,
			from: "home",
			surface: "launcher",
		});
	});

	it("is nobody's where a machine relayed the start and its ask names none", () => {
		expect(personAskedIn(started(own))).toBeUndefined();
	});

	// A surface is read by name: one this reader doesn't know is no
	// program the person is known to drive by hand, whatever its shape.
	it.each([
		["is a word of another program", "terminal"],
		["is a word no program of theirs bears", "cron"],
		["opens with a capital", "Launcher"],
		["is a known word with more after it", "portal "],
		["is a known word with a blank before it", " portal"],
		["is a known word with letters before it", "xportal"],
		["is a known word made longer", "portals"],
		["is a portal's with a capital", "Portal"],
		["is the command's made longer", "commands"],
		["is the command's with a capital", "Command"],
		["holds a digit", "launcher2"],
		["holds a line feed", "launcher\nPost"],
		["is empty", ""],
		["is no word", true],
		["is a list", ["launcher"]],
		["is said as null", null],
	])(
		"is nobody's where the surface %s, with a machine beside it or none",
		(_what, surface) => {
			expect(personAskedIn(counted({ ...own, surface }))).toBeUndefined();
			expect(
				personAskedIn(started({ ...own, from: "home", surface })),
				"beside a machine that relayed it",
			).toBeUndefined();
		},
	);

	it.each([
		["holds a space", "home now"],
		["holds a line feed", "home\nPost"],
		["is empty", ""],
		["is a number", 42],
		["is said as null", null],
	])("is nobody's where the machine beside a surface %s", (_what, from) => {
		expect(personAskedIn(started({ ...own, from }))).toBeUndefined();
	});

	it.each([
		["no words were asked with", { by: "person", at: AT, surface: "launcher" }],
		["a cell asked from it", { ...own, by: { cell: "AAAAAA" } }],
		["the node can't name who", { ...own, by: "unknown" }],
	])("is nobody's where %s", (_what, asked) => {
		expect(personAskedIn(counted(asked))).toBeUndefined();
	});
});

// A cell's own word that the person typed a line there once made the
// start it asked theirs, and the session started on it handed that on
// to every start it made in turn.
describe("a start a cell asked for a line it says the person typed", () => {
	const typed = {
		line: "b".repeat(64),
		at: AT - 5_000,
		changes: ["acme/world#281"],
	};
	const of = { address: "CELL42", at: AT, words: HASH, joined: 1 };
	/** What a node answers of such a start, with `more` over it. */
	const answers = (more: object = {}) => ({
		Ok: {
			StartedOwn: {
				held: "hold-7",
				by: "unknown",
				at: AT + 40,
				typed,
				asked_of: of,
				...more,
			},
		},
	});

	it("is nobody's ask, whoever was joined to the cell", () => {
		expect(personAskedIn(answers())).toBeUndefined();
	});

	it("is the person's where the node itself says they asked", () => {
		expect(personAskedIn(answers({ asked: persons }))).toEqual({
			at: AT,
			words: HASH,
			from: "home",
		});
	});
});

describe("asking a node whose ask this session's start was", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");

	it("asks on a connection of its own and reads the person's ask", async () => {
		const heard = await node(() => [JSON.stringify(started(persons))]);

		const asked = await personAskedStart(socket());

		expect(asked).toEqual({ at: AT, words: HASH, from: "home" });
		expect(heard.connections.map((on) => on.said)).toEqual([
			[{ StartedOwn: {} }],
		]);
	});

	// A session that asks as it boots, before its node has kept the
	// start's line, would otherwise take the person's ask as nobody's.
	it("asks again of a start still going, and reads the person's ask once it is kept", async () => {
		let asks = 0;
		const heard = await node(() => {
			asks += 1;
			return [JSON.stringify(asks < 3 ? going : started(persons))];
		});

		const asked = await personAskedStart(socket(), 2_000, 20);

		expect(asked).toEqual({ at: AT, words: HASH, from: "home" });
		expect(heard.connections.length).toBe(3);
	});

	it("reads none of a start its node says has no person, whoever asked it", async () => {
		await node(() => [JSON.stringify(alone(true, persons))]);

		expect(await personAskedStart(socket())).toBeUndefined();
	});

	it("reads none of a start still going when its time is up", async () => {
		const heard = await node(() => [JSON.stringify(going)]);

		expect(await personAskedStart(socket(), 150, 20)).toBeUndefined();
		expect(heard.connections.length).toBeGreaterThan(1);
	});

	// A hold its node keeps no line of answers so for good, and a
	// session there should not wait as long as a slow node is given.
	it("stops asking of a start that never settles well before a slow node's time is up", async () => {
		await node(() => [JSON.stringify(going)]);
		const began = performance.now();

		expect(await personAskedStart(socket(), 5_000, 20, 200)).toBeUndefined();
		expect(performance.now() - began).toBeLessThan(2_000);
	});

	// Who asked is the line a node keeps once a start is done, so an
	// answer that says it is of no start still going, whatever else it
	// leaves out.
	it("asks once of an answer that says who asked and nothing of when the start was done", async () => {
		const heard = await node(() => [
			JSON.stringify({ Ok: { StartedOwn: { asked: persons } } }),
		]);

		const asked = await personAskedStart(socket(), 2_000, 20, 200);

		expect(asked).toEqual({ at: AT, words: HASH, from: "home" });
		expect(heard.connections.length).toBe(1);
	});

	it("asks once of a start that is kept and nobody the person asked", async () => {
		const heard = await node(() => [JSON.stringify(started())]);

		expect(await personAskedStart(socket(), 2_000, 20)).toBeUndefined();
		expect(heard.connections.length).toBe(1);
	});

	it("reads none from a node from before it said who asked", async () => {
		await node(() => ['{"Err":"not an ask of the worker socket: unknown"}']);

		expect(await personAskedStart(socket())).toBeUndefined();
	});

	it("reads none where nothing listens", async () => {
		expect(await personAskedStart(socket())).toBeUndefined();
	});

	it("reads none from a node that doesn't answer in time", async () => {
		await node(() => []);

		expect(await personAskedStart(socket(), 100)).toBeUndefined();
	});
});

/** What a node answers of a kept start it vouches has no person. */
const alone = (unattended: unknown, asked?: unknown) => ({
	Ok: {
		StartedOwn: {
			held: "hold-7",
			by: "unknown",
			at: AT + 40,
			...(unattended === undefined ? {} : { unattended }),
			...(asked === undefined ? {} : { asked }),
		},
	},
});

describe("whether a start has no person, as a node's answer says", () => {
	it("has none where the node says so, in a word of its own", () => {
		expect(unattendedIn(alone(true)), "the node's word").toBe(true);
	});

	it("has none beside a person's ask, which says who asked and no more", () => {
		expect(unattendedIn(alone(true, persons)), "both said").toBe(true);
	});

	it.each([
		["the node leaves it out", alone(undefined)],
		["the node says false", alone(false)],
		["the word is a string", alone("true")],
		["the word is a number", alone(1)],
		[
			"it is said inside who asked",
			alone(undefined, { ...persons, unattended: true }),
		],
		["the node refuses the ask", { Err: "not an ask of the worker socket" }],
		["the answer is no record", "unattended"],
		[
			"it is said beside the answer",
			{ unattended: true, Ok: { StartedOwn: {} } },
		],
	])("has a person where %s", (_why, answer) => {
		expect(unattendedIn(answer), "a start like any other").toBe(false);
	});
});

describe("asking a node whether this session's start has no person", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");

	it("asks the start's own ask and reads the node's word", async () => {
		const heard = await node(() => [JSON.stringify(alone(true))]);

		expect(await startUnattended(socket()), "the node's word").toBe(true);
		expect(heard.connections.map((on) => on.said)).toEqual([
			[{ StartedOwn: {} }],
		]);
	});

	it("asks again of a start still going, and reads the word once it is kept", async () => {
		let asks = 0;
		const heard = await node(() => {
			asks += 1;
			return [JSON.stringify(asks < 3 ? going : alone(true))];
		});

		expect(await startUnattended(socket(), 2_000, 20), "once kept").toBe(true);
		expect(heard.connections.length).toBe(3);
	});

	it("asks once of a start still going that says the word already", async () => {
		const heard = await node(() => [
			JSON.stringify({
				Ok: { StartedOwn: { held: "hold-7", by: "unknown", unattended: true } },
			}),
		]);

		expect(await startUnattended(socket(), 2_000, 20), "said early").toBe(true);
		expect(heard.connections.length).toBe(1);
	});

	it.each([
		[
			"a kept start that doesn't say so",
			() => [JSON.stringify(alone(undefined))],
		],
		["a node from before it said this", () => ['{"Err":"unknown"}']],
	])("has a person by %s", async (_why, answer) => {
		await node(answer);

		expect(await startUnattended(socket(), 150, 20), "attended").toBe(false);
	});

	// No answer is not a start with a person: the asker may ask again.
	it("says nothing where nothing listens", async () => {
		expect(await startUnattended(socket()), "unasked").toBeUndefined();
	});

	it.each([
		["doesn't answer in time", () => []],
		["answers what doesn't read", () => ["unattended: true"]],
	])("says nothing where the node %s", async (_why, answer) => {
		await node(answer);

		expect(await startUnattended(socket(), 150, 20), "unasked").toBeUndefined();
	});

	it("waits on a silent node no longer than a start still going is asked of", async () => {
		await node(() => []);
		const began = performance.now();

		expect(await startUnattended(socket()), "unasked").toBeUndefined();
		expect(performance.now() - began).toBeLessThan(4_500);
	}, 8_000);

	it("has a person by a start that never settles, well before a slow node's time", async () => {
		await node(() => [JSON.stringify(going)]);
		const began = performance.now();

		expect(await startUnattended(socket(), 5_000, 20, 200), "attended").toBe(
			false,
		);
		expect(performance.now() - began).toBeLessThan(2_000);
	});
});

/** What a node answers of a kept start that its book counted toward `by`. */
const countedToward = (by: unknown) => ({
	Ok: { StartedOwn: { held: "hold-7", by, at: AT + 40 } },
});

// A lane a cell sprouts from a cloud machine is told its asker in
// words alone, and the quest it made named no cell it split from: on
// 16 December none of the four quests one cell started that morning
// did. The node's book says which cell each start was counted toward.
describe("the cell a start was counted toward, as a node's answer says", () => {
	it("is the cell the node names, by its address", () => {
		expect(cellStartedIn(countedToward({ cell: "CELL42" }))).toBe("CELL42");
	});

	it("is that cell whether or not anybody attends the start", () => {
		const alone = {
			Ok: {
				StartedOwn: {
					held: "hold-7",
					by: { cell: "CELL42" },
					unattended: true,
				},
			},
		};

		expect(cellStartedIn(alone)).toBe("CELL42");
	});

	it.each([
		["the node can name nobody", "unknown"],
		["the node says the person", "person"],
		["the cell's address holds a space", { cell: "CELL 42" }],
		["the cell's address holds a line feed", { cell: "CELL42\nsplit-from: X" }],
		["the cell's address runs past 32", { cell: "C".repeat(33) }],
		["the cell's address is empty", { cell: "" }],
		["the cell is no word", { cell: 42 }],
		["the cell is a list", { cell: ["CELL42"] }],
		["who asked is a list", [{ cell: "CELL42" }]],
		["who asked is left out", undefined],
	])("is no cell where %s", (_what, by) => {
		expect(cellStartedIn(countedToward(by))).toBeUndefined();
	});

	it.each([
		["a refusal", { Err: "not an ask of the worker socket: unknown" }],
		["another answer", { Ok: { Named: { held: "hold-7" } } }],
		["a cell named beside the answer", { Ok: {}, by: { cell: "CELL42" } }],
		["no answer at all", undefined],
		["words", "CELL42"],
	])("is no cell in %s", (_what, answer) => {
		expect(cellStartedIn(answer)).toBeUndefined();
	});
});

// The count of cells a cell started with nobody's word reads when
// the node counted each start, and whether a person's word stands
// anywhere beside it: a start in doubt is not one of them.
describe("a start a cell asked, as a node's answer says it whole", () => {
	/** A kept start counted toward CELL42, with `more` said of it. */
	const whole = (more: object = {}) => ({
		Ok: {
			StartedOwn: {
				held: "hold-7",
				by: { cell: "CELL42" },
				at: AT + 40,
				asked_of: { address: "CELL42", at: AT + 40, words: HASH, joined: 0 },
				...more,
			},
		},
	});

	it("names the cell, when its node counted it, and that nobody's word stands beside the cell's", () => {
		expect(cellStartedWholeIn(whole())).toEqual({
			cell: "CELL42",
			at: AT + 40,
			unasked: true,
		});
	});

	it.each([
		["the node says the person asked it", { asked: persons }],
		[
			"the node says the person asked it, in a shape whose ask is nobody's",
			{ asked: { by: "person" } },
		],
		["the asking session said the person is behind it", { behind: true }],
		["it is said behind in a word that is no yes", { behind: "yes" }],
		[
			"the cell said the person typed a line",
			{ typed: { line: "b".repeat(64), at: AT - 5_000 } },
		],
	])("says a person's word stands where %s", (_why, more) => {
		expect(cellStartedWholeIn(whole(more))).toMatchObject({
			cell: "CELL42",
			unasked: false,
		});
	});

	it.each([
		["a cell asked it", { asked: { ...persons, by: { cell: "AAAAAA" } } }],
		["it is said not to be behind", { behind: false }],
		["nobody attends it", { unattended: true }],
	])("says nobody's word but the cell's where %s", (_why, more) => {
		expect(cellStartedWholeIn(whole(more))).toMatchObject({ unasked: true });
	});

	it.each([
		["says none", { at: undefined }],
		["says a word", { at: "now" }],
		["says one before any clock", { at: 0 }],
		["says one no date holds", { at: 9e15 }],
		["says one that is no number", { at: Number.NaN }],
	])("names the cell and no time where the node %s", (_why, more) => {
		const said = cellStartedWholeIn(whole(more));

		expect(said).toEqual({ cell: "CELL42", unasked: true });
	});

	/** An ask a cell made on osprey, as the node that took its start says it. */
	const over = { by: { cell: "CELL77" }, at: AT, words: HASH, from: "osprey" };

	/** A start taken over a relay from osprey and counted toward nobody. */
	const relayed = (asked: unknown = over, more: object = {}) =>
		whole({ by: "unknown", asked, relayed_from: "osprey", ...more });

	// A start asked on another machine is counted toward nobody where
	// it was taken: its cell and its time are the relayed ask's.
	it("names the cell a relayed ask names, and when the node that counted it did", () => {
		expect(cellStartedWholeIn(relayed())).toEqual({
			cell: "CELL77",
			at: AT,
			unasked: true,
		});
	});

	it("names the cell the start was counted toward before one a relayed ask names", () => {
		const both = whole({ asked: over, relayed_from: "osprey" });

		expect(cellStartedWholeIn(both)).toEqual({
			cell: "CELL42",
			at: AT + 40,
			unasked: true,
		});
	});

	it("says a person's word stands beside a relayed cell's where its session said they are behind it", () => {
		expect(cellStartedWholeIn(relayed(over, { behind: true }))).toEqual({
			cell: "CELL77",
			at: AT,
			unasked: false,
		});
	});

	it("names a relayed cell and no time where its ask says none a date holds", () => {
		const said = cellStartedWholeIn(relayed({ ...over, at: "now" }));

		expect(said).toEqual({ cell: "CELL77", unasked: true });
	});

	it.each([
		[
			"no machine relayed the start",
			relayed(over, { relayed_from: undefined }),
		],
		["another machine relayed it", relayed(over, { relayed_from: "tern" })],
		["the ask names no machine", relayed({ ...over, from: undefined })],
		[
			"the ask names the cell by what no session answers to",
			relayed({ ...over, by: { cell: "ABC" } }),
		],
		[
			"the ask names the cell by the person's own name",
			relayed({ ...over, by: { cell: "person" } }),
		],
		["the person asked over the relay", relayed({ ...over, by: "person" })],
	])(
		"is no start of a cell's where it was counted toward nobody and %s",
		(_why, answer) => {
			expect(cellStartedWholeIn(answer)).toBeUndefined();
		},
	);

	it.each([
		["the node can name nobody", countedToward("unknown")],
		["the node says the person", countedToward("person")],
		["the node refuses the ask", { Err: "not an ask of the worker socket" }],
		["there is no answer at all", undefined],
	])("is no start of a cell's where %s", (_why, answer) => {
		expect(cellStartedWholeIn(answer)).toBeUndefined();
	});
});

describe("asking a node which cell this session's start was counted toward", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");

	it("asks the start's own ask and reads the cell, with when it was counted", async () => {
		const heard = await node(() => [
			JSON.stringify(countedToward({ cell: "CELL42" })),
		]);

		expect(await cellStartedOwn(socket())).toEqual({
			cell: "CELL42",
			at: AT + 40,
			unasked: true,
		});
		expect(heard.connections.map((on) => on.said)).toEqual([
			[{ StartedOwn: {} }],
		]);
	});

	it("asks again of a start still going, and reads the cell once its line is kept", async () => {
		let asks = 0;
		const heard = await node(() => {
			asks += 1;
			return [
				JSON.stringify(asks < 3 ? going : countedToward({ cell: "CELL42" })),
			];
		});

		expect((await cellStartedOwn(socket(), 2_000, 20))?.cell).toBe("CELL42");
		expect(heard.connections.length).toBe(3);
	});

	it.each([
		[
			"a start the node counted toward nobody",
			() => [JSON.stringify(started())],
		],
		["a node from before it said this", () => ['{"Err":"unknown"}']],
		["a node that doesn't answer in time", () => []],
		["a node that answers what doesn't read", () => ["by: CELL42"]],
	])("reads no cell from %s", async (_why, answer) => {
		await node(answer);

		expect(await cellStartedOwn(socket(), 150, 20)).toBeUndefined();
	});

	it("reads no cell where nothing listens", async () => {
		expect(await cellStartedOwn(socket())).toBeUndefined();
	});

	// A quest's making waits on this, so its own times are pinned: a
	// node that never answers holds a create no longer than a start
	// still going is given, and not the ten seconds a person's ask is.
	it("waits on a silent node no longer than a start still going is asked of", async () => {
		await node(() => []);
		const began = performance.now();

		expect(await cellStartedOwn(socket())).toBeUndefined();
		expect(performance.now() - began).toBeLessThan(4_500);
	}, 8_000);

	it("reads no cell of a start that never settles, once its time is up", async () => {
		const heard = await node(() => [JSON.stringify(going)]);
		const began = performance.now();

		expect(await cellStartedOwn(socket(), 5_000, 20, 200)).toBeUndefined();
		expect(performance.now() - began).toBeLessThan(2_000);
		expect(heard.connections.length, "asked again").toBeGreaterThan(1);
	});
});

// A quit closes the empty hypha a sprout's start made only where a
// cell asked the start and nobody is behind it: a start the person
// may be behind is one whose closing they would notice.
describe("asking a node which cell asked this session's start, with no person behind it", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");
	const of = { address: "CELL42", at: AT, words: HASH, joined: 0 };
	/** What a node answers of a kept start a cell asked, with `more` over it. */
	const cells = (more: object = {}) => ({
		Ok: {
			StartedOwn: {
				held: "hold-7",
				by: { cell: "CELL42" },
				at: AT + 40,
				asked_of: of,
				...more,
			},
		},
	});

	it("reads the cell where the node names nobody behind the start", async () => {
		await node(() => [JSON.stringify(cells())]);

		expect(await cellAloneStarted(socket())).toBe("CELL42");
	});

	it("reads the cell where the node says the start has no person, whoever it says asked", async () => {
		await node(() => [
			JSON.stringify(cells({ unattended: true, behind: true, asked: persons })),
		]);

		expect(await cellAloneStarted(socket())).toBe("CELL42");
	});

	it.each([
		[
			"the person asked the start",
			() => [JSON.stringify(cells({ asked: persons }))],
		],
		[
			"the asking cell said the person was behind it",
			() => [JSON.stringify(cells({ behind: true }))],
		],
		[
			"the node counted the start toward nobody",
			() => [JSON.stringify(started())],
		],
		[
			"the start is still going when its time is up",
			() => [JSON.stringify(going)],
		],
		["the node doesn't answer in time", () => []],
		["the node answers what doesn't read", () => ["by: CELL42"]],
	])("reads no cell where %s", async (_why, answer) => {
		await node(answer);

		expect(await cellAloneStarted(socket(), 150, 20, 100)).toBeUndefined();
	});

	it("reads no cell where nothing listens", async () => {
		expect(await cellAloneStarted(socket())).toBeUndefined();
	});
});
