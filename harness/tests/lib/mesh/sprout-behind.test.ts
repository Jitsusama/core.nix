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

	// An older mycelium names the first flag it doesn't know, so a
	// start that says both words is asked until neither is left.
	it("is asked again without either word, where mycelium takes neither", async () => {
		const typed = { line: "c".repeat(64), at: 1_797_000_000_000, changes: [] };
		const { run, asked } = inTurn([
			unknown("--typed"),
			unknown("--behind"),
			started,
		]);

		const answer = await sprout({ ...BEHIND, typed }, "/", run);

		expect(answer).toMatchObject({
			ok: true,
			unclaimed: true,
			behindUnsaid: true,
		});
		expect(asked).toHaveLength(3);
		expect(
			asked[2]?.args.filter((arg) => /^--(?:typed|behind)/u.test(arg)),
		).toEqual([]);
	});

	// Mycelium asks a node from before the word once more by itself,
	// and says so where only the session can read it.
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
