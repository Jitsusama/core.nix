/**
 * Hearers: the peers a message's id names as the only ones it
 * concerns, how they ride in it, and when a sender may name them.
 */
import { describe, expect, it } from "vitest";
import { ALL, homeOf } from "../../../lib/mesh/group.ts";
import {
	hearersFor,
	hearersOf,
	MOST_HEARERS,
	namesOneOf,
	shortOf,
	tailNaming,
} from "../../../lib/mesh/hearers.ts";
import type { Draft, Message } from "../../../lib/mesh/message.ts";
import { isBareId } from "../../../lib/mesh/worker-said.ts";

const draft = (over: Partial<Draft> = {}): Draft => ({
	from: "WCJQSG",
	to: [homeOf("LUQ49E")],
	intent: "fyi",
	text: "the build is green",
	pid: 7,
	...over,
});

const kept = (id: string, over: Partial<Message> = {}): Message => ({
	v: 1,
	id,
	at: "2026-10-22T04:00:00.000Z",
	from: "LUQ49E",
	to: [homeOf("WCJQSG")],
	intent: "question",
	text: "is the build green?",
	pid: 8,
	...over,
});

/** A mesh holding these messages, read by id. */
function holding(...messages: Message[]) {
	const byId = new Map(messages.map((one) => [one.id, one]));
	return (id: string) => byId.get(id);
}

const nothing = holding();

describe("an id's last part", () => {
	it("names its hearers before its eight hex digits, and gives them back", () => {
		const tail = tailNaming(["LUQ49E", "4U90K6"], "0a1b2c3d");

		expect(tail).toBe("LUQ49Et4U90K6t0a1b2c3d");
		expect(hearersOf(`1800000000000-WCJQSG-7-${tail}`)).toEqual([
			"LUQ49E",
			"4U90K6",
		]);
	});

	it("names nobody as every id did before, which is anyone's to read", () => {
		expect(tailNaming([], "0a1b2c3d")).toBe("0a1b2c3d");
		expect(hearersOf("1800000000000-WCJQSG-7-0a1b2c3d")).toBeUndefined();
		// A node's own line, a test's short tail and a tail of other letters.
		for (const id of [
			"1800000000000-mycelium@kestrel-4242-0000ab12",
			"17-7WRKR1-42-ab1",
			"1800000000000-WCJQSG-7-LUQ49Etzzzzzzzz",
			"1800000000000-WCJQSG-7-luq49et0a1b2c3d",
			"1800000000000-WCJQSG-7-t0a1b2c3d",
		]) {
			expect(hearersOf(id), id).toBeUndefined();
		}
	});

	it("names nobody rather than hearers it could not give back", () => {
		const many = Array.from({ length: MOST_HEARERS + 1 }, (_, n) => `PEER${n}`);

		expect(tailNaming(many, "0a1b2c3d"), "too many").toBe("0a1b2c3d");
		expect(tailNaming(["luq49e"], "0a1b2c3d"), "small letters").toBe(
			"0a1b2c3d",
		);
		expect(tailNaming(["#repo/core"], "0a1b2c3d"), "a group").toBe("0a1b2c3d");
		expect(tailNaming(["A".repeat(80)], "0a1b2c3d"), "too long").toBe(
			"0a1b2c3d",
		);
	});

	// What a node and a session on an older harness hold an id to before
	// they keep its file (mycelium's id_parts, worker-said.ts).
	it("stays letters and digits alone, as a node and an older session take one", () => {
		const id = `1800000000000-WCJQSG-7-${tailNaming(["LUQ49E", "4U90K6"], "0a1b2c3d")}`;

		expect(isBareId(id), id).toBe(true);
		// As the harness before this one held it, written out here so the
		// older shape stands whatever this tree's own check becomes.
		expect(id, "an older session's check").toMatch(
			/^\d{1,16}-[A-Za-z0-9]+-\d+-[A-Za-z0-9]+$/,
		);
		expect(id.slice(-8), "what a text names it by").toBe("0a1b2c3d");
	});

	it("is shortened to its eight hex digits, or to all of it where it names nobody", () => {
		expect(shortOf("1800000000000-WCJQSG-7-LUQ49Et0a1b2c3d")).toBe("0a1b2c3d");
		expect(shortOf("1800000000000-WCJQSG-7-0a1b2c3d")).toBe("0a1b2c3d");
		expect(shortOf("17-7WRKR1-42-ab1")).toBe("ab1");
	});
});

describe("whether a peer is among an id's hearers", () => {
	it("is so for its own home, and for a home it follows", () => {
		expect(namesOneOf(["LUQ49E"], [homeOf("LUQ49E")]), "its own").toBe(true);
		expect(
			namesOneOf(["4U90K6", "LUQ49E"], ["#harness", "@LUQ49E"]),
			"one it follows",
		).toBe(true);
	});

	it("is not so for any other peer, whatever groups it is in", () => {
		expect(
			namesOneOf(["LUQ49E"], [homeOf("4U90K6"), "#harness"]),
			"another peer",
		).toBe(false);
		expect(namesOneOf(["LUQ49E"], []), "a peer in no group").toBe(false);
	});
});

describe("the hearers a sender names", () => {
	it("are the addresses a message went to, when it went to addresses alone", () => {
		expect(hearersFor(draft(), nothing)).toEqual(["LUQ49E"]);
		expect(
			hearersFor(
				draft({ intent: "question", to: ["@LUQ49E", "@4U90K6"] }),
				nothing,
			),
		).toEqual(["LUQ49E", "4U90K6"]);
	});

	it("are nobody for a message to a group, whose members each reader says", () => {
		for (const to of [
			["#repo/core"],
			["@LUQ49E", "#harness"],
			[ALL],
			["@luq49e"],
			[],
		]) {
			expect(hearersFor(draft({ to }), nothing), to.join()).toEqual([]);
		}
	});

	it("are nobody for a hold, its end, a replacement or an ask's record", () => {
		const asked = kept("1-LUQ49E-8-aaaaaaaa");
		const read = holding(asked);

		expect(hearersFor(draft({ intent: "hold" }), read)).toEqual([]);
		expect(hearersFor(draft({ re: asked.id, endsHold: true }), read)).toEqual(
			[],
		);
		expect(hearersFor(draft({ supersedes: asked.id }), read)).toEqual([]);
		expect(hearersFor(draft({ omni: { ask: { id: "ask-1" } } }), read)).toEqual(
			[],
		);
	});

	it("are, for an answer, also whoever its question reached and its asker", () => {
		const asked = kept("1-LUQ49E-8-aaaaaaaa", { to: ["@WCJQSG", "@4U90K6"] });

		expect(hearersFor(draft({ re: asked.id }), holding(asked))).toEqual([
			"LUQ49E",
			"WCJQSG",
			"4U90K6",
		]);
	});

	it("are nobody for an answer to what can't be read, a hold, a proposal or a group's question", () => {
		const hold = kept("1-LUQ49E-8-aaaaaaaa", { intent: "hold" });
		const proposal = kept("2-LUQ49E-8-bbbbbbbb", {
			re: "1-4U90K6-9-cccccccc",
			proposes: true,
		});
		const toGroup = kept("3-LUQ49E-8-dddddddd", { to: ["#harness"] });
		const fromNode = kept("4-mycelium@kestrel-8-eeeeeeee", {
			from: "mycelium@kestrel",
		});
		const read = holding(hold, proposal, toGroup, fromNode);

		expect(hearersFor(draft({ re: "9-GONE-1-ffffffff" }), read)).toEqual([]);
		for (const one of [hold, proposal, toGroup, fromNode]) {
			expect(hearersFor(draft({ re: one.id }), read), one.id).toEqual([]);
		}
	});

	it("are nobody once they are more than an id names", () => {
		const to = Array.from({ length: MOST_HEARERS + 1 }, (_, n) =>
			homeOf(`PEER${n}`),
		);

		expect(hearersFor(draft({ to }), nothing)).toEqual([]);
		expect(hearersFor(draft({ to: to.slice(1) }), nothing)).toHaveLength(
			MOST_HEARERS,
		);
	});
});
