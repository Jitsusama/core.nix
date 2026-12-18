/**
 * mesh_sprout says the address of the session it starts in the answer
 * that says the start began, where the id it minted for that
 * session's hypha went with the ask.
 *
 * The person, 9 December 2026: "please give me the cell id of the
 * cell created so i can follow along". A cell's address is its
 * hypha's tag, so a start that names the id its hypha is made under
 * says the address at once, as what the cell will stand as: the
 * node's finding, once the session stands, is still the proof. Where
 * the id went nowhere the answer says as before that the address
 * follows: a node or a mycelium from before the word, an ask again
 * under a name, which may join a start begun under another id, and
 * words past what a seed holds, whose id goes with the seed.
 */

import { describe, expect, it } from "vitest";
import {
	type Seat,
	sproutFrom,
} from "../../../extensions/mesh-workflow/tools/sprout.ts";
import type { Ran } from "../../../lib/mesh/sprout.ts";
import { inTurn, STARTED } from "../../lib/mesh/support/sprout.ts";

const ID = "QEST-20261217-0SPREY";

/** A session at its own node, whose seat mints the id. */
const seat: Seat = { worker: false, mints: () => ID };

/** A worker's session, which names each start and mints its id. */
const worker: Seat = { ...seat, worker: true, name: () => "sprout-17-4bca" };

const started: Ran = { code: 0, stdout: STARTED, stderr: "" };

/** What a worker's sprout answers: the lane's hold and its machine. */
const sprouted: Ran = {
	code: 0,
	stdout: JSON.stringify({
		Ok: { Sprouted: { held: "221afaaf", machine: "skiff" } },
	}),
	stderr: "",
};

/** What mycelium says as it asks a node from before the key once more. */
const NODE_BEFORE =
	"mycelium sprout: the node here is from before a sprout said the id its hypha is made under, so it is asked once more without it: its session makes that hypha under an id of its own\n";

/** How a mycelium from before the flag refused it on 17 December 2026. */
const older: Ran = {
	code: 64,
	stdout: "",
	stderr:
		"\u2715 unexpected argument '--quest-as' found tip: a similar argument exists: '--quest'\n  try  mycelium sprout --help\n",
};

/** The address said, as what the cell will stand as, and its proof. */
const SAID =
	"Its address will be 0SPREY, unless its session joins a live hypha or makes its own under another id. Where the node sends it, a finding still comes to this session once the new session stands, opening with the address it stands as. Where the person asked for this start, tell them in this reply that it will stand as 0SPREY; where the finding names another address, say that one to them in the reply that reads it.";

/** That the address is not in the answer, as every answer said before. */
const FOLLOWS =
	"Its address is not in this answer: where the node sends it, a finding that opens with the address comes to this session once the new session stands. Where the person asked for this start, tell them in this reply that its address follows, and say it to them in the reply that reads that finding.";

/** The words of an answer. */
const said = (answer: { content: readonly { text: string }[] }): string =>
	answer.content.map((part) => part.text).join("");

/** Whether each run was asked with the id. */
const named = (asked: readonly { args: readonly string[] }[]): boolean[] =>
	asked.map((one) => one.args.includes(`--quest-as=${ID}`));

/** Sprouts `params` from `at`, answered by each of `rans` in turn. */
async function sprouting(
	rans: readonly Ran[],
	params: Parameters<typeof sproutFrom>[0] = { words: "tea" },
	at: Seat = seat,
) {
	const { run, asked } = inTurn(rans);
	const answer = await sproutFrom(
		params,
		"/work",
		"42P0R4",
		run,
		undefined,
		at,
	);
	return { text: said(answer), asked };
}

describe("the address mesh_sprout says of the session it starts", () => {
	it("is said at once where mycelium and its node took the id", async () => {
		const { text, asked } = await sprouting([started], {
			words: "tea",
			machine: "skiff",
		});

		expect(named(asked)).toEqual([true]);
		expect(text).toContain(SAID);
		expect(text).not.toContain("not in this answer");
		expect(text, "the command that joins it stays last").toMatch(
			/with: mycelium attach 01JHELD$/u,
		);
	});

	it("follows in a finding where mycelium asked its node once more without the id", async () => {
		const { text, asked } = await sprouting(
			[{ ...started, stderr: NODE_BEFORE }],
			{ words: "tea", machine: "skiff" },
		);

		expect(named(asked)).toEqual([true]);
		expect(text).toContain(FOLLOWS);
		expect(text).not.toContain("0SPREY");
	});

	it("follows in a finding where this machine's mycelium knows no such flag", async () => {
		const { text, asked } = await sprouting([older, started], {
			words: "tea",
			machine: "skiff",
		});

		expect(named(asked), "asked with the id, then as before").toEqual([
			true,
			false,
		]);
		expect(text).toMatch(/^Sprouted on skiff in /u);
		expect(text).toContain(FOLLOWS);
		expect(text).not.toContain("0SPREY");
	});

	// The start it joins may have begun under the id of an earlier ask.
	it("is neither minted nor said where the call asks again under a name", async () => {
		const { text, asked } = await sprouting([started], {
			words: "tea",
			machine: "skiff",
			name: "sprout-9-aaaa",
		});

		expect(named(asked)).toEqual([false]);
		expect(text).toContain(FOLLOWS);
	});

	// A node leaves the seed out past 16384 units, and the id with it.
	it("is neither minted nor said where the words run past what a seed holds", async () => {
		const most = await sprouting(
			[started],
			{ words: "w".repeat(16_384), machine: "skiff" },
			worker,
		);
		const past = await sprouting(
			[started],
			{ words: "w".repeat(16_385), machine: "skiff" },
			worker,
		);

		expect(named(most.asked)).toEqual([true]);
		expect(most.text).toContain(SAID);
		expect(named(past.asked)).toEqual([false]);
		expect(past.text).toContain(FOLLOWS);
	});

	// A person's machine's node may be from before a seed held a
	// brief: it leaves out the seed past 4000 units, and the id with it.
	it("is neither minted nor said at a node's own socket for words past what a node from before a brief's bound holds", async () => {
		const most = await sprouting([started], {
			words: "w".repeat(4000),
			machine: "skiff",
		});
		const past = await sprouting([started], {
			words: "w".repeat(4001),
			machine: "skiff",
		});

		expect(named(most.asked)).toEqual([true]);
		expect(most.text).toContain(SAID);
		expect(named(past.asked)).toEqual([false]);
		expect(past.text).toContain(FOLLOWS);
	});

	it("is said of a start placed as plain work after no cloud machine took it", async () => {
		const { text, asked } = await sprouting([
			{
				code: 1,
				stdout: `${JSON.stringify({ Err: "no machine takes it" })}\n`,
				stderr: "",
			},
			started,
		]);

		expect(named(asked), "one id for the one start").toEqual([true, true]);
		expect(text).toContain(SAID);
	});

	// A link past what a session's reader takes drops its seed whole.
	it("is neither minted nor said where the words are a link too long to be read", async () => {
		const { text, asked } = await sprouting([started], {
			words: `https://tern.example/${"a".repeat(1980)}`,
			machine: "skiff",
		});

		expect(named(asked)).toEqual([false]);
		expect(text).toContain(FOLLOWS);
	});

	it("follows in a finding of a lane whose node was asked once more without the id", async () => {
		const { text, asked } = await sprouting(
			[{ ...sprouted, stderr: NODE_BEFORE }],
			{ words: "tea", machine: "skiff" },
			worker,
		);

		expect(named(asked)).toEqual([true]);
		expect(text.slice(-FOLLOWS.length)).toBe(FOLLOWS);
	});

	it("is said of a lane begun beside a worker's machine", async () => {
		const { text, asked } = await sprouting(
			[sprouted],
			{ words: "tea", machine: "skiff" },
			worker,
		);

		expect(named(asked)).toEqual([true]);
		expect(text).toMatch(
			/^Sprouted on skiff, held there as 221afaaf: a lane of its own starts on the work, /u,
		);
		expect(text.slice(-SAID.length)).toBe(SAID);
	});

	it("is said of a lane that was asked, which it is no proof runs", async () => {
		const { text } = await sprouting([sprouted], { words: "tea" }, worker);

		expect(text).toMatch(
			/^Asked on skiff, held there as 221afaaf: .* so this says it was asked, not that it runs\. The node tells this session in a finding if it ends at once\. /u,
		);
		expect(text.slice(-SAID.length)).toBe(SAID);
	});

	it("is not said where nothing started", async () => {
		const { text } = await sprouting(
			[
				{
					code: 1,
					stdout: `${JSON.stringify({ Err: "skiff is full" })}\n`,
					stderr: "",
				},
			],
			{ words: "tea", machine: "skiff" },
		);

		expect(text).toMatch(/^⊘ Nothing was sprouted: /u);
		expect(text).not.toMatch(/address|0SPREY/u);
	});

	it("is not minted from a seat that mints none", async () => {
		const { text, asked } = await sprouting(
			[started],
			{ words: "tea", machine: "skiff" },
			{ worker: false },
		);

		expect(asked[0]?.args.join(" ")).not.toMatch(/--quest-as/u);
		expect(text).toContain(FOLLOWS);
	});
});
