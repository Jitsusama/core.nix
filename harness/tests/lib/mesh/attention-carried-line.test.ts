/**
 * The attention a line the person typed gets where the harness carried
 * it as a need to one peer: the one finding that starts a turn.
 */
import { describe, expect, it } from "vitest";
import { attend, type Standing } from "../../../lib/mesh/attention.ts";
import type { Message } from "../../../lib/mesh/message.ts";

const carried: Message = {
	v: 1,
	id: "1-2HN63P-1-aaaa",
	at: "2026-12-17T07:32:00.000Z",
	from: "2HN63P",
	to: ["@5GV2AH"],
	text: "A line the person typed asks: does a carry keep its tree?",
	intent: "finding",
	pid: 1,
	bears: "typed-line",
};

const busy: Standing = {
	receiver: {
		addresses: ["5GV2AH", "24B025FE"],
		worksOn: "Carry a Session",
		owns: ["harness", "QEST-20261021-5GV2AH"],
	},
	idle: false,
};

const idle: Standing = { ...busy, idle: true };

const acts = {
	attention: "act",
	why: "a line the person typed, carried as a need",
	carried: true,
};

describe("a line the person typed, carried as a need", () => {
	it("starts an idle peer's turn once the mesh settles, put to it by its address", () => {
		// Neither addressed nor awaited, so damping holds this turn to no
		// hour: the one a finding starts, bounded by what sends it.
		expect(attend(carried, idle)).toEqual(acts);
		expect(
			attend(carried, { ...idle, concern: "other" }),
			"whatever a classifier made of its words",
		).toEqual(acts);
		expect(
			attend(carried, { ...idle, led: true }),
			"from a session it leads too, counted as his line",
		).toEqual(acts);
	});

	it("is a note to a peer mid-run, which reads it before its next step", () => {
		expect(attend(carried, busy)).toEqual({
			attention: "note",
			why: "sent to this peer",
		});
	});

	it("leaves a finding that bears no such line waiting for the next turn", () => {
		const { bears: _, ...plain } = carried;
		expect(attend(plain, idle)).toEqual({
			attention: "note",
			why: "sent to this peer",
		});
	});

	it("starts nothing where it was not put to this peer", () => {
		const group = { ...carried, to: ["#quest/5gv2ah"] };
		expect(
			attend(group, { ...idle, concern: "receiver" }).attention,
			"sent to a group it is in",
		).toBe("note");
		const many = ["@5GV2AH", "@AAAAA1", "@AAAAA2", "@AAAAA3", "@AAAAA4"];
		expect(
			attend({ ...carried, to: [...many, "@AAAAA5"] }, idle).attention,
			"one of a long list of addresses spelled out",
		).toBe("note");
	});

	it("is news that starts nothing, whatever it bears", () => {
		expect(attend({ ...carried, intent: "fyi" }, idle).attention).toBe("note");
	});
});
