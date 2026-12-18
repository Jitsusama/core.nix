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
		expect(pi.recorded.entries).toEqual([
			{
				customType: ROLE_ENTRY,
				data: {
					role: "build",
					model: "anthropic/fable:xhigh",
					rank: -1,
					passed: [],
					kind: "study",
				},
			},
		]);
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
	const wentOn = {
		customType: ROLE_ENTRY,
		data: {
			role: "find",
			model: "anthropic/fable:xhigh",
			rank: -1,
			passed: [],
			kind: "find",
			warning: "its start went on before it was moved",
		},
	};

	// A move made then would land under the session's first answer, and
	// an entry written then would come after it, where spend by role
	// reads none: the log says the role as the start goes on.
	it("is not moved once its start has gone on while its table was read, and its log keeps the role from then", async () => {
		let read = () => {};
		const table = new Promise<void>((done) => {
			read = done;
		});
		const { pi, moved, handAsItsStart } = session([ASTRA, FABLE], {
			waits: { table },
		});

		const start = await handAsItsStart("find", FABLE, 5);
		expect(pi.recorded.entries, "as the start goes on").toEqual([wentOn]);
		read();
		await start.ended();

		expect(moved).toEqual([]);
		expect(pi.recorded.entries, "once the table was read").toEqual([wentOn]);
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
