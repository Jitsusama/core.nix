/**
 * The one judge of whose a hypha's work is, which a session's own end
 * and the close of a hypha both read: its answers by what a record
 * names, what its node says of the session's start, what the logs say
 * of the person and what the session was told.
 */

import { describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	askerSaidYes,
	type NodeSaid,
	nodeSaid,
	type RecordSays,
	servesCell,
	type WorkFacts,
	whoseWork,
} from "../../../lib/mesh/whose-work.ts";

/** What a log that can't be read is said as, in these cases. */
const UNREAD = "unread";

/** The judge's answer for a record that `says`, with `over` laid on it. */
const judged = (
	says: Partial<RecordSays>,
	over: Partial<WorkFacts<string>> = {},
) =>
	whoseWork<string>({
		says: { named: "nobody", serves: false, ...says },
		node: undefined,
		told: false,
		wrote: () => undefined,
		unanswered: () => undefined,
		unread: UNREAD,
		...over,
	});

const NAMES_A_CELL: NodeSaid = { cell: true };
const NAMES_NOBODY: NodeSaid = { cell: false };
const PERSON_ASKED: NodeSaid = { cell: false, person: "asked" };
const CELL_SAID_BEHIND: NodeSaid = { cell: true, person: "behind" };

describe("whose a hypha's work is", () => {
	it("is the person's where its record names them, whatever else says", () => {
		expect(
			judged({ named: "person", serves: true }, { node: NAMES_A_CELL }),
		).toEqual({ whose: "person", by: "asked" });
	});

	it("is a cell's where its record names one and no line of theirs stands in a log", () => {
		expect(judged({ named: "cell" })).toEqual({ whose: "cell" });
		expect(judged({ named: "cell" }, { node: "unasked" })).toEqual({
			whose: "cell",
		});
	});

	it("stays a cell's where the person wrote in its session and every line of theirs was answered", () => {
		expect(judged({ named: "cell" }, { wrote: () => "wrote" })).toEqual({
			whose: "cell",
		});
	});

	it("is the person's where the newest line they typed in a cell's session has no finished reply, and a maybe where its log can't be read", () => {
		const line = { unanswered: () => "no reply" };

		expect(judged({ named: "cell" }, line)).toEqual({
			whose: "person",
			by: "unanswered",
			wrote: "no reply",
		});
		expect(judged({ named: "split" }, { node: NAMES_A_CELL, ...line })).toEqual(
			{ whose: "person", by: "unanswered", wrote: "no reply" },
		);
		expect(judged({ named: "cell" }, { unanswered: () => UNREAD })).toEqual({
			whose: "maybe",
			wrote: UNREAD,
		});
	});

	it("is the person's where a record read by its split has a node that names no cell", () => {
		expect(judged({ named: "split" }, { node: NAMES_NOBODY })).toEqual({
			whose: "person",
			by: "start",
		});
		expect(judged({ named: "split" }, { node: PERSON_ASKED })).toEqual({
			whose: "person",
			by: "start",
		});
		expect(judged({ named: "split" }, { node: CELL_SAID_BEHIND })).toEqual({
			whose: "cell",
		});
		expect(judged({ named: "split" }), "no node to ask").toEqual({
			whose: "cell",
		});
	});

	it("is the person's where a record names nobody on a machine with no node", () => {
		expect(judged({})).toEqual({ whose: "person", by: "asked" });
	});

	it("is the person's where a record names nobody and its node may say they asked or stood behind the start", () => {
		expect(judged({}, { node: PERSON_ASKED })).toEqual({
			whose: "person",
			by: "asked",
		});
		expect(judged({}, { node: CELL_SAID_BEHIND })).toEqual({
			whose: "person",
			by: "asked",
		});
	});

	it("is nobody's where a record names nobody and its node says nothing of them, a log that can't be read included", () => {
		expect(judged({}, { node: NAMES_NOBODY })).toEqual({ whose: "nobody" });
		expect(judged({}, { node: NAMES_A_CELL })).toEqual({ whose: "nobody" });
		expect(judged({}, { node: "unasked" })).toEqual({ whose: "nobody" });
		expect(judged({}, { node: NAMES_NOBODY, wrote: () => UNREAD })).toEqual({
			whose: "nobody",
		});
		expect(judged({}, { node: NAMES_NOBODY, wrote: () => "wrote" })).toEqual({
			whose: "person",
			by: "wrote",
			wrote: "wrote",
		});
	});

	it("is a cell's from the first call where a record that names nobody says in its title or summary which session it serves", () => {
		const serving = { serves: true };

		expect(judged(serving, { node: NAMES_NOBODY })).toEqual({ whose: "cell" });
		expect(judged(serving, { node: CELL_SAID_BEHIND })).toEqual({
			whose: "cell",
		});
		expect(judged(serving), "no node to ask").toEqual({ whose: "cell" });
		expect(judged(serving, { node: PERSON_ASKED })).toEqual({
			whose: "person",
			by: "asked",
		});
		expect(judged(serving, { wrote: () => "wrote" }), "answered lines").toEqual(
			{ whose: "cell" },
		);
		expect(judged(serving, { unanswered: () => "no reply" })).toEqual({
			whose: "person",
			by: "unanswered",
			wrote: "no reply",
		});
	});

	it("stays the person's for a session told the say is theirs, whatever its record names since", () => {
		for (const named of ["cell", "split", "nobody"] as const) {
			expect(
				judged({ named, serves: true }, { told: true, node: NAMES_A_CELL }),
			).toEqual({ whose: "person", by: "told" });
		}
	});
});

describe("the session a hypha's words say it serves", () => {
	it("is named by a title or a summary that says whose probe or helper it is", () => {
		expect(
			servesCell(
				"Probe LOG for Session WZ9K1J: Hold Receptors on 38 Open Changes",
			),
		).toBe("WZ9K1J");
		expect(
			servesCell("You are a helper of session WZ9K1J, which studies"),
		).toBe("WZ9K1J");
		expect(servesCell("Asked by XL4N3E (the harness's cell).")).toBe("XL4N3E");
		expect(servesCell("Reads the logs, serving cell HARBOR")).toBe("HARBOR");
	});

	it("is nobody where the words name a session only as their subject, or name no address", () => {
		expect(
			servesCell("Replay How Reviewing Session Z9W5TC Watched a Change"),
		).toBeUndefined();
		expect(servesCell("A page for session review, asked by person")).toBe(
			undefined,
		);
		expect(servesCell("as one lane of a study the person asked for")).toBe(
			undefined,
		);
	});
});

describe("what a node is asked of a session's start", () => {
	const asked = (said: NodeSaid) => {
		let asks = 0;
		const ask = async () => {
			asks += 1;
			return typeof said === "object" ? said : { cell: false };
		};
		return { ask, asks: () => asks };
	};

	it("is nothing on a machine with no node", async () => {
		const { ask, asks } = asked(NAMES_A_CELL);

		expect(await nodeSaid("nobody", true, undefined, ask)).toBeUndefined();
		expect(asks()).toBe(0);
	});

	it("is asked only of a record that names nobody or is read by its split, by a session of the hypha's own", async () => {
		const { ask, asks } = asked(NAMES_A_CELL);

		expect(await nodeSaid("cell", true, "/run/node.sock", ask)).toBe("unasked");
		expect(await nodeSaid("person", true, "/run/node.sock", ask)).toBe(
			"unasked",
		);
		expect(await nodeSaid("nobody", false, "/run/node.sock", ask)).toBe(
			"unasked",
		);
		expect(asks()).toBe(0);
		expect(await nodeSaid("nobody", true, "/run/node.sock", ask)).toEqual(
			NAMES_A_CELL,
		);
		expect(await nodeSaid("split", true, "/run/node.sock", ask)).toEqual(
			NAMES_A_CELL,
		);
		expect(asks()).toBe(2);
	});
});

describe("the named asker's yes by address", () => {
	const message = (over: Partial<Message>): Message => ({
		v: 1,
		id: "1797400000001-aaaa0001",
		at: "2026-12-18T03:00:00.000Z",
		from: "SKIFF1",
		to: ["@HARBOR"],
		intent: "question",
		text: "Did you ask for this hypha's work?",
		pid: 1,
		...over,
	});
	const QUESTION = message({});
	const answer = (over: Partial<Message>) =>
		message({
			id: "1797400000002-bbbb0002",
			from: "HARBOR",
			to: ["@SKIFF1"],
			intent: "fyi",
			text: "Yes, I asked for it.",
			re: QUESTION.id,
			...over,
		});

	it("is that cell's answer, opening with yes, under a question the session put", () => {
		const yes = askerSaidYes([QUESTION, answer({})], "HARBOR", ["SKIFF1"]);

		expect(yes, "the asker's yes was not read").toBe(true);
	});

	it("is read through every address the asker goes by", () => {
		const aliases = (address: string) =>
			address === "HARBOR" ? ["HARBOR", "QUAY77"] : [address];

		const yes = askerSaidYes(
			[QUESTION, answer({ from: "QUAY77" })],
			"HARBOR",
			["SKIFF1"],
			aliases,
		);

		expect(yes, "a yes from its other address was not read").toBe(true);
	});

	it("is no other cell's yes, no answer that says no, and no yes under a question it never put", () => {
		const no = answer({ text: "No: that work is the person's." });
		const others = answer({ from: "TERN22" });
		const elsewhere = answer({ re: "1797400000009-cccc0009" });
		const proposal = answer({ proposes: true });

		for (const said of [no, others, elsewhere, proposal]) {
			const yes = askerSaidYes([QUESTION, said], "HARBOR", ["SKIFF1"]);

			expect(yes, `«${said.text}» from ${said.from} read as a yes`).toBe(false);
		}
	});

	it("is never the session's own yes to itself", () => {
		const own = answer({ from: "SKIFF1" });

		const yes = askerSaidYes([QUESTION, own], "SKIFF1", ["SKIFF1"]);

		expect(yes, "its own yes freed it").toBe(false);
	});
});
