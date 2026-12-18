/**
 * The kind of work a sprout hands over, as it is asked for and said
 * back: a call that names none is refused with the call that works,
 * a node from before a kind is told by its own refusal, and the
 * answer says what became of the kind.
 */

import { describe, expect, it } from "vitest";
import { type Ran, sprout, sproutArguments } from "../../../lib/mesh/sprout.ts";
import {
	kindRefused,
	kindUnsaid,
	kindWent,
	nodeTookNoKind,
} from "../../../lib/mesh/sprout-kind.ts";
import { inTurn, STARTED } from "./support/sprout.ts";

/** A sprout that says the kind of work it hands over. */
const FINDING = { words: "why it fell", kind: "find" };

const started: Ran = { code: 0, stdout: `${STARTED}\n`, stderr: "" };

/** The words of `args` that say a kind. */
const kinds = (args: readonly string[] | undefined): string[] =>
	(args ?? []).filter((word) => word.startsWith("--kind"));

/**
 * How a mycelium from before the flag refused it, by the bytes one
 * wrote on 18 December 2026: its own mark and code, and a tip naming
 * a flag it does take.
 */
const drawn: Ran = {
	code: 64,
	stdout: "",
	stderr:
		"\u2715 unexpected argument '--kind' found tip: a similar argument exists: '--in'\n  try  mycelium sprout --help\n",
};

/** How clap's bare refusal says the same. */
const bare: Ran = {
	code: 2,
	stdout: "",
	stderr: "error: unexpected argument '--kind' found\n",
};

/** What mycelium says as it asks a node from before the word once more. */
const NODE_BEFORE =
	"mycelium sprout: the node here is from before a sprout said its kind of work, so it is asked once more without it: its session runs on what its machine starts one on\n";

describe("the kind of work a sprout says", () => {
	it("goes as a flag of its own, joined to its word, and names no model", () => {
		const args = sproutArguments(FINDING);

		expect(args).toEqual([
			"sprout",
			"-o",
			"json",
			"--kind=find",
			"--",
			"why it fell",
		]);
		expect(
			args.filter((word) => word.startsWith("--model")),
			"the model it names",
		).toEqual([]);
		expect(
			kinds(sproutArguments({ words: "tea" })),
			"a start that says none",
		).toEqual([]);
	});

	// A machine's mycelium follows main in its own time, and a start
	// must not fall for a word it could go without.
	it.each([
		["in mycelium's own mark", drawn],
		["as clap says it", bare],
	])(
		"is asked again without, where this machine's mycelium refuses the flag %s",
		async (_how, refusal) => {
			const { run, asked } = inTurn([refusal, started]);

			const answer = await sprout(FINDING, "/", run);

			expect(answer).toMatchObject({ ok: true, kindUnsaid: true });
			expect(asked.map((one) => kinds(one.args))).toEqual([
				["--kind=find"],
				[],
			]);
			expect(asked[1]?.args.at(-1), "the words stay last").toBe("why it fell");
		},
	);

	it("is asked again without it alone, the start's other words standing", async () => {
		const { run, asked } = inTurn([drawn, started]);

		const answer = await sprout({ ...FINDING, behind: true }, "/", run);

		expect(answer).toMatchObject({ ok: true, kindUnsaid: true });
		expect(answer).not.toHaveProperty("behindUnsaid");
		expect(asked[1]?.args).toContain("--behind");
	});

	it("is said unsaid where mycelium asked a node from before it once more", async () => {
		const { run, asked } = inTurn([{ ...started, stderr: NODE_BEFORE }]);

		const answer = await sprout(FINDING, "/", run);

		expect(answer).toMatchObject({ ok: true, kindUnsaid: true });
		expect(asked).toHaveLength(1);
	});

	it("is not asked again where the start failed for another reason", async () => {
		const { run, asked } = inTurn([
			{ code: 1, stdout: "", stderr: "no room takes '--kind' work\n" },
			started,
		]);

		const answer = await sprout(FINDING, "/", run);

		expect(answer.ok, "whether it began").toBe(false);
		expect(asked).toHaveLength(1);
	});

	// The node's own answer, read from what mycelium wrote: the refusal
	// a caller asks again on is the one this reader makes of it.
	it("reads a node's refusal of the field as one that began nothing", async () => {
		const { run } = inTurn([
			{
				code: 1,
				stdout:
					'{"Err":"unknown field `kind`, expected one of `words`, `folder`"}\n',
				stderr: "",
			},
		]);

		const answer = await sprout(FINDING, "/", run);

		expect(nodeTookNoKind(answer), "whether its node took no kind").toBe(true);
	});

	it("says nothing was left out where mycelium and its node take it", async () => {
		const { run } = inTurn([started]);

		expect(await sprout(FINDING, "/", run)).not.toHaveProperty("kindUnsaid");
	});
});

describe("a start that names no kind of work", () => {
	it("is refused with the kinds there are and the call that works", () => {
		expect(kindRefused(undefined, "mesh_sprout"), "none said").toBe(
			"this call names no kind of work, and the kind chooses what the new session runs on. Call mesh_sprout again as it was, with kind set to one of build, study, find, lead, chore, report, list, watch.",
		);
		expect(kindRefused("config", "mesh_sprout"), "a role's own word").toMatch(
			/^this call names a kind that is none, .* kind set to one of build, /u,
		);
	});

	it("is taken where it names one", () => {
		expect(kindRefused("chore", "mesh_sprout")).toBeUndefined();
	});
});

describe("a node from before a sprout said a kind", () => {
	const refusal = "unknown field 'kind', expected one of 'words', 'folder'";

	it("is told by its refusal of the field, which began nothing", () => {
		expect(nodeTookNoKind({ ok: false, reason: refusal }), "its refusal").toBe(
			true,
		);
		expect(
			nodeTookNoKind({ ok: false, reason: "unknown field `kind`" }),
			"as the node writes it",
		).toBe(true);
		expect(
			nodeTookNoKind({ ok: false, reason: "no machine takes it" }),
			"another refusal",
		).toBe(false);
		expect(
			nodeTookNoKind({
				ok: false,
				reason: "unknown field 'model', expected one of 'words', 'kind'",
			}),
			"another field's",
		).toBe(false);
	});

	it("is never read into a start that may have begun", () => {
		expect(
			nodeTookNoKind({ ok: false, reason: refusal, mayLand: true }),
			"a start that may have begun",
		).toBe(false);
	});
});

describe("what a start's answer says of its kind", () => {
	it("says the landing machine chooses, and what a machine from before kinds does", () => {
		expect(kindWent("study")).toBe(
			"Its kind, study, went with it: the machine it lands on starts it on what its own table names for that kind of work, or on what it starts any session on where its harness is from before kinds.",
		);
	});

	it("says a kind that never left, and what the session runs on then", () => {
		expect(kindUnsaid("find")).toBe(
			"Its kind, find, went unsaid: this machine's mycelium or its node is from before a sprout said one, so it was asked saying none and runs on what its machine starts a session on.",
		);
	});
});
