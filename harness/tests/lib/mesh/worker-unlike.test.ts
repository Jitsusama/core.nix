/**
 * What this harness refuses a session because its machine is a cloud
 * room: how a node's answer to one said reads, what a link keeps of
 * the answers, and when a worker's link writes one to its node.
 */

import { describe, expect, it } from "vitest";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	countUnlike,
	createUnlikeSayer,
	UNLIKE_KINDS,
	type UnlikeKind,
	unlikeAnswered,
	unlikeSaidBy,
} from "../../../lib/mesh/worker-unlike.ts";
import { installTestHost } from "../../support/session-host.ts";
import { quietFor, until } from "../../support/until.ts";
import {
	type Answer,
	agreed,
	answersRead,
	link,
	linked,
	type Node,
	node,
	presence,
	useStandInNode,
} from "../../support/worker-node.ts";

const COUNTED = '{"Ok":{"Counted":{"kind":"harness:git"}}}';
const PAST = '{"Ok":{"Uncounted":{"kind":"harness:git","most":2}}}';
const FROM_BEFORE =
	'{"Err":"not an ask of the worker socket: unknown variant `Unlike`"}';

/** One UTC day, in milliseconds. */
const DAY_MS = 86_400_000;

useStandInNode();

/** The node as agreed, answering each kind said in turn as `answers` say. */
const counting = (...answers: string[]): Answer => {
	let nth = 0;
	return (asked, on) => {
		if (!("Unlike" in asked)) return agreed()(asked, on);
		nth += 1;
		return [answers[Math.min(nth, answers.length) - 1] ?? COUNTED];
	};
};

/** Every kind the stand-in node was told, in order, whole as it was said. */
const told = (held: Node): unknown[] =>
	held.connections.flatMap((on) =>
		on.said.filter(
			(said) => typeof said === "object" && said !== null && "Unlike" in said,
		),
	);

/**
 * A link whose presence its node holds, that node, and a wait for
 * every answer so far to be read.
 */
async function holding(
	answer: Answer,
): Promise<{ held: Node; answered: () => Promise<void> }> {
	const held = await node(answer);
	const session = linked();
	link?.present(presence());
	// The watch opens once the presence is taken.
	await until("the watch opens", () => held.connections.length === 2);
	return { held, answered: () => answersRead(session) };
}

describe("a node's answer to a refusal a harness said", () => {
	it.each([
		["one counted", COUNTED, "counted"],
		["one past the day's count", PAST, "uncounted"],
		["a node from before the ask", FROM_BEFORE, "untaken"],
		["another refusal", '{"Err":"no presence is held"}', "counted"],
		["a line that doesn't read", '{"Ok":{"Unc', "counted"],
		["no record at all", '"Uncounted"', "counted"],
	])("reads %s", (_, line, answer) => {
		expect(unlikeAnswered(line)).toBe(answer);
	});
});

describe("what a link keeps of the kinds it says", () => {
	it("says no more of a kind the node is past counting, until the day after", () => {
		let now = 5 * DAY_MS;
		const sayer = createUnlikeSayer(() => now);

		sayer.answered("harness:git", PAST);

		expect(sayer.says("harness:git"), "that day").toBe(false);
		expect(sayer.says("harness:spawn"), "another kind").toBe(true);
		now += DAY_MS - 1;
		expect(sayer.says("harness:git"), "to the day's end").toBe(false);
		now += 1;
		expect(sayer.says("harness:git"), "the day after").toBe(true);
	});

	it("says nothing to a node from before the ask, and anew to the next it reaches", () => {
		const sayer = createUnlikeSayer();

		sayer.answered("harness:git", FROM_BEFORE);

		expect(UNLIKE_KINDS.map((kind) => sayer.says(kind))).toEqual(
			UNLIKE_KINDS.map(() => false),
		);
		sayer.dropped();
		expect(sayer.says("harness:git"), "once the connection drops").toBe(true);
	});
});

describe("who carries a kind in a host of many conversations", () => {
	it("is each conversation's own, and nobody where the host names none", () => {
		const host = installTestHost();
		try {
			const a: UnlikeKind[] = [];
			const b: UnlikeKind[] = [];
			withSession("a", () => unlikeSaidBy((kind) => void a.push(kind)));
			withSession("b", () => unlikeSaidBy((kind) => void b.push(kind)));

			withSession("a", () => countUnlike("harness:git"));
			withSession("b", () => countUnlike("harness:reload"));

			expect(
				() => countUnlike("harness:spawn"),
				"said where no conversation is named",
			).not.toThrow();
			expect(
				() => unlikeSaidBy(undefined),
				"a link closed where none is named",
			).not.toThrow();
			expect([a, b]).toEqual([["harness:git"], ["harness:reload"]]);
		} finally {
			host.dispose();
		}
	});
});

describe("a worker's link saying a refusal its harness made", () => {
	it("writes the kind's name alone, on the connection that holds its presence", async () => {
		const { held } = await holding(counting());

		countUnlike("harness:spawn");
		await until("the node is told", () => told(held).length === 1);

		expect(told(held)).toEqual([{ Unlike: { kind: "harness:spawn" } }]);
		expect(
			held.connections[0]?.said.some((said) => told(held).includes(said)),
			"on the presence's connection",
		).toBe(true);
	});

	it("says nothing with no link open, or before the node holds its presence", async () => {
		expect(() => countUnlike("harness:git"), "no link").not.toThrow();
		const held = await node((asked, on) =>
			"Presence" in asked
				? ['{"Err":"another session answers to KP0L6A"}']
				: counting()(asked, on),
		);
		const session = linked();
		link?.present(presence());
		await until("the presence is refused", () => session.refused.length > 0);

		countUnlike("harness:git");
		await quietFor(10);

		expect(told(held)).toEqual([]);
	});

	it("says no more of a kind once the node answers it is past its count", async () => {
		const { held, answered } = await holding(counting(COUNTED, PAST));

		countUnlike("harness:git");
		countUnlike("harness:git");
		await answered();
		countUnlike("harness:git");
		countUnlike("harness:reload");
		await answered();

		expect(told(held)).toEqual([
			{ Unlike: { kind: "harness:git" } },
			{ Unlike: { kind: "harness:git" } },
			{ Unlike: { kind: "harness:reload" } },
		]);
	});

	it("says no more to a node from before the ask", async () => {
		const { held, answered } = await holding(counting(FROM_BEFORE));

		countUnlike("harness:git");
		await answered();
		countUnlike("harness:git");
		countUnlike("harness:spawn");
		await answered();

		expect(told(held)).toEqual([{ Unlike: { kind: "harness:git" } }]);
	});

	it("says nothing once its link is closed", async () => {
		const { held } = await holding(counting());

		link?.close();
		countUnlike("harness:git");
		await quietFor(10);

		expect(told(held)).toEqual([]);
	});
});
