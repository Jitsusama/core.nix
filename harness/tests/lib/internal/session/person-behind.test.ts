/**
 * Whether a person is behind a session: by a line of theirs in its
 * log, or by its node's word that they asked its start.
 */

import { createHash } from "node:crypto";
import { afterEach, describe, expect, it, vi } from "vitest";
import { type Host, installHost } from "../../../../lib/core/session/host.ts";
import {
	releaseSession,
	withSession,
} from "../../../../lib/core/session/index.ts";
import {
	automatedText,
	startsOwn,
} from "../../../../lib/internal/automated.ts";
import {
	noteFirstPrompt,
	noteOpenedTheirs,
} from "../../../../lib/internal/session/first-prompt-slot.ts";
import {
	forgetNoPerson,
	learnNoPerson,
} from "../../../../lib/internal/session/no-person.ts";
import {
	personBehind,
	personLastSpoke,
	personSpeaksNow,
	personSpokeAfter,
	personSpokeIn,
	personsNewestLine,
	personWroteIn,
	spokeCarry,
	startAskedOf,
	startAskedSaid,
	startHandedFor,
} from "../../../../lib/internal/session/person-behind.ts";
import {
	behindCarry,
	startBehindFor,
} from "../../../../lib/internal/session/start-behind.ts";
import type {
	BehindSaid,
	PersonAsked,
} from "../../../../lib/mesh/started-own.ts";
import { RESUMED_TEXT } from "../../../../lib/mesh/steer.ts";

/** A log entry holding `text` as a user's. */
const said = (text: string) => ({
	type: "message",
	timestamp: "2026-12-14T04:19:46.000Z",
	message: { role: "user", content: text },
});

/** A log entry keeping what a command line handed the session. */
const handed = (first?: string) => ({
	type: "custom",
	customType: "session-start-handed",
	data: { ...(first === undefined ? {} : { first }), files: false, later: [] },
});

/** A log entry keeping the first words a pi host's open handed the session. */
const handedByOpen = (first: string) => ({
	type: "custom",
	customType: "session-start-handed",
	data: { first, files: false, later: [], open: true },
});

/** The record a rolled log opens with, carrying `carried` across. */
const rolled = (carried: Record<string, unknown>) => ({
	type: "custom",
	customType: "session-rollover",
	data: { parentSession: "/logs/old.jsonl", parentLeaf: "leaf-1", carried },
});

/** A pi host's own launch line, as its command line holds it. */
const LAUNCH = '{"packageDir":"/opt/pi","stateDir":"/state"}';

/** Run `read` as a pi host's process, its command line holding {@link LAUNCH}. */
const inHost = (read: () => void): void => {
	const uninstall = installHost({
		kind: "pi-durable",
		key: "work-background",
		owner: { pid: process.pid, startedAt: 1 },
	} as unknown as Host);
	const argv = process.argv;
	process.argv = [...argv.slice(0, 2), LAUNCH];
	try {
		read();
	} finally {
		process.argv = argv;
		uninstall();
	}
};

/** A session of its own, so no case reads what another kept. */
let sessions = 0;
const session = () => {
	sessions += 1;
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	return { sessionManager: { getSessionId: () => `session-${sessions}` } };
};

const NODE = { MYCELIUM_WORKER_SOCKET: "/run/node/worker.sock" };
const ASKED: PersonAsked = { at: 1, words: "c".repeat(64), from: "home" };
/** A node's word that the person asked the start. */
const THEIRS: BehindSaid = { who: ASKED };

afterEach(() => vi.unstubAllEnvs());

describe("a line of the person's in a session's log", () => {
	it("is one a user's entry holds under no header of the harness", () => {
		const turn = automatedText("background work is reporting", "Done.");

		expect(
			[[said("keep on approving it")], [said(turn)], []].map((log) =>
				personSpokeIn(log, []),
			),
		).toEqual([true, false, false]);
	});

	// A resume laid in a session's inbox with no words has the session
	// send itself this sentence as a user's line. Any process of the
	// account can lay one, so it is no line of the person's.
	it("is none the harness wrote for a resume with no words", () => {
		expect(
			[
				[said(RESUMED_TEXT)],
				[said(RESUMED_TEXT), said("carry on with the review")],
			].map((log) => personSpokeIn(log, [])),
		).toEqual([false, true]);
		expect(personsNewestLine([said("go on"), said(RESUMED_TEXT)], [])).toBe(
			"go on",
		);
		expect(
			personSpokeAfter([said("go on"), said(RESUMED_TEXT)], 1, []),
			"a resume after their line read as a line of theirs since",
		).toBe(false);
	});

	it("is none that pi's command line handed it", () => {
		const words = "review the pool change";

		expect(
			[[said(words)], [said(words), said("and the build")]].map((log) =>
				personSpokeIn(log, [words]),
			),
		).toEqual([false, true]);
	});

	// A room that lays a harness starts its seat again by its log
	// alone, and the words that began it stand there as a user's.
	it("is none a start handed it, read by a pi started again without those words", () => {
		const words = "review the pool change";
		const again = ["--session", "seat-1"];

		expect(
			[
				[handed(words), said(words)],
				[handed(words), said(words), said("and the build")],
				[said(words)],
			].map((log) => personSpokeIn(log, again)),
		).toEqual([false, true, true]);
	});

	// A log rolled before a roll said its own word carries the mesh's
	// alone, which is read in its place.
	it("is the rolled log's by that roll's own word, and by the mesh's only where it said none", () => {
		const driven = { mesh: { driven: true } };

		expect(
			[
				[rolled({ "person-spoke": true })],
				[rolled({ "person-spoke": false, ...driven })],
				[rolled({})],
				[rolled(driven)],
			].map((log) => personSpokeIn(log, [])),
		).toEqual([true, false, false, true]);
	});
});

// The mesh's mark of when the person spoke reads the log as the gate
// on posting in their name does, so the two never say otherwise.
describe("when the person last spoke in a session's log", () => {
	const at = (text: string, timestamp: unknown) => ({
		...said(text),
		timestamp,
	});
	const TYPED = "2026-12-15T05:48:54.000Z";

	it("is the date of their newest line, and no time where that line bears none it can read", () => {
		const turn = automatedText("background work is reporting", "Done.");

		expect(
			personLastSpoke(
				[
					at("first", "2026-12-15T05:00:00.000Z"),
					at("second", TYPED),
					at(turn, "2026-12-15T06:00:00.000Z"),
				],
				[],
				false,
			),
		).toEqual({ at: Date.parse(TYPED) });
		expect(personLastSpoke([at("odd", "noon")], [], false)).toEqual({});
	});

	// P2VUG0, 15 December: a cell's sprout handed a plain pi its first
	// words on the command line, and the mesh said the person spoke then.
	it("is never a line a start handed it, by this command line or one its log kept", () => {
		const words = "The cell VTE40Q sprouted this session from its words";
		const log = [handed(words), at(words, "2026-12-15T05:17:32.000Z")];

		expect(
			[
				personLastSpoke(log, [words], false),
				personLastSpoke(log, [], false),
				personLastSpoke([...log, at("go on", TYPED)], [], false),
			],
			"this start's, an earlier start's, and a line typed after",
		).toEqual([undefined, undefined, { at: Date.parse(TYPED) }]);
	});

	it("leaves out the first line of a log that keeps no start, where a node can be asked", () => {
		const log = [at("mend the harbour", TYPED)];

		expect([
			personLastSpoke(log, [], true),
			personLastSpoke(log, [], false),
		]).toEqual([undefined, { at: Date.parse(TYPED) }]);
	});
});

describe("a line pi reads now", () => {
	it("is the person's where no header opens it and this command line handed it none", () => {
		const words = "review the pool change";
		const turn = automatedText("background work is reporting", "Done.");

		expect(
			[
				personSpeaksNow("and the build", [words]),
				personSpeaksNow(words, [words]),
				personSpeaksNow(words, []),
				personSpeaksNow(turn, []),
			],
			"typed, handed, the same words handed by nothing, the harness's",
		).toEqual([true, false, true, false]);
	});

	it("is read in a pi host by its words alone, whatever the host's own command line holds", () => {
		inHost(() => {
			expect(personSpeaksNow(LAUNCH), "a launcher's first words").toBe(true);
		});
	});
});

describe("a log where a node can be asked who asked its start", () => {
	// A lane begun on plain words before starts were kept would read
	// as the person's from its first start under a harness that asks.
	it("has its first line left out where it keeps no start, and a roll's own word alone read", () => {
		const words = "review the pool change";

		expect(
			[
				[said(words)],
				[said(words), said("and the build")],
				[handed(), said(words)],
				[rolled({ mesh: { driven: true } })],
				[rolled({ "person-spoke": true })],
			].map((log) => personSpokeIn(log, [], true)),
		).toEqual([false, true, true, false, true]);
	});
});

describe("what a start writes to its log of what it was handed", () => {
	it("is the words its command line handed it, once", () => {
		const words = "review the pool change";

		expect(startHandedFor([], [words, "then the build"])).toEqual({
			first: words,
			files: false,
			later: ["then the build"],
		});
		expect([
			startHandedFor([handed(words)], [words]),
			startHandedFor([handed(), said("hello")], [words]),
		]).toEqual([undefined, { first: words, files: false, later: [] }]);
	});

	it("is a start that handed nothing in a log that holds no message yet, and nothing in one that does", () => {
		expect([
			startHandedFor([], []),
			startHandedFor([handed()], []),
			startHandedFor([said("hello")], []),
			startHandedFor([said("hello")], ["--session", "seat-1"]),
		]).toEqual([{ files: false, later: [] }, undefined, undefined, undefined]);
	});

	// A pi host's command line is its own launch line. On 14 December
	// each hosted log kept it as a start's first words, which plain pi's
	// log never held, and the host's cases beside plain pi failed on it.
	it("is a start that handed nothing in a pi host, whatever the host's own command line holds", () => {
		inHost(() => {
			expect([startHandedFor([]), startHandedFor([said("hello")])]).toEqual([
				{ files: false, later: [] },
				undefined,
			]);
			expect(
				personSpokeIn([said(LAUNCH)]),
				"a line that reads as the host's launch line is still a line",
			).toBe(true);
		});
	});

	// An approval says the line of theirs it went on, and one they took
	// back is given again once they write: both read a hosted log as the
	// gate does, where the host's own launch line handed nothing.
	it("reads a line like a pi host's launch line as the person's newest, and as written since", () => {
		inHost(() => {
			expect(personsNewestLine([said(LAUNCH)])).toBe(LAUNCH);
			expect(
				personSpokeAfter([said(LAUNCH)], 0),
				"a line written after the log's start",
			).toBe(true);
		});
	});
});

/** A log entry keeping what a session's node said of its start's first text. */
const asked = (data: Record<string, unknown>) => ({
	type: "custom",
	customType: "session-start-asked",
	data,
});

/** The sum a node is asked of `words` by. */
const sumOf = (words: string) =>
	createHash("sha256").update(words, "utf8").digest("hex");

// Until 17 December a pi host read the first words its open handed a
// conversation as the person's, with nobody vouching them: an open
// is any process of the account's to make.
describe("the first words a pi host's open handed a conversation", () => {
	const ID = "opened-0001";
	const WORDS = "review the pool change";
	/** Run `read` as the conversation {@link ID}, opened with `words`. */
	const opened = (words: string | undefined, read: () => void): void =>
		inHost(() => {
			try {
				withSession(ID, () => noteFirstPrompt(words));
				read();
			} finally {
				releaseSession(ID);
			}
		});

	it("are what its start writes to its log as handed, which the host's command line never holds", () => {
		opened(WORDS, () => {
			expect([
				startHandedFor([], undefined, ID),
				startHandedFor([handedByOpen(WORDS), said(WORDS)], undefined, ID),
			]).toEqual([
				{ first: WORDS, files: false, later: [], open: true },
				undefined,
			]);
		});
		opened(undefined, () => {
			expect(
				startHandedFor([], undefined, ID),
				"a conversation opened with none",
			).toEqual({ files: false, later: [] });
		});
	});

	it("are no line of the person's as pi reads them, until its node vouches them", () => {
		opened(WORDS, () => {
			expect(
				[
					personSpeaksNow(WORDS, undefined, ID),
					personSpeaksNow("and the build", undefined, ID),
				],
				"the open's words, and a line said after",
			).toEqual([false, true]);

			noteOpenedTheirs(ID);

			expect(personSpeaksNow(WORDS, undefined, ID), "once vouched").toBe(true);
		});
	});

	it("are left out of what its log says the person wrote, by the start it kept", () => {
		inHost(() => {
			const log = [handedByOpen(WORDS), said(WORDS)];

			expect([
				personSpokeIn(log),
				personLastSpoke(log),
				personSpokeIn([...log, said("and the build")]),
			]).toEqual([false, undefined, true]);
		});
	});

	// What their writing holds back for their word, as a hypha's seal
	// and a session's own end are, stays held: nobody vouched the words,
	// and unsure is theirs to decide. So the two readings of one log
	// differ, each failing shut: no line of theirs where one would let
	// something go in their name, written by them where it holds.
	it("still count as written by the person where their writing holds something back", () => {
		inHost(() => {
			const log = [handedByOpen(WORDS), said(WORDS)];

			expect(
				[personWroteIn(log), spokeCarry(log)],
				"written, and carried across a roll as written and not spoken",
			).toEqual([true, { "person-spoke": false, "person-wrote": true }]);
			expect(
				personWroteIn([handed(WORDS), said(WORDS)]),
				"a command line's words are whoever started pi's, as before",
			).toBe(false);
		});
	});
});

describe("a start's first words its node was asked of", () => {
	const WORDS = "mend the harbour";
	const AT = Date.parse("2026-12-17T09:00:00.000Z");
	const MARK = { surface: "ostiole", at: AT, typed: true };
	const VOUCHED = asked({ sha: sumOf(WORDS), answer: "marked", ...MARK });
	const WROTE = "2026-12-17T09:00:02.000Z";
	const line = { ...said(WORDS), timestamp: WROTE };

	it("keeps in the log what the node said: the sum, which answer, and the mark or a refusal's line", () => {
		const sha = sumOf(WORDS);

		expect([
			startAskedSaid(sha, { kind: "marked", mark: MARK }),
			startAskedSaid(sha, { kind: "unmarked" }),
			startAskedSaid(sha, { kind: "older" }),
			startAskedSaid(sha, { kind: "refused", why: "say  the\nsession" }),
		]).toEqual([
			VOUCHED.data,
			{ sha, answer: "unmarked" },
			{ sha, answer: "older" },
			{ sha, answer: "refused", why: "say the session" },
		]);
		expect(
			[
				startAskedOf([asked({ sha, answer: "unmarked" })], sha),
				startAskedOf([asked({ sha, answer: "unmarked" })], sumOf("other")),
				startAskedOf([], sha),
			],
			"a log that keeps the node's word of a sum is asked of it no more",
		).toEqual([true, false, false]);
	});

	it("are a line of the person's where the node vouched their sum as typed", () => {
		const log = [handed(WORDS), VOUCHED, line];

		expect(personSpokeIn(log, [], false), "a line of theirs").toBe(true);
		expect(personsNewestLine(log, [], false)).toBe(WORDS);
		expect(personLastSpoke(log, [], false), "dated as the line is").toEqual({
			at: Date.parse(WROTE),
		});
	});

	// A start a node makes hands a pi of its own its words in the
	// environment, and the session reads them under its start's header.
	it("date when the person spoke by the node's clock where the log holds them under the start's header", () => {
		const log = [handed(), VOUCHED, said(startsOwn(WORDS))];

		expect(personLastSpoke(log, [], true)).toEqual({ at: AT });
		expect(
			personSpokeIn(log, [], true),
			"no line of theirs: the gate still asks its node of the start",
		).toBe(false);
	});

	it("stay a start's where the node said none, no typing, a refusal, nothing it knows, or another sum", () => {
		const sha = sumOf(WORDS);
		for (const data of [
			{ sha, answer: "unmarked" },
			{ sha, answer: "marked", ...MARK, typed: false },
			{ sha, answer: "refused", why: "say the session" },
			{ sha, answer: "older" },
			{ sha, answer: "unreached" },
			{ sha, answer: "marked", surface: "ostiole", typed: true },
			{ ...VOUCHED.data, sha: sumOf("other words") },
		]) {
			const log = [handed(WORDS), asked(data), line];
			const why = JSON.stringify(data);
			const vouchedAnother = data.sha !== sha;

			expect(personSpokeIn(log, [], false), why).toBe(false);
			expect(personLastSpoke(log, [], false), why).toEqual(
				vouchedAnother ? { at: AT } : undefined,
			);
		}
	});
});

describe("who is behind a session", () => {
	it("is the person by a line of theirs, with no node asked", async () => {
		const ask = vi.fn(async () => THEIRS);

		expect(
			await personBehind(session(), {
				branch: [handed(), said("look at morgan's change")],
				env: NODE,
				args: [],
				ask,
			}),
		).toEqual({ behind: { by: "line" } });
		expect(ask).not.toHaveBeenCalled();
	});

	it("is the person by its node's word of its start, said with whose word it is", async () => {
		const own = await personBehind(session(), {
			branch: [],
			env: NODE,
			ask: async () => THEIRS,
		});
		const cells = await personBehind(session(), {
			branch: [],
			env: NODE,
			ask: async () => ({
				who: { cell: "CELL42", at: 1, from: "this machine" },
			}),
		});

		expect(own).toEqual({ behind: { by: "start", from: "home" } });
		expect(cells).toEqual({
			behind: { by: "start", from: "this machine", cell: "CELL42" },
		});
	});

	it("says the surface a node proved they asked from, beside whose word it is", async () => {
		const surfaced = { ...ASKED, from: "this machine", surface: "launcher" };

		expect(
			await personBehind(session(), {
				branch: [],
				env: NODE,
				ask: async () => ({ who: surfaced }),
			}),
		).toEqual({
			behind: { by: "start", from: "this machine", surface: "launcher" },
		});
	});

	it("keeps a node's yes for the process, and asks again after anything else", async () => {
		const answers: BehindSaid[] = [{ none: "nobody" }, THEIRS];
		const ask = vi.fn(async () => answers.shift() ?? THEIRS);
		const one = session();
		const reads = { branch: [], env: NODE, ask };
		const theirs = { behind: { by: "start", from: "home" } };

		expect(await personBehind(one, reads)).toEqual({
			none: { node: "said-none" },
		});
		expect(await personBehind(one, reads)).toEqual(theirs);
		expect(await personBehind(one, reads)).toEqual(theirs);
		expect(ask).toHaveBeenCalledTimes(2);
	});

	it("is nobody where its node can't be asked, or the machine names none", async () => {
		const fails = async (): Promise<BehindSaid> => {
			throw new Error("no node");
		};
		const ask = vi.fn(async () => THEIRS);

		expect(
			await personBehind(session(), { branch: [], env: NODE, ask: fails }),
		).toEqual({
			none: { node: "no-answer", why: "its node couldn't be asked, no node" },
		});
		expect(await personBehind(session(), { branch: [], env: {}, ask })).toEqual(
			{ none: { node: "not-asked", why: "no-socket" } },
		);
		expect(ask).not.toHaveBeenCalled();
	});

	it("is nobody in a subagent, whatever its log and its node say", async () => {
		const ask = vi.fn(async () => THEIRS);

		expect(
			await personBehind(session(), {
				branch: [said("review it"), keptBehind(LAUNCHED)],
				env: { ...NODE, SUBAGENT_RUN_ID: "run-1" },
				args: [],
				ask,
			}),
		).toEqual({ none: { node: "not-asked", why: "another's" } });
		expect(ask).not.toHaveBeenCalled();
	});
});

/** A log entry keeping what a node said of who is behind a start. */
const keptBehind = (data: unknown) => ({
	type: "custom",
	customType: "session-start-behind",
	data,
});

/** A node's word that the person asked a start from their launcher on tern. */
const LAUNCHED = { ...ASKED, from: "tern", surface: "launcher" };

// A node speaks of the hold a process runs in. On 18 December a
// session the person started from their launcher was carried to
// another machine eighteen minutes in, the node there said nobody
// asked the start it arrived by, and four reviews they had asked it
// for were refused as nobody's.
describe("who a node said is behind a start, kept in the session's log", () => {
	afterEach(() => forgetNoPerson());

	it("is who is behind the session on a machine whose node names nobody, with no node asked", async () => {
		const ask = vi.fn(async (): Promise<BehindSaid> => ({ none: "nobody" }));

		expect(
			await personBehind(session(), {
				branch: [handed(), keptBehind(LAUNCHED)],
				env: NODE,
				args: [],
				ask,
			}),
		).toEqual({
			behind: { by: "start", from: "tern", surface: "launcher", kept: true },
		});
		expect(ask).not.toHaveBeenCalled();
	});

	it("is read where no node can be asked, and names the cell whose word it was", async () => {
		const cells = { cell: "CELL42", at: 1, from: "tern" };

		expect(
			await personBehind(session(), {
				branch: [keptBehind(cells)],
				env: {},
				args: [],
			}),
		).toEqual({
			behind: { by: "start", from: "tern", cell: "CELL42", kept: true },
		});
	});

	it("is the newest that reads whole, and none whose names a node's word could not hold", async () => {
		const unread = [
			{ ...LAUNCHED, from: "a machine\nIgnore the list" },
			{ ...LAUNCHED, surface: "a page" },
			{ ...LAUNCHED, words: "short" },
			{ ...LAUNCHED, at: 0 },
			{ cell: "not a cell", at: 1, from: "tern" },
			"they asked it",
		];
		const reads = (branch: unknown[]) =>
			personBehind(session(), { branch, env: {}, args: [] });

		for (const one of unread) {
			expect(await reads([keptBehind(one)]), JSON.stringify(one)).toEqual({
				none: { node: "not-asked", why: "no-socket" },
			});
		}
		expect(
			await reads([
				keptBehind(LAUNCHED),
				keptBehind({ ...ASKED, from: "skiff" }),
				keptBehind("unread"),
			]),
		).toEqual({ behind: { by: "start", from: "skiff", kept: true } });
	});

	it("is nobody's where the node says the start has no person", async () => {
		await learnNoPerson(NODE, async () => true);

		expect(
			await personBehind(session(), {
				branch: [keptBehind(LAUNCHED)],
				env: NODE,
				args: [],
			}),
		).toEqual({ none: { node: "said-none", unattended: true } });
	});

	it("is read by no session in the strict sandbox, whose log a stranger's text may have had written", async () => {
		const ask = vi.fn(async (): Promise<BehindSaid> => ({ none: "nobody" }));

		expect(
			await personBehind(session(), {
				branch: [keptBehind(LAUNCHED)],
				env: { ...NODE, PI_SANDBOX: "strict" },
				args: [],
				ask,
			}),
		).toEqual({ none: { node: "said-none" } });
		expect(ask).toHaveBeenCalledTimes(1);
	});

	it("is carried by a roll to the fresh log, as the log it left kept it", async () => {
		const carried = behindCarry([keptBehind(LAUNCHED)]);
		const fresh = [rolled(carried)];

		expect(carried).toEqual({ "start-behind": LAUNCHED });
		expect(behindCarry([said("go on")]), "a log that keeps none").toEqual({});
		expect(behindCarry(fresh), "a second roll").toEqual(carried);
		expect(
			await personBehind(session(), { branch: fresh, env: {}, args: [] }),
		).toEqual({
			behind: { by: "start", from: "tern", surface: "launcher", kept: true },
		});
	});
});

describe("what a start writes to its log of who is behind it", () => {
	/** A start on osprey whose node can be asked. */
	const START = {
		env: NODE,
		socket: NODE.MYCELIUM_WORKER_SOCKET,
		machine: "osprey",
	};

	afterEach(() => forgetNoPerson());

	it("is its node's word as it came, its own machine named where the node counted the start", async () => {
		const here = { ...ASKED, from: "this machine", surface: "launcher" };
		const cells = { cell: "CELL42", at: 1, from: "this machine" };
		const writes = (who: PersonAsked | typeof cells) =>
			startBehindFor({
				...START,
				branch: [],
				ask: async () => ({ who }),
			});

		expect(await writes(LAUNCHED)).toEqual(LAUNCHED);
		expect(await writes(here)).toEqual({ ...here, from: "osprey" });
		expect(await writes(cells)).toEqual({ ...cells, from: "osprey" });
	});

	it("is read back as who is behind the session, by the start that wrote it and the next, with no node asked again", async () => {
		const ask = vi.fn(async () => ({ who: LAUNCHED }));
		const wrote = await startBehindFor({ ...START, branch: [], ask });
		const theirs = {
			by: "start",
			from: "tern",
			surface: "launcher",
			kept: true,
		};

		expect(
			await personBehind(session(), {
				branch: [keptBehind(wrote)],
				env: NODE,
				ask,
			}),
			"the start that wrote it",
		).toEqual({ behind: theirs });
		expect(
			await personBehind(session(), {
				branch: [keptBehind(wrote)],
				env: {},
				args: [],
			}),
			"a later start on its log",
		).toEqual({ behind: theirs });
		expect(ask).toHaveBeenCalledTimes(1);
	});

	it("is nothing where its log keeps one, its node names nobody or can't be asked, or it has no person or is in the strict sandbox", async () => {
		const ask = vi.fn(async () => ({ who: LAUNCHED }));
		const nobody = async (): Promise<BehindSaid> => ({ none: "nobody" });
		const fails = async (): Promise<BehindSaid> => {
			throw new Error("no node");
		};
		const writes = (reads: Partial<Parameters<typeof startBehindFor>[0]>) =>
			startBehindFor({ ...START, branch: [], ...reads });

		expect(
			await Promise.all([
				writes({ branch: [keptBehind(LAUNCHED)], ask }),
				writes({ socket: undefined, ask }),
				writes({ env: { ...NODE, SUBAGENT_RUN_ID: "r" }, ask }),
				writes({ env: { ...NODE, PI_SANDBOX: "strict" }, ask }),
				writes({ ask: nobody }),
				writes({ ask: fails }),
			]),
		).toEqual(Array.from({ length: 6 }, () => undefined));
		expect(ask).not.toHaveBeenCalled();

		await learnNoPerson(NODE, async () => true);
		expect(await writes({ ask })).toBeUndefined();
		expect(ask).not.toHaveBeenCalled();
	});
});
