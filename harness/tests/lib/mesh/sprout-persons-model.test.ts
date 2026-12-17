/**
 * A sprout says the models the person named to the asking session,
 * with when they typed each, and its answer says where that never
 * left.
 */

import { describe, expect, it } from "vitest";
import { type Ran, sprout, sproutArguments } from "../../../lib/mesh/sprout.ts";
import { inTurn, STARTED } from "./support/sprout.ts";

/** What the person named, and when. */
const NAMED = [{ model: "gemini", at: 1_797_000_000_000 }];

/** A sprout of a session the person named a model to. */
const NAMING = { words: "review it", personsModel: NAMED };

const started: Ran = { code: 0, stdout: `${STARTED}\n`, stderr: "" };

/** The words of `args` that say the models the person named. */
const saying = (args: readonly string[] | undefined): string[] =>
	(args ?? []).filter((word) => word.startsWith("--persons-model"));

/** Whether `args` say them. */
const says = (args: readonly string[] | undefined): boolean =>
	saying(args).length > 0;

/** How mycelium refuses a flag its sprout doesn't take. */
const unknown = (flag: string): Ran => ({
	code: 64,
	stdout: "",
	stderr: `\u2715 unexpected argument '${flag}' found tip: to pass '${flag}' as a value, use '-- ${flag}'\n  try  mycelium sprout --help\n`,
});

/** What mycelium says as it asks a node from before the word once more. */
const NODE_BEFORE =
	"mycelium sprout: the node here is from before a sprout said which models the person named, so it is asked once more without it: its session is told of none\n";

describe("the models a sprout says the person named to its asker", () => {
	it("go as one flag, a list of each name and when, ahead of the words", () => {
		expect(sproutArguments(NAMING)).toEqual([
			"sprout",
			"-o",
			"json",
			'--persons-model=[{"model":"gemini","at":1797000000000}]',
			"--",
			"review it",
		]);
	});

	it.each([
		["names none", { words: "review it" }],
		["names an empty list", { words: "review it", personsModel: [] }],
	])("are left out where the session %s", (_, sprouting) => {
		expect(saying(sproutArguments(sprouting))).toEqual([]);
	});

	// A cell that asks is no person's session, and mycelium refuses
	// its word of the person beside the cell's address.
	it("are left out beside the cell that asks", () => {
		expect(saying(sproutArguments({ ...NAMING, asker: "CELL42" }))).toEqual([]);
	});

	// A machine's mycelium follows main within the hour and not at
	// once, and a start must not fall for a word it could go without.
	it("are asked again without, where this machine's mycelium takes no such flag", async () => {
		const { run, asked } = inTurn([unknown("--persons-model"), started]);

		const answer = await sprout(NAMING, "/", run);

		expect(answer).toMatchObject({ ok: true, personsModelUnsaid: true });
		expect(asked.map((one) => says(one.args))).toEqual([true, false]);
		expect(asked[1]?.args.at(-1)).toBe("review it");
	});

	it("leave the word that the person is behind the asker where it is taken", async () => {
		const { run, asked } = inTurn([unknown("--persons-model"), started]);

		const answer = await sprout({ ...NAMING, behind: true }, "/", run);

		expect(answer).toMatchObject({ ok: true, personsModelUnsaid: true });
		expect(answer).not.toHaveProperty("behindUnsaid");
		expect(asked[1]?.args).toContain("--behind");
	});

	it("are said unsaid where mycelium asked a node from before them once more", async () => {
		const { run, asked } = inTurn([{ ...started, stderr: NODE_BEFORE }]);

		const answer = await sprout(NAMING, "/", run);

		expect(answer).toMatchObject({ ok: true, personsModelUnsaid: true });
		expect(asked).toHaveLength(1);
	});

	it("say nothing was left out where mycelium and its node take them", async () => {
		const { run } = inTurn([started]);

		expect(await sprout(NAMING, "/", run)).not.toHaveProperty(
			"personsModelUnsaid",
		);
	});
});
