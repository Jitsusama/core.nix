/**
 * A session started on a role whose work has turned to building: the
 * one move up, as a compaction's summary names the kind, onto what
 * building runs on here; which sessions are left where they are; and
 * the model one that was moved comes back on when started again.
 */

import { describe, expect, it } from "vitest";
import { DRIFT_ENTRY, ROLE_ENTRY } from "../../../lib/roles/index.ts";
import {
	ASTRA,
	answer,
	FABLE,
	FIND,
	type Given,
	held,
	levelled,
	NEON,
	OPUS,
	session,
} from "./role-session.ts";

/** A table whose building runs on Fable, then Opus, both at high. */
const rows = { build: ["anthropic/fable:high", "anthropic/opus:high"] };

/** The entry a start on `role` left, the session put on `model`. */
const started = (role: string, model = "openai/astra:high") => ({
	type: "custom",
	customType: ROLE_ENTRY,
	data: { role, model, rank: 0, passed: [] },
});

/** What the log keeps of a move up from finding at the compaction `c1`. */
const movedUp = (kind = "build", effort = "high") => ({
	customType: DRIFT_ENTRY,
	data: {
		from: "find",
		to: "build",
		kind,
		model: "anthropic/fable",
		effort,
		compaction: "c1",
	},
});

/** A session started on finding, which this machine put on Astra. */
const found = (given: Given = {}, has = [ASTRA, OPUS, FABLE]) =>
	session(has, { rows, branch: [started("find")], ...given });

describe("a session started on a role whose summary names building", () => {
	it.each(["build", "study"] as const)(
		"is moved onto what building runs on here, at its effort, when the kind is %s",
		async (kind) => {
			const { pi, moved, levels, name } = found();

			await name(kind, ASTRA);

			expect(moved, "the models it was moved onto").toEqual([FABLE]);
			expect(levels, "the efforts it was set to").toEqual(["high"]);
			expect(pi.recorded.entries, "what its log keeps").toEqual([
				movedUp(kind),
			]);
		},
	);

	// The table the package ships starts finding on Opus where a machine
	// can't ask Astra, so the move a session of it meets there is from
	// one model of a maker onto another.
	it("is moved from Opus, where its start put it there, onto what building runs on here", async () => {
		const { pi, moved, levels, name } = session([OPUS, FABLE], {
			rows,
			branch: [started("find", "anthropic/opus:high")],
		});

		await name("build", OPUS);

		expect(moved, "the models it was moved onto").toEqual([FABLE]);
		expect(levels, "the efforts it was set to").toEqual(["high"]);
		expect(pi.recorded.entries, "what its log keeps").toEqual([movedUp()]);
	});

	it("tells a session with a screen where it was moved from and to, and why", async () => {
		const { notices, name } = found();

		await name("build", ASTRA);

		expect(notices, "what it was told").toEqual([
			"This session was started for role/find and its work has turned to building, so it now runs on anthropic/fable at high, which role/build runs on here. It is moved once, and stays there.",
		]);
	});

	it("says nothing where it has no screen, and is moved all the same", async () => {
		const { moved, notices, name } = found({ headless: true });

		await name("build", ASTRA);

		expect(moved, "the models it was moved onto").toEqual([FABLE]);
		expect(notices, "what it was told").toEqual([]);
	});

	it("passes over a model of building it can't ask", async () => {
		const { moved, name } = found({}, [ASTRA, OPUS]);

		await name("build", ASTRA);

		expect(moved, "the models it was moved onto").toEqual([OPUS]);
	});

	it("keeps the effort its start named over the row's", async () => {
		const { pi, levels, name } = found({
			argv: ["--model", "role/find", "--thinking", "low"],
		});

		await name("build", ASTRA);

		expect(levels, "the efforts it was set to").toEqual(["low"]);
		expect(pi.recorded.entries, "what its log keeps").toEqual([
			movedUp("build", "low"),
		]);
	});

	it("keeps the effort it was at where the row names none", async () => {
		const { levels, name } = found({
			rows: { build: ["anthropic/fable"] },
			startedAt: "medium",
		});

		await name("build", ASTRA);

		expect(levels, "the efforts it was set to").toEqual(["medium"]);
	});

	// What a start puts the session back at is the entry's effort, so it
	// is the one pi holds the session to and not the one asked of it.
	it("keeps in its log the effort pi holds it to, where the model has not the one asked", async () => {
		const { pi, levels, name } = found({ holdsTo: "medium" });

		await name("build", ASTRA);

		expect(levels, "the efforts it was set to").toEqual(["high"]);
		expect(pi.recorded.entries, "what its log keeps").toEqual([
			movedUp("build", "medium"),
		]);
	});

	// pi's own move may wait on a provider's credentials for longer than
	// the compaction waits for it, and it can't be called back.
	it("is moved by a move pi was still making as its compaction went on", async () => {
		const move = held();
		const { pi, moved, nameAsItsCompaction } = found({
			waits: { move: move.wait },
		});

		const { ended } = await nameAsItsCompaction("build", ASTRA, 1);
		move.end();
		await ended();

		expect(
			{ moved, entries: pi.recorded.entries },
			"what became of it",
		).toEqual({ moved: [FABLE], entries: [movedUp()] });
	});

	it("is moved once where two compactions' moves were waiting on pi at once", async () => {
		const move = held();
		const { pi, name } = found({ waits: { move: move.wait } });

		const first = name("build", ASTRA);
		const second = name("build", ASTRA, "c2");
		move.end();
		await Promise.all([first, second]);

		expect(pi.recorded.entries, "what its log keeps").toEqual([movedUp()]);
	});
});

/** What a session left where it is, with a reason to say, is told. */
const stays = (why: string) =>
	`This session's work has turned to building, and it is not moved onto what role/build runs on here: ${why}`;

describe("a session nothing moves up", () => {
	/** Name `kind` for a session and answer what became of it. */
	async function left(
		kind: Parameters<ReturnType<typeof session>["name"]>[0],
		on: typeof ASTRA,
		given: Given = {},
		has = [ASTRA, OPUS, FABLE, NEON],
	) {
		const { pi, moved, levels, notices, name } = found(given, has);
		await name(kind, on);
		return { moved, levels, notices, entries: pi.recorded.entries };
	}
	const nothing = { moved: [], levels: [], notices: [], entries: [] };

	it.each(["find", "lead", "chore", "report", "list", "watch"] as const)(
		"is one whose summary names %s, which is not building",
		async (kind) => {
			expect(await left(kind, ASTRA), "what became of it").toEqual(nothing);
		},
	);

	it("is one the person has put on another model since its start", async () => {
		expect(await left("build", NEON), "what became of it").toEqual(nothing);
	});

	it("is one no start put on a role", async () => {
		expect(
			await left("build", ASTRA, { branch: [answer(ASTRA)] }),
			"what became of it",
		).toEqual(nothing);
	});

	it("is one started on building", async () => {
		expect(
			await left("build", OPUS, {
				branch: [started("build", "anthropic/opus:high")],
			}),
			"what became of it",
		).toEqual(nothing);
	});

	it("is one moved up already, whatever it runs on now", async () => {
		const branch = [started("find"), { type: "custom", ...movedUp() }];

		expect(
			await left("build", FABLE, { branch }),
			"on what it was moved to",
		).toEqual(nothing);
		expect(
			await left("build", ASTRA, { branch }),
			"back on its start's model",
		).toEqual(nothing);
	});

	it("is one already on what building runs on here", async () => {
		expect(
			await left(
				"build",
				OPUS,
				{ branch: [started("find", "anthropic/opus:medium")] },
				[OPUS],
			),
			"what became of it",
		).toEqual(nothing);
	});

	it("is one on a machine that can ask no model of building, which falls to no default", async () => {
		expect(
			await left("build", ASTRA, { machine: NEON }, [ASTRA, NEON]),
			"what became of it",
		).toEqual(nothing);
	});

	it("is one on a machine whose table names nothing for building", async () => {
		expect(
			await left("build", ASTRA, { rows: {} }),
			"what became of it",
		).toEqual(nothing);
	});

	it("is one pi refuses to move, which stays as it was and is told so", async () => {
		expect(
			await left("build", ASTRA, { refuses: [FABLE] }),
			"what became of it",
		).toEqual({
			...nothing,
			notices: [stays("pi would not move it onto anthropic/fable.")],
		});
	});

	it("is one pi's move fails for, which holds up nothing and is told so", async () => {
		expect(
			await left("build", ASTRA, { fails: "No API key" }),
			"what became of it",
		).toEqual({
			...nothing,
			notices: [stays("pi's move onto anthropic/fable failed.")],
		});
	});

	// pi puts the session on the model before it writes the change to
	// the log, so a throw may come with the session already moved.
	it("is one pi's move fails for once it is on the model, which is put back where it was", async () => {
		expect(
			await left("build", ASTRA, { throwsOnceOn: [FABLE] }),
			"what became of it",
		).toEqual({
			moved: [FABLE, ASTRA],
			levels: ["xhigh"],
			notices: [
				stays(
					"pi's move onto anthropic/fable failed, so it is back on what it ran on.",
				),
			],
			entries: [],
		});
	});

	it("is one whose machine's table can't be read at all, which holds up nothing and is told so", async () => {
		expect(
			await left("build", ASTRA, { tableFails: "no such folder" }),
			"what became of it",
		).toEqual({
			...nothing,
			notices: [stays("what that is could not be worked out.")],
		});
	});

	it("is told nothing of why it stays where it has no window", async () => {
		expect(
			await left("build", ASTRA, { refuses: [FABLE], headless: true }),
			"what became of it",
		).toEqual(nothing);
	});

	// The shipped row is not what building runs on here: a move onto it
	// would be for good, and the next compaction asks once the rows read.
	it("is one on a machine whose own rows can't be read, which is told why", async () => {
		expect(
			await left("build", ASTRA, { warning: "its table is no list" }),
			"what became of it",
		).toEqual({
			...nothing,
			notices: [
				stays(
					"this machine's own rows are not read, so what that is is not known (its table is no list).",
				),
			],
		});
	});

	it("is one the person put on another model while its machine's table was read", async () => {
		const table = held();
		const { pi, moved, notices, ctx, name } = found(
			{ waits: { table: table.wait } },
			[ASTRA, OPUS, FABLE, NEON],
		);

		const naming = name("build", ASTRA);
		ctx(NEON);
		table.end();
		await naming;

		expect(
			{ moved, notices, entries: pi.recorded.entries },
			"what became of it",
		).toEqual({ moved: [], notices: [], entries: [] });
	});

	it("is one whose compaction went on before pi was asked to move it, which is told so", async () => {
		const table = held();
		const { pi, moved, notices, nameAsItsCompaction } = found({
			waits: { table: table.wait },
		});

		// The compaction waits a millisecond for a table that is not read
		// until it has gone on.
		const { ended } = await nameAsItsCompaction("build", ASTRA, 1);
		table.end();
		await ended();

		expect(
			{ moved, notices, entries: pi.recorded.entries },
			"what became of it",
		).toEqual({
			moved: [],
			notices: [
				stays(
					"its compaction went on before the move could be made, and the next one asks again.",
				),
			],
			entries: [],
		});
	});

	// pi's own move can't be called back, so the person may have put
	// the session on a model by the time it lands, which is theirs.
	it("is one the person put on another model while pi was making the move, which is put back on theirs", async () => {
		const move = held();
		const { pi, moved, levels, notices, nameAsItsCompaction, choose } = found(
			{ waits: { move: move.wait } },
			[ASTRA, OPUS, FABLE, NEON],
		);

		const { ended } = await nameAsItsCompaction("build", ASTRA, 1);
		choose(NEON);
		move.end();
		await ended();

		expect(
			{ moved, levels, notices, entries: pi.recorded.entries },
			"what became of it",
		).toEqual({
			moved: [FABLE, NEON],
			// The level is pi's to set for the model the person chose.
			levels: [],
			notices: [
				stays(
					"it was put on google/neon while pi was making the move, so it is back on that.",
				),
			],
			entries: [],
		});
	});

	it("is one whose move can't be written to its log, which is put back where it was", async () => {
		expect(
			await left("build", ASTRA, { writeFails: 1 }),
			"what became of it",
		).toEqual({
			moved: [FABLE, ASTRA],
			levels: ["high", "xhigh"],
			notices: [
				stays(
					"the move onto anthropic/fable could not be kept in its log, so it is back on what it ran on.",
				),
			],
			entries: [],
		});
	});

	it.each([
		["refuses", { refuses: [ASTRA] }],
		["fails", { throwsOn: [ASTRA] }],
	] as const)(
		"is one whose move can't be written to its log and that pi %s to put back, which is told where it is left",
		async (_how, given) => {
			expect(
				await left("build", ASTRA, { writeFails: 1, ...given }),
				"what became of it",
			).toEqual({
				moved: [FABLE],
				levels: ["high"],
				notices: [
					stays(
						"the move onto anthropic/fable could not be kept in its log, and pi would not put it back on what it ran on.",
					),
				],
				entries: [],
			});
		},
	);

	// The log can't tell a put-back from the person's own choice of a
	// model, and in doubt nothing moves.
	it("is one put back once, which a later summary no longer moves", async () => {
		const { moved, name } = found({ writeFails: 1 });
		await name("build", ASTRA);

		await name("build", ASTRA, "c2");

		expect(moved, "the models it was moved onto").toEqual([FABLE, ASTRA]);
	});

	// pi's bus outlives a reload, and the runtime that comes next
	// listens for itself: the one that ended must not move it as well.
	it("is one whose runtime has ended, by the listener that runtime left", async () => {
		const { pi, moved, name, shutDown } = found();
		await shutDown();

		await name("build", ASTRA);

		expect(
			{ moved, entries: pi.recorded.entries },
			"what became of it",
		).toEqual({ moved: [], entries: [] });
	});
});

describe("a session moved up and started again on its role", () => {
	const argv = ["--model", "role/find"];
	/** Its log: started on finding, answered there, then moved up. */
	const log = [
		started("find"),
		levelled("high"),
		answer(ASTRA),
		{ type: "custom", ...movedUp() },
	];

	it("comes back on what it was moved to, though nothing there has answered it yet", async () => {
		const { moved, levels, start } = found({ argv, branch: log });

		await start(FIND);

		expect(moved, "the models it was put on").toEqual([FABLE]);
		expect(levels, "the efforts it was set to").toEqual(["high"]);
	});

	it("comes back at the effort the move left it at, over the one it was answered at", async () => {
		const { levels, start } = found({
			argv,
			branch: [
				started("find"),
				levelled("low"),
				answer(ASTRA),
				{ type: "custom", ...movedUp("build", "high") },
			],
		});

		await start(FIND);

		expect(levels, "the efforts it was set to").toEqual(["high"]);
	});

	it("comes back on the model that answered it since, where one has", async () => {
		const { moved, levels, start } = found(
			{ argv, branch: [...log, levelled("medium"), answer(NEON)] },
			[ASTRA, OPUS, FABLE, NEON],
		);

		await start(FIND);

		expect(moved, "the models it was put on").toEqual([NEON]);
		expect(levels, "the efforts it was set to").toEqual(["medium"]);
	});

	// It is a session of building from its move on: where the model it
	// was moved to is gone, the row it was moved to says what is next.
	it("comes back on building's next model where the one it was moved to can't be asked", async () => {
		const { pi, moved, start } = found({ argv, branch: log }, [ASTRA, OPUS]);

		await start(FIND);

		expect(moved, "the models it was put on").toEqual([OPUS]);
		expect(pi.recorded.entries, "what its start says it is on").toMatchObject([
			{ customType: ROLE_ENTRY, data: { role: "build" } },
		]);
	});

	it("is not moved a second time by a later summary", async () => {
		const { pi, moved, start, name } = found({ argv, branch: log });
		await start(FIND);

		await name("build", FABLE);

		expect(moved, "the models it was put on").toEqual([FABLE]);
		expect(pi.recorded.entries, "what its log gained").toEqual([]);
	});
});
