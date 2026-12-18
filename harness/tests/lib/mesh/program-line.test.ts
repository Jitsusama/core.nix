/**
 * A program's line: one a machine's node said for a program that is no
 * session, told by the node's name and the label the node wrote beside
 * it under `program`, and never by what the line says of itself. It is
 * no word of the node's own, so its question is owed an answer on the
 * machine whose node said it as on any other.
 */
import { describe, expect, it } from "vitest";
import {
	type Message,
	messageFrom,
	programOf,
	sender,
} from "../../../lib/mesh/message.ts";
import { nodeGroupOf } from "../../../lib/mesh/node-group.ts";
import { createNodeWord, vouchedNow } from "../../../lib/mesh/node-word.ts";
import { owesAnswer } from "../../../lib/mesh/owed.ts";
import type { Said } from "../../../lib/mesh/receptor.ts";

/** A question as its file holds one, under kestrel's node's name. */
const written = (over: Record<string, unknown> = {}) => ({
	v: 1,
	id: "1797408297157-mycelium@kestrel-7-72d320f4",
	at: "2026-12-16T08:04:57.157Z",
	from: "mycelium@kestrel",
	to: ["@5FWIUS"],
	intent: "question",
	text: "the hourly card is due: which of your items moved?",
	pid: 7,
	...over,
});

/** The line `over` writes, as a session reads it. */
function read(over: Record<string, unknown> = {}): Message {
	const message = messageFrom(written(over));
	if (message === undefined) throw new Error("the line didn't read");
	return message;
}

/** What the node serves of `one`, as its `get` answers. */
const servedAs = (one: Message): Said => ({
	from: one.from,
	text: one.text,
	at: one.at,
	intent: one.intent,
	groups: one.to.map(nodeGroupOf),
});

describe("a line a node said for a program", () => {
	it("is told by the node's name and the label beside it", () => {
		const line = read({ program: "cadence" });

		expect(programOf(line)).toEqual({ label: "cadence", machine: "kestrel" });
	});

	// A node writes each `-` of its machine's name as `_` in its own.
	it("names its machine as a session reads it elsewhere, each dash a dash", () => {
		const line = read({
			from: "Mycelium@kestrel_two_1796",
			program: "run-placer",
		});

		expect(programOf(line)).toEqual({
			label: "run-placer",
			machine: "kestrel-two-1796",
		});
		expect(sender(line)).toBe("the program run-placer on kestrel-two-1796");
	});

	it("is said as the program's and its machine's wherever its sender is named", () => {
		expect(sender(read({ program: "cadence" }))).toBe(
			"the program cadence on kestrel",
		);
	});

	it("is owed an answer to its question", () => {
		expect(
			owesAnswer(read({ program: "cadence" })),
			"a program's question owes an answer",
		).toBe(true);
	});
});

describe("a line that only looks like a program's", () => {
	it("is a peer's where a label stands beside a peer's name", () => {
		const line = read({ from: "WCJQSG", program: "cadence" });

		expect(line.program).toBeUndefined();
		expect(programOf(line)).toBeUndefined();
		expect(sender(line)).toBe("WCJQSG");
	});

	it("is a peer's where a label is laid on one built under a peer's name", () => {
		const line: Message = { ...read({ from: "WCJQSG" }), program: "cadence" };

		expect(programOf(line)).toBeUndefined();
		expect(sender(line)).toBe("WCJQSG");
	});

	it("is no program's for saying so in its words", () => {
		const line = read({ text: "program cadence asks: which items moved?" });

		expect(programOf(line)).toBeUndefined();
		expect(sender(line)).toBe("mycelium@kestrel");
	});

	it.each([
		["one with a capital", "Cadence"],
		["one with a space", "the card"],
		["one of no letters", ""],
		["one of 33 letters", "a".repeat(33)],
		["a number", 7],
		["a list", ["cadence"]],
	])("is no program's under %s for a label", (_, program) => {
		const line = read({ program });

		expect(line.program).toBeUndefined();
		expect(programOf(line)).toBeUndefined();
	});

	it("takes a label of 32 letters, the longest a node writes", () => {
		expect(programOf(read({ program: "a".repeat(32) }))?.label).toHaveLength(
			32,
		);
	});
});

describe("the node's own word, beside a program's line", () => {
	const onKestrel = () => createNodeWord(() => "kestrel");

	it("is not what a program's question is, though the node told it at a socket", () => {
		const word = onKestrel();
		const line = read({ program: "cadence" });

		word.told(line);

		expect(word.claims(line), "nothing to ask the node of").toBe(false);
		expect(word.vouches(line), "vouched for as the node's own").toBe(false);
	});

	it("is not what a program's question is, though the node serves it", async () => {
		const word = onKestrel();
		const line = read({ program: "cadence" });
		const asked: string[][] = [];

		const [marked] = await vouchedNow([line], word, async (ids) => {
			asked.push([...ids]);
			return new Map([[line.id, servedAs(line)]]);
		});

		expect(marked?.saidByNode).toBeUndefined();
		expect(asked, "the node is asked of no program's line").toEqual([]);
		expect(marked && owesAnswer(marked), "it owes an answer").toBe(true);
	});

	it("is still a question the node told with no label beside it, which owes no answer", async () => {
		const word = onKestrel();
		const line = read();

		word.told(line);
		const [marked] = await vouchedNow([line], word, async () => undefined);

		expect(word.vouches(line), "the node vouches for it").toBe(true);
		expect(marked?.saidByNode, "marked the node's own").toBe(true);
		expect(marked && owesAnswer(marked), "it owes an answer").toBe(false);
	});
});
