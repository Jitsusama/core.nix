/**
 * A sprout says the asking session's word that the person is behind
 * it, where the session says so, and its answer says where that word
 * never left.
 */

import { describe, expect, it } from "vitest";
import { type Ran, sprout, sproutArguments } from "../../../lib/mesh/sprout.ts";
import { inTurn, STARTED } from "./support/sprout.ts";

/** A sprout of a session the person is behind. */
const BEHIND = { words: "review it", behind: true as const };

const started: Ran = { code: 0, stdout: `${STARTED}\n`, stderr: "" };

/** How clap refuses a flag an older mycelium's sprout doesn't take. */
const unknown = (flag: string): Ran => ({
	code: 2,
	stdout: "",
	stderr: `error: unexpected argument '${flag}' found\n\nUsage: mycelium sprout [OPTIONS] [WORDS]...\n`,
});

/**
 * How mycelium itself refuses one, by the bytes a build wrote on
 * 14 December: its own mark and its own code, where clap's are
 * `error:` and 2. A session whose mycelium was from before the flag
 * was refused every start that day, since only clap's were read. The
 * mark is no part of what is read: a build was read drawing a letter.
 */
const drawn = (flag: string, mark = "\u2715"): Ran => ({
	code: 64,
	stdout: "",
	stderr: `${mark} unexpected argument '${flag}' found tip: to pass '${flag}' as a value, use '-- ${flag}'\n  try  mycelium sprout --help\n`,
});

/** What mycelium says as it asks a node from before the word once more. */
const NODE_BEFORE =
	"mycelium sprout: the node here is from before a sprout said the person is behind it, so it is asked once more without it: the lane is told nothing of who is behind it\n";

describe("a sprout's word that the person is behind its asker", () => {
	it("goes as a flag of its own, ahead of the words", () => {
		expect(sproutArguments(BEHIND)).toEqual([
			"sprout",
			"-o",
			"json",
			"--behind",
			"--",
			"review it",
		]);
	});

	it("is left out where the session says nothing of who is behind it", () => {
		expect(sproutArguments({ words: "review it" })).not.toContain("--behind");
	});

	// A machine whose mycelium is from before the flag would refuse
	// every start a session the person is behind made.
	it("is asked again without, where this machine's mycelium takes no such flag", async () => {
		const { run, asked } = inTurn([unknown("--behind"), started]);

		const answer = await sprout(BEHIND, "/", run);

		expect(answer).toMatchObject({ ok: true, behindUnsaid: true });
		expect(asked.map((one) => one.args.includes("--behind"))).toEqual([
			true,
			false,
		]);
		expect(asked[1]?.args.at(-1)).toBe("review it");
	});

	it.each([
		["as mycelium draws it", drawn("--behind")],
		["drawn with a plain letter for its mark", drawn("--behind", "x")],
		["drawn in a colour", drawn("--behind", "\u001b[31m\u2715\u001b[0m")],
	])(
		"is asked again without, where the flag is refused %s",
		async (_how, refusal) => {
			const { run, asked } = inTurn([refusal, started]);

			const answer = await sprout(BEHIND, "/", run);

			expect(answer).toMatchObject({ ok: true, behindUnsaid: true });
			expect(asked.map((one) => one.args.includes("--behind"))).toEqual([
				true,
				false,
			]);
			expect(asked[1]?.args.at(-1)).toBe("review it");
		},
	);

	// Only the parser's own line counts: the same words quoted further
	// in, as a node's refusal might, say nothing of where the ask got.
	it("is asked once where the flag's refusal is not the head of a line", async () => {
		const { run, asked } = inTurn([
			{
				code: 2,
				stdout: "",
				stderr: "the node said: error: unexpected argument '--behind' found\n",
			},
			started,
		]);

		const answer = await sprout(BEHIND, "/", run);

		expect(answer.ok, "the first answer stands").toBe(false);
		expect(asked).toHaveLength(1);
	});

	it.each([
		[
			"the node refused",
			{
				code: 1,
				stdout: '{"Err":"no room takes --behind work"}\n',
				stderr: "",
			},
		],
		[
			"it ended on another flag",
			{
				code: 2,
				stdout: "",
				stderr: "error: unexpected argument '--need' found",
			},
		],
		["mycelium drew another flag's refusal", drawn("--need")],
		["a longer flag was refused", unknown("--behind-it")],
		["mycelium drew a longer flag's refusal", drawn("--behind-it")],
		[
			"the drawn refusal is not the head of a line",
			{
				code: 64,
				stdout: "",
				stderr: `the node said: ${drawn("--behind").stderr}`,
			},
		],
		[
			"the drawn refusal came with another code",
			{ ...drawn("--behind"), code: 1 },
		],
		[
			"it ran past its patience",
			{ code: null, stdout: "", stderr: "", timedOut: true },
		],
	] as const)(
		"is asked once where %s, since the ask may be with the node",
		async (_what, ran) => {
			const { run, asked } = inTurn([ran, started]);

			const answer = await sprout(BEHIND, "/", run);

			expect(answer.ok, "the first answer stands").toBe(false);
			expect(asked).toHaveLength(1);
		},
	);

	it("is asked once where the word was never said, whatever mycelium says of the flag", async () => {
		const { run, asked } = inTurn([unknown("--behind"), started]);

		await sprout({ words: "tea" }, "/", run);

		expect(asked).toHaveLength(1);
	});

	it("is said as left out where mycelium says its node took none of it", async () => {
		const { run, asked } = inTurn([{ ...started, stderr: NODE_BEFORE }]);

		const answer = await sprout(BEHIND, "/", run);

		expect(answer).toMatchObject({ ok: true, behindUnsaid: true });
		expect(asked).toHaveLength(1);
	});

	it("is not said as left out where it went with the ask", async () => {
		const { run, asked } = inTurn([started]);

		const answer = await sprout(BEHIND, "/", run);

		expect(answer.ok, "the start is answered").toBe(true);
		expect(answer).not.toHaveProperty("behindUnsaid");
		expect(asked).toHaveLength(1);
	});
});
