/**
 * A close asked of the machine that keeps the hypha, by its node's
 * act: what is asked, with nothing in it of who asks, and what each
 * way the ask ends comes to, so a close that was made, one refused
 * there, one whose outcome is not known and one never asked are told
 * apart.
 */

import { describe, expect, it } from "vitest";
import {
	type ActRoad,
	actRoad,
	askedThere,
} from "../../../../../extensions/quest-workflow/verbs/far/close-asked.ts";
import type { NodeRan } from "../../../../../lib/internal/machine/node.ts";
import { SANDBOX_VARIABLE } from "../../../../../lib/internal/sandbox/sandbox.ts";

const QUEST = "QEST-20261218-AVB9W0";
const AUTOLYSE = { id: QUEST, act: "autolyse" } as const;

/** A road that ends each ask as the next of `runs` says, and what it was asked. */
function road(...runs: Partial<NodeRan>[]) {
	const asked: { words: readonly string[]; input: string }[] = [];
	const acts: ActRoad = (words, _signal, input) => {
		asked.push({ words, input });
		const ran = runs[Math.min(asked.length, runs.length) - 1];
		return Promise.resolve({ code: 0, stdout: "", stderr: "", ...ran });
	};
	return { acts, asked };
}

const noWait = () => Promise.resolve();

const ask = (acts: ActRoad, close = AUTOLYSE) =>
	askedThere(acts, "osprey", close, undefined, noWait);

describe("a close asked of the machine that keeps the hypha", () => {
	it("asks that machine's act by name, fed one line that says nothing of who asks", async () => {
		const { acts, asked } = road({
			stdout: '{"did":"autolysed","said":"osprey autolysed it."}\n',
		});

		await askedThere(acts, "osprey", {
			id: QUEST,
			act: "regress",
			reason: "ended",
			dryRun: true,
		});

		expect(asked).toEqual([
			{
				words: ["act", "hypha-close", "--on", "osprey", "--input"],
				input: `{"id":"${QUEST}","act":"regress","reason":"ended","dryRun":true}\n`,
			},
		]);
	});

	it("says what that machine did, in its words", async () => {
		const { acts } = road({
			stdout: '{"did":"autolysed","said":"osprey  autolysed\\nit."}\n',
		});

		expect(await ask(acts)).toEqual({
			answer: { did: "autolysed", said: "osprey autolysed it." },
		});
	});

	it("says that machine's refusal, in its words, without the program's name", async () => {
		const { acts } = road({
			code: 5,
			stderr:
				"pi-hypha-close-at-home: osprey's record names K3STRL as its asker.\n",
		});

		expect(await ask(acts)).toEqual({
			refused: "osprey's record names K3STRL as its asker.",
		});
	});

	it.each([1, 3, 4, 5])(
		"reads the program's own line as a refusal where it ends %i",
		async (code) => {
			const { acts } = road({
				code,
				stderr: "pi-hypha-close-at-home: osprey closes nothing.\n",
			});

			expect(await ask(acts)).toEqual({ refused: "osprey closes nothing." });
		},
	);

	it("does not know whether it closed where the answer was cut", async () => {
		const { acts } = road({ stdout: '{"did":"autolysed","said":"osp' });

		expect(await ask(acts)).toEqual({
			unknown: "its answer did not arrive whole",
		});
	});

	it("does not know whether it closed where the program ended saying nothing of its own", async () => {
		const { acts } = road({ code: 1, stderr: "node: out of memory\n" });

		expect(await ask(acts)).toEqual({
			unknown: "it ended 1 and said nothing this reads",
		});
	});

	it("does not know whether it closed where the ask was stopped", async () => {
		const { acts } = road({ code: null, stderr: "The operation was aborted" });

		expect(await ask(acts)).toEqual({
			unknown: "the ask was stopped before it answered",
		});
	});

	it("asked nothing there where the node began nothing, and says the node's words", async () => {
		const { acts, asked } = road({
			code: 255,
			stderr:
				"mycelium act: osprey declares no act named hypha-close; it declares: page.\n",
		});

		expect(await ask(acts)).toEqual({
			unasked:
				"its node says: osprey declares no act named hypha-close; it declares: page",
		});
		expect(asked).toHaveLength(1);
	});

	it.each([2, 64])(
		"asked nothing there where this machine's mycelium reads no input for an act, ending %i",
		async (code) => {
			const { acts } = road({
				code,
				stderr: "error: unexpected argument '--input' found\n",
			});

			expect(await ask(acts)).toEqual({
				unasked:
					"this machine's mycelium is from before an act could be fed anything",
			});
		},
	);

	it("asked nothing there where no mycelium is found", async () => {
		const { acts } = road({ code: null, stderr: "spawn mycelium ENOENT" });

		expect(await ask(acts)).toEqual({
			unasked: "this session finds no mycelium to ask its node by",
		});
	});

	it("asks again a machine busy with another's close, and says what it then did", async () => {
		const busy = {
			code: 255,
			stderr:
				"mycelium act: osprey runs one hypha-close at a time; ask it again.\n",
		};
		const { acts, asked } = road(busy, busy, {
			stdout: '{"did":"already","said":"osprey holds it as concluded."}\n',
		});

		expect(await ask(acts)).toEqual({
			answer: { did: "already", said: "osprey holds it as concluded." },
		});
		expect(asked).toHaveLength(3);
	});

	it("stops asking a machine that stays busy, having asked nothing of it", async () => {
		const { acts, asked } = road({
			code: 255,
			stderr:
				"mycelium act: osprey runs one hypha-close at a time; ask it again.\n",
		});

		expect(await ask(acts)).toEqual({
			unasked:
				"its node says: osprey runs one hypha-close at a time; ask it again",
		});
		expect(asked).toHaveLength(4);
	});

	it("asks nothing with a reason longer than that machine is fed", async () => {
		const { acts, asked } = road({});

		const ended = await ask(acts, {
			...AUTOLYSE,
			reason: "x".repeat(5000),
		} as typeof AUTOLYSE);

		expect(ended).toEqual({
			unasked: "the reason is longer than that machine is fed",
		});
		expect(asked).toEqual([]);
	});

	it("cuts a line another machine wrote that runs long", async () => {
		const { acts } = road({
			code: 5,
			stderr: `pi-hypha-close-at-home: ${"x".repeat(900)}\n`,
		});

		const ended = await ask(acts);

		expect("refused" in ended && ended.refused).toHaveLength(600);
	});
});

describe("a session's road to its node's acts", () => {
	it("is none for a session fenced strict, which asks its node for no act", () => {
		expect(actRoad({ [SANDBOX_VARIABLE]: "strict" })).toBeUndefined();
	});

	it("is one for a session under any other fence", () => {
		expect(actRoad({ [SANDBOX_VARIABLE]: "fence" })).toBeTypeOf("function");
		expect(actRoad({})).toBeTypeOf("function");
	});
});
