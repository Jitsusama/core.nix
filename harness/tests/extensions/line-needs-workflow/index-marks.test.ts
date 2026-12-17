/**
 * The workflow wired into pi, and the machine's node: a stand-in node
 * hears what a session says and asks of it. The terminal's line alone
 * is said typed, before the judge is asked; a node from before marks
 * is read as that; and a carried line is kept with the node's word, or
 * with none where no node could hold its mark.
 */

import { mkdirSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	fromBeforeMarks,
	keepsMarks,
	type MarkAnswer,
	type MarkingNode,
	markingNode,
} from "../../lib/mesh/support/marking-node.ts";
import {
	answers,
	BEYOND,
	judgeHeld,
	laid,
	QUEST,
	refHere,
	SESSION,
	session,
	WORDS,
} from "./wired.ts";

const { lineNeedText, lineSha } = await import(
	"../../../lib/mesh/line-need.ts"
);
const { readLines } = await import(
	"../../../lib/internal/quest/documents/person-lines.ts"
);
const { thisMachine } = await import(
	"../../../lib/internal/machine/machine.ts"
);

describe("the node's mark of a line", () => {
	const SUM = lineSha(WORDS);
	let node: MarkingNode | undefined;
	afterEach(async () => {
		await node?.close();
		node = undefined;
	});
	/** A node at the machine's worker socket, answering as `answer` says. */
	const serves = async (answer: MarkAnswer) => {
		node = await markingNode(laid("worker.sock"), answer);
		return node;
	};
	/** Every request the node heard, whichever connection it came on. */
	const heard = () => node?.heard.flat() ?? [];
	const held = () => readLines(laid("quests", QUEST)).lines;

	it("is said for a line pi's own terminal gave it, then asked for, before any model is asked", async () => {
		const release = judgeHeld();
		answers["deep-1"] = BEYOND;
		const answer = keepsMarks("tern-1");
		await serves(answer);
		const { typed, marks, put, given, ends } = session({ node: answer });
		const before = Date.now();

		await given(WORDS);
		await vi.waitFor(() => expect(marks).toHaveLength(1));

		expect(put, "no need had gone").toEqual([]);
		expect(typed).toMatchObject([{ session: SESSION, sha: SUM }]);
		const at = typed[0]?.at ?? 0;
		expect(at >= before && at <= Date.now(), "said as it is read").toBe(true);
		expect(heard()).toEqual([{ WasTyped: { sha: SUM, session: SESSION } }]);
		expect(marks).toMatchObject([
			{
				mechanism: "line-mark",
				fired: 1,
				session: SESSION,
				ref: await refHere(WORDS),
			},
		]);
		expect(marks[0]?.ref, "the count holds the plain sum").not.toBe(SUM);
		release();
		await ends();
		expect(put, "and the line is carried as before").toHaveLength(1);
	});

	it("is said and asked at the node's own socket, each on a connection of its own, where the machine names no worker socket", async () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "");
		vi.stubEnv("AGENTS_RUNTIME_DIR", laid("run"));
		mkdirSync(laid("run", "mycelium"), { recursive: true });
		node = await markingNode(
			laid("run", "mycelium", "tern.sock"),
			keepsMarks("tern-1"),
		);
		const { marks, given, ends } = session();

		await given(WORDS);
		await ends();

		expect(node.heard).toMatchObject([
			[{ Typed: { session: SESSION, sha: SUM } }],
			[{ WasTyped: { sha: SUM, session: SESSION } }],
		]);
		expect(marks).toMatchObject([{ fired: 1, ref: await refHere(WORDS) }]);
	});

	it.each([
		["a script driving pi over RPC, or a host's prompt", "rpc"],
		["an extension, as an inbox steer is", "extension"],
	])("is never said for a line %s handed pi", async (_what, source) => {
		const answer = keepsMarks("tern-1");
		await serves(answer);
		const { typed, marks, given, ends } = session({ node: answer });

		await given(WORDS, source);
		await ends();

		expect(typed).toEqual([]);
		expect(heard(), "the node is still asked").toEqual([
			{ WasTyped: { sha: SUM, session: SESSION } },
		]);
		expect(marks).toMatchObject([
			{
				fired: 0,
				ref: await refHere(WORDS),
				why: "the node holds no mark of it",
			},
		]);
	});

	it("is said once for a line typed once, though the same words are then read from elsewhere", async () => {
		const answer = keepsMarks("tern-1");
		await serves(answer);
		const { typed, given, reads, ends } = session({ node: answer });

		await given(WORDS);
		await reads(WORDS);
		await ends();

		expect(typed).toHaveLength(1);
	});

	it("from a node before marks is read as that, said to the session once, and the line carried as before", async () => {
		answers["deep-1"] = BEYOND;
		await serves(fromBeforeMarks);
		const { pi, marks, put, given, ends } = session({ node: fromBeforeMarks });

		await given(WORDS);
		await given("and it has to start the cell itself");
		await ends();

		expect(put).toHaveLength(2);
		expect(marks).toMatchObject([
			{ fired: 0, why: "the node is from before it kept marks" },
			{ fired: 0, why: "the node is from before it kept marks" },
		]);
		const said = pi.recorded.sentWith.filter(
			({ message }) => message.customType === "line-node-older",
		);
		expect(said).toMatchObject([{ options: { triggerTurn: false } }]);
		expect(String(said[0]?.message.content)).toContain(
			"from before nodes kept marks of typed lines",
		);
	});

	describe("asked by the session a carried line reaches", () => {
		/** A line typed to another session on `machine`, as the mesh hands it over. */
		const carriedFrom = (machine: string) =>
			`Mesh message [5ebf6e0d] (finding) from T3RN01 to need:\n${lineNeedText({
				at: "2026-12-16T04:00:00.000Z",
				session: "session-b",
				address: "T3RN01",
				machine,
				how: "typed",
				words: WORDS,
			})}`;

		it("is kept beside the line where the line was typed on this machine and the node holds its mark", async () => {
			const answer = keepsMarks(thisMachine());
			const at = Date.parse("2026-12-16T04:00:00.400Z");
			answer({ Typed: { session: "session-b", sha: SUM, at } });
			await serves(answer);
			const { reads, ends } = session();

			await reads(carriedFrom(thisMachine()), "custom");
			await ends();

			expect(heard()).toEqual([
				{ WasTyped: { sha: SUM, session: "session-b" } },
			]);
			expect(held()).toMatchObject([
				{
					words: WORDS,
					node: {
						kind: "marked",
						mark: { at, session: "session-b", machine: thisMachine() },
					},
				},
			]);
		});

		it("is kept as the node not vouching where it holds no mark of the line", async () => {
			await serves(keepsMarks(thisMachine()));
			const { reads, ends } = session();

			await reads(carriedFrom(thisMachine()), "custom");
			await ends();

			expect(held()).toMatchObject([
				{
					words: WORDS,
					node: { kind: "unvouched", why: "the node holds no mark of it" },
				},
			]);
		});

		it("is never asked of a line typed on another machine, which is kept as that", async () => {
			await serves(keepsMarks(thisMachine()));
			const { reads } = session();

			await reads(carriedFrom("osprey"), "custom");

			expect(held()).toMatchObject([
				{ words: WORDS, node: { kind: "elsewhere", machine: "osprey" } },
			]);
			expect(heard(), "a node asks no other machine").toEqual([]);
		});

		it("is never asked of a line said into the void on this machine, which is kept with no word of a node", async () => {
			await serves(keepsMarks(thisMachine()));
			const { reads, ends } = session();
			const said = lineNeedText({
				at: "2026-12-16T04:00:00.000Z",
				machine: thisMachine(),
				how: "void",
				words: WORDS,
			});

			await reads(
				`Mesh message [5ebf6e0d] (finding) from T3RN01 to need:\n${said}`,
				"custom",
			);
			await ends();

			expect(held()).toMatchObject([{ words: WORDS, how: "void" }]);
			expect(held()[0]?.node, "a node's word of it").toBeUndefined();
			expect(heard(), "it was typed to no session").toEqual([]);
		});
	});

	it("is kept beside a line that stays with the session it was typed to", async () => {
		answers["deep-1"] = '{"beyond": false, "about": ""}';
		const answer = keepsMarks("tern-1");
		await serves(answer);
		const { given, ends } = session({ node: answer });

		await given(WORDS);
		await ends();

		expect(held()).toMatchObject([
			{ words: WORDS, came: "within", node: { kind: "marked" } },
		]);
	});
});
