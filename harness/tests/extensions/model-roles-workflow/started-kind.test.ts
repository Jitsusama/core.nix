/**
 * A session whose start handed it a kind of work and named no model:
 * the one move, before its first words, from what its machine started
 * it on onto what the kind's role runs on here, and the entry its log
 * keeps of the role whatever became of the move.
 */

import { describe, expect, it } from "vitest";
import { KIND_HANDED, ROLE_ENTRY } from "../../../lib/roles/index.ts";
import { ASTRA, answer, FABLE, FIND, OPUS, session } from "./role-session.ts";

/** The log's word that a session was started on a role, as a branch keeps it. */
const logged = { type: "custom", customType: ROLE_ENTRY, data: {} };

/**
 * The entry of a session handed `kind`, which folds to `role`, that
 * nothing moved off the model it was started on, with why where the
 * log says one.
 */
const stayed = (kind: string, role: string, warning?: string) => ({
	customType: ROLE_ENTRY,
	data: {
		role,
		model: "anthropic/fable:xhigh",
		rank: -1,
		passed: [],
		kind,
		...(warning === undefined ? {} : { warning }),
	},
});

describe("a session whose start handed it a kind of work", () => {
	it("is moved from what its machine started it on onto the kind's role, at the table's effort, and its log says the kind", async () => {
		const { pi, moved, levels, notices, hand } = session([ASTRA, OPUS, FABLE], {
			machine: FABLE,
		});

		await hand("find", FABLE);

		expect(moved).toEqual([ASTRA]);
		expect(levels).toEqual(["high"]);
		expect(pi.recorded.entries).toEqual([
			{
				customType: ROLE_ENTRY,
				data: {
					role: "find",
					model: "openai/astra:high",
					rank: 0,
					passed: [],
					kind: "find",
				},
			},
		]);
		expect(notices, "nothing to warn of").toEqual([]);
	});

	it("passes over a candidate this machine can't ask, as a start on the role does", async () => {
		const { pi, moved, hand } = session([OPUS, FABLE], { machine: FABLE });

		await hand("find", FABLE);

		expect(moved).toEqual([OPUS]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			rank: 1,
			passed: ["openai/astra:high"],
		});
	});

	// pi's own move would check credentials the session already has,
	// which can hang, and set its settings' effort over the table's.
	it("is not handed to pi where it already runs on what its kind names, and takes the table's effort", async () => {
		const { pi, moved, levels, hand } = session([ASTRA, FABLE]);

		await hand("find", ASTRA);

		expect(moved, "asked of pi").toEqual([]);
		expect(levels).toEqual(["high"]);
		expect(pi.recorded.entries[0]?.data).toEqual({
			role: "find",
			model: "openai/astra:high",
			rank: 0,
			passed: [],
			kind: "find",
		});
	});

	// It already runs on what its machine starts a session on, so a row
	// that names nothing it can ask moves nothing, fails nothing and
	// reads no settings, each read of which waits on pi's lock.
	it("stays where it started for a role whose row names nothing it can ask, and its log keeps the role", async () => {
		const { pi, moved, levels, trusts, notices, hand } = session(
			[ASTRA, OPUS, FABLE],
			{ machine: FABLE },
		);

		await hand("study", FABLE);

		expect(moved).toEqual([]);
		expect(levels).toEqual([]);
		expect(trusts, "reads of the machine's settings").toEqual([]);
		expect(notices, "nothing was to move it").toEqual([]);
		expect(pi.recorded.entries).toEqual([stayed("study", "build")]);
	});

	// The session answers on what it was started on, so its log must say
	// the role it was handed whatever became of the move: spend by role
	// reads it there.
	it("stays where it started where pi refuses the move, is told so, and its log keeps the role and names what was refused", async () => {
		const { pi, moved, levels, notices, hand } = session([ASTRA, FABLE], {
			refuses: [ASTRA],
		});

		await hand("find", FABLE);

		expect(moved).toEqual([]);
		expect(levels).toEqual([]);
		expect(pi.recorded.entries).toEqual([
			{
				customType: ROLE_ENTRY,
				data: {
					role: "find",
					model: "anthropic/fable:xhigh",
					rank: -1,
					passed: ["openai/astra:high"],
					kind: "find",
					warning: "pi would not move it onto openai/astra:high",
				},
			},
		]);
		expect(notices).toEqual([
			"This session's kind of work, find, moved it onto no model of role/find, so it stays on what it was started on: pi would not move it onto openai/astra:high",
		]);
	});

	// A sprout's session mostly has no screen, and nothing to tell there.
	it("is told nothing where it has no screen, and its log keeps the role and why all the same", async () => {
		const { pi, notices, hand } = session([ASTRA, FABLE], {
			refuses: [ASTRA],
			headless: true,
		});

		await hand("find", FABLE);

		expect(notices).toEqual([]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			rank: -1,
			warning: "pi would not move it onto openai/astra:high",
		});
	});

	it("stays where it started where the move fails, and its log says why beside the role", async () => {
		const { pi, hand } = session([ASTRA, FABLE], {
			fails: "No API key for openai/astra",
		});

		await hand("find", FABLE);

		expect(pi.recorded.entries[0]?.data).toEqual({
			role: "find",
			model: "anthropic/fable:xhigh",
			rank: -1,
			passed: [],
			kind: "find",
			warning: "No API key for openai/astra",
		});
	});

	/** What the log of a start that went on without its move keeps. */
	const wentOn = stayed(
		"find",
		"find",
		"its start went on before it was moved",
	);

	// A move made then would land under the session's first answer, and
	// an entry written then would come after it, where spend by role
	// reads none: the log says the role as the start goes on.
	it("is not moved once its start has gone on while its table was read, and its log keeps the role from then", async () => {
		let read = () => {};
		const table = new Promise<void>((done) => {
			read = done;
		});
		const { pi, moved, notices, handAsItsStart } = session([ASTRA, FABLE], {
			waits: { table },
		});

		const start = await handAsItsStart("find", FABLE, 5);
		expect(pi.recorded.entries, "as the start goes on").toEqual([wentOn]);
		expect(notices, "before its row is read").toEqual([]);
		read();
		await start.ended();

		expect(moved).toEqual([]);
		expect(pi.recorded.entries, "once the table was read").toEqual([wentOn]);
		expect(notices, "once the row named a model to move it onto").toEqual([
			"This session's kind of work, find, moved it onto no model of role/find, so it stays on what it was started on: its start went on before it was moved",
		]);
	});

	// What the row names is not known as the start goes on, so nothing
	// is told then: a row that names nothing was to move nothing.
	it("is told only why its machine's rows aren't read where its start went on and its row names nothing", async () => {
		let read = () => {};
		const table = new Promise<void>((done) => {
			read = done;
		});
		const { pi, notices, handAsItsStart } = session([ASTRA, FABLE], {
			waits: { table },
			warning: "config.json: bad JSON",
		});

		const start = await handAsItsStart("study", FABLE, 5);
		read();
		await start.ended();

		// Written as the start went on, before the table said anything:
		// the role and the kind are what spend reads, and they are there.
		expect(pi.recorded.entries).toEqual([
			stayed("study", "build", "its start went on before it was moved"),
		]);
		expect(notices).toEqual([
			"role/build runs as the package ships it, since this machine's own rows are not read: config.json: bad JSON",
		]);
	});

	// pi settles a provider's credentials as it moves, which can outlast
	// the start's wait: the first request is then out on what the
	// session was started on, so a move that lands after is undone.
	it("is put back where its start went on while pi was moving it, and its log keeps the role from then", async () => {
		let answer = () => {};
		const move = new Promise<void>((done) => {
			answer = done;
		});
		const { pi, moved, levels, notices, handAsItsStart } = session(
			[ASTRA, FABLE],
			{ waits: { move } },
		);

		const start = await handAsItsStart("find", FABLE, 5);
		expect(pi.recorded.entries, "as the start goes on").toEqual([wentOn]);
		expect(moved, "as the start goes on").toEqual([]);
		answer();
		await start.ended();

		expect(moved, "onto the role's model and back").toEqual([ASTRA, FABLE]);
		expect(levels, "at the level it was started at").toEqual(["xhigh"]);
		expect(pi.recorded.entries, "once pi answered").toEqual([wentOn]);
		expect(notices).toEqual([
			"This session's kind of work, find, moved it onto no model of role/find, so it stays on what it was started on: its start went on before it was moved",
		]);
	});

	// A move that hangs for good never comes back to say anything, so
	// what is known as the start goes on is said then.
	it("is told as its start goes on why its machine's rows aren't read, where pi is still moving it", async () => {
		const { pi, notices, handAsItsStart } = session([ASTRA, FABLE], {
			waits: { move: new Promise(() => {}) },
			warning: "config.json: bad JSON",
		});

		await handAsItsStart("find", FABLE, 5);

		expect(notices).toEqual([
			"role/find runs as the package ships it, since this machine's own rows are not read: config.json: bad JSON",
			"This session's kind of work, find, moved it onto no model of role/find, so it stays on what it was started on: its start went on before it was moved",
		]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({
			warning: "config.json: bad JSON; its start went on before it was moved",
		});
	});

	// A fresh process may be on no model as its kind is handed and on
	// one by the time its start goes on, which its first request goes
	// to: that is where a late move is undone onto.
	it("is put back on what it ran on as its start went on, not as its kind was handed", async () => {
		let answer = () => {};
		const move = new Promise<void>((done) => {
			answer = done;
		});
		const { pi, moved, ctx, handAsItsStart } = session([ASTRA, FABLE], {
			waits: { move },
		});

		const going = handAsItsStart("find", undefined, 5);
		ctx(FABLE);
		const start = await going;
		answer();
		await start.ended();

		expect(moved, "onto the role's model and back").toEqual([ASTRA, FABLE]);
		expect(pi.recorded.entries).toEqual([wentOn]);
	});

	// The log's write is swallowed as the start goes on, so whatever
	// ends the move writes what the start could not.
	it("keeps the role once its move ends where the log could not be written as its start went on", async () => {
		let read = () => {};
		const table = new Promise<void>((done) => {
			read = done;
		});
		const { pi, handAsItsStart } = session([ASTRA, FABLE], {
			waits: { table },
			writeFails: 1,
		});

		const start = await handAsItsStart("find", FABLE, 5);
		expect(pi.recorded.entries, "as the start goes on").toEqual([]);
		read();
		await start.ended();

		expect(pi.recorded.entries).toEqual([wentOn]);
	});

	/** What the log of a move that could not be undone keeps beside the first. */
	const stranded = {
		customType: ROLE_ENTRY,
		data: {
			role: "find",
			model: "openai/astra:high",
			rank: 0,
			passed: [],
			kind: "find",
			warning:
				"it was moved after its start went on, and pi would not put it back",
		},
	};

	// Nothing is left to put it back on, or pi holds no credentials for
	// it any more: the session runs on the kind's model from then, and
	// its log must not go on saying it was never moved.
	it.each([
		["it ran on no model as its start went on", undefined, {}],
		["pi refuses what it ran on then", FABLE, { refuses: [FABLE] }],
		["pi fails moving it back", FABLE, { throwsOn: [FABLE] }],
	])(
		"stays on the kind's model where pi moved it late and %s, and its log says so",
		async (_which, on, given) => {
			let answer = () => {};
			const move = new Promise<void>((done) => {
				answer = done;
			});
			const { pi, moved, levels, notices, handAsItsStart } = session(
				[ASTRA, FABLE],
				{ waits: { move }, ...given },
			);

			const start = await handAsItsStart("find", on, 5);
			answer();
			await start.ended();

			expect(moved).toEqual([ASTRA]);
			expect(levels, "at the table's effort").toEqual(["high"]);
			expect(pi.recorded.entries).toHaveLength(2);
			expect(pi.recorded.entries[0]?.data).toMatchObject({
				rank: -1,
				warning: "its start went on before it was moved",
			});
			expect(pi.recorded.entries[1]).toEqual(stranded);
			expect(notices.at(-1)).toBe(
				"This session's kind of work, find, moved it onto openai/astra after its first words went, and pi would not put it back on what it ran on then.",
			);
		},
	);

	// pi puts the session on the model and then tells its extensions,
	// before it answers: a start that goes on between the two sends its
	// first request to the kind's model, so the move is in and stays.
	it("counts as moved where pi had it on the kind's model as its start went on", async () => {
		let answer = () => {};
		const told = new Promise<void>((done) => {
			answer = done;
		});
		const { pi, moved, levels, notices, handAsItsStart } = session(
			[ASTRA, FABLE],
			{ waits: { told } },
		);
		const landed = {
			customType: ROLE_ENTRY,
			data: {
				role: "find",
				model: "openai/astra:high",
				rank: 0,
				passed: [],
				kind: "find",
			},
		};

		const start = await handAsItsStart("find", FABLE, 5);
		expect(pi.recorded.entries, "as the start goes on").toEqual([landed]);
		expect(levels, "as the start goes on").toEqual(["high"]);
		answer();
		await start.ended();

		expect(moved, "never put back").toEqual([ASTRA]);
		expect(pi.recorded.entries, "once pi answered").toEqual([landed]);
		expect(notices).toEqual([]);
	});

	/** The entry of a move onto the find row's first model. */
	const onAstra = {
		customType: ROLE_ENTRY,
		data: {
			role: "find",
			model: "openai/astra:high",
			rank: 0,
			passed: [],
			kind: "find",
		},
	};

	it("keeps the role of a move made as its start went on once pi answers, where the log could not be written then", async () => {
		let answer = () => {};
		const told = new Promise<void>((done) => {
			answer = done;
		});
		const { pi, handAsItsStart } = session([ASTRA, FABLE], {
			waits: { told },
			writeFails: 1,
		});

		const start = await handAsItsStart("find", FABLE, 5);
		expect(pi.recorded.entries, "as the start goes on").toEqual([]);
		answer();
		await start.ended();

		expect(pi.recorded.entries).toEqual([onAstra]);
	});

	// The session is on the kind's model and its log says so: a failure
	// in pi after that is no move that was not made.
	it("is told nothing, and its log stands, where pi fails after a move made as its start went on", async () => {
		let fail = (_why: Error) => {};
		const told = new Promise<void>((_done, failed) => {
			fail = failed;
		});
		const { pi, notices, handAsItsStart } = session([ASTRA, FABLE], {
			waits: { told },
		});

		const start = await handAsItsStart("find", FABLE, 5);
		fail(new Error("an extension failed"));
		await start.ended();

		expect(pi.recorded.entries).toEqual([onAstra]);
		expect(notices).toEqual([]);
	});

	it("keeps the model its start named, which is its caller's", async () => {
		const { pi, moved, hand } = session([ASTRA, OPUS, FABLE], {
			argv: ["--model", "anthropic/opus"],
		});

		await hand("find", OPUS);

		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("takes the effort its start named over the table's", async () => {
		const { levels, hand } = session([ASTRA, FABLE], {
			argv: ["--thinking", "low"],
		});

		await hand("find", FABLE);

		expect(levels).toEqual(["low"]);
	});

	it.each([
		["holds an answer", [answer(FABLE)]],
		["was moved already", [logged]],
	])("keeps its model where it %s", async (_which, branch) => {
		const { pi, moved, hand } = session([ASTRA, FABLE], { branch });

		await hand("find", FABLE);

		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("is moved once where its start named the role too, its kind heard first", async () => {
		const { pi, moved, hand, start } = session([ASTRA, FABLE]);

		await hand("find", FIND);
		await start(FIND);

		expect(moved).toEqual([ASTRA]);
		expect(pi.recorded.entries).toHaveLength(1);
	});

	// A fresh process may hold no model while its credentials settle,
	// and answers on whatever pi then picks: its kind still chooses.
	it("is moved where it runs on no model yet", async () => {
		const { pi, moved, hand } = session([ASTRA, FABLE]);

		await hand("find", undefined);

		expect(moved).toEqual([ASTRA]);
		expect(pi.recorded.entries[0]?.data).toMatchObject({ rank: 0 });
	});

	it("keeps the role in its log where it runs on no model yet and its row names none it can ask", async () => {
		const { pi, moved, hand } = session([FABLE]);

		await hand("find", undefined);

		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([
			{
				customType: ROLE_ENTRY,
				data: {
					role: "find",
					rank: -1,
					passed: ["openai/astra:high", "anthropic/opus:medium"],
					kind: "find",
				},
			},
		]);
	});

	// The move needs no role registered as a model, so a pi that takes
	// none still starts its session on what the kind's role runs on.
	it("is moved on a pi from before virtual models too", async () => {
		const { moved, levels, hand } = session([ASTRA, FABLE], {
			noVirtual: true,
		});

		await hand("find", FABLE);

		expect(moved).toEqual([ASTRA]);
		expect(levels).toEqual(["high"]);
	});

	// pi's bus outlives a reload and a seed's kind is handed at every
	// start, so the runtime that ended would hear it beside the one
	// that came next, and move or write where that one's write failed.
	it("is not moved by the listener a runtime that has ended left", async () => {
		const { pi, moved, hand, shutDown } = session([ASTRA, OPUS, FABLE], {
			machine: FABLE,
		});
		await shutDown();

		await hand("find", FABLE);

		expect(
			{ moved, entries: pi.recorded.entries },
			"what became of it",
		).toEqual({ moved: [], entries: [] });
	});

	it("is told, and its log keeps, why the machine's own rows aren't read", async () => {
		const { pi, notices, hand } = session([ASTRA, FABLE], {
			warning: "config.json: bad JSON",
		});

		await hand("find", FABLE);

		expect(pi.recorded.entries[0]?.data).toMatchObject({
			warning: "config.json: bad JSON",
		});
		expect(notices).toEqual([
			"role/find runs as the package ships it, since this machine's own rows are not read: config.json: bad JSON",
		]);
	});

	it.each([
		["a word that is no kind here", { kind: "ponder", moves: [], lapses: [] }],
		["a bare word", "find"],
		["a kind said with no way to wait on it", { kind: "find" }],
	])("is left alone by %s said on its bus", (_what, said) => {
		const { pi, moved } = session([ASTRA, FABLE]);

		pi.events.emit(KIND_HANDED, said);

		expect(moved).toEqual([]);
		expect(pi.recorded.entries).toEqual([]);
		if (typeof said === "object" && "moves" in said) {
			expect(said.moves, "nothing to wait on").toEqual([]);
		}
	});
});
