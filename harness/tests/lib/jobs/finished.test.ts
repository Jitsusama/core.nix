/**
 * What a handed-off call says as it ends: how it ended, the end of its
 * output, and the file all of it is kept in whenever that leaves some
 * out, within a bound that keeps the file's name on the summary.
 *
 * On 18 December 2026 one machine counted five sessions in a day whose
 * command's end arrived cut short: forty long lines ran past what a job
 * host says of a summary, and the host's cut took the line naming the
 * file off its end.
 */

import { describe, expect, it } from "vitest";
import {
	FINISHED_CHARS,
	FINISHED_LINES,
	finishedOutcome,
	SAID_CHARS,
} from "../../../lib/jobs/hand-off.ts";

/** A keep that records what it was handed and names a file for it. */
function keeping() {
	const kept: { name: string; text: string }[] = [];
	const keep = (name: string, text: string) => {
		kept.push({ name, text });
		return `/tmp/${name}.log`;
	};
	return { kept, keep };
}

/** `count` lines, each `width` characters and ending in its number. */
function lines(count: number, width = 0): string {
	return Array.from({ length: count }, (_, at) =>
		`line ${at + 1}`.padStart(width, "."),
	).join("\n");
}

describe("what a handed-off call says as it ends", () => {
	it("is how it ended alone, where it said nothing", () => {
		const { kept, keep } = keeping();

		const outcome = finishedOutcome(
			"true",
			"exited 0 after 1 second",
			"\n",
			"n",
			keep,
		);

		expect(outcome.summary).toBe("`true` exited 0 after 1 second.");
		expect(outcome.said).toEqual({
			how: "exited 0 after 1 second",
			output: "",
		});
		expect(kept).toEqual([]);
	});

	it("is all of a short output, which no file need hold", () => {
		const { kept, keep } = keeping();
		const output = lines(FINISHED_LINES);

		const outcome = finishedOutcome(
			"make",
			"exited 0 after 2 minutes",
			`${output}\n`,
			"n",
			keep,
		);

		expect(outcome.summary).toBe(
			`\`make\` exited 0 after 2 minutes.\n${output}`,
		);
		expect(outcome.said).toEqual({ how: "exited 0 after 2 minutes", output });
		expect(kept).toEqual([]);
	});

	it("is its last forty lines and the file that holds them all, where it said more", () => {
		const { kept, keep } = keeping();
		const output = lines(FINISHED_LINES + 10);

		const outcome = finishedOutcome(
			"make",
			"exited 2 after 9 seconds",
			output,
			"s-1-j7",
			keep,
		);

		expect(kept).toEqual([{ name: "s-1-j7", text: output }]);
		expect(outcome.summary.split("\n")).toEqual([
			"`make` exited 2 after 9 seconds.",
			...output.split("\n").slice(-FINISHED_LINES),
			"Full output: /tmp/s-1-j7.log",
		]);
		expect(outcome.said.kept).toBe("/tmp/s-1-j7.log");
	});

	it("keeps to its bound over lines too long to say whole, cut from the front, and still names the file last", () => {
		const { kept, keep } = keeping();
		// Forty lines, so their count alone would keep no file.
		const output = lines(FINISHED_LINES, 400);

		const outcome = finishedOutcome(
			"make",
			"exited 1 after 3 minutes",
			output,
			"s-1-j7",
			keep,
		);

		const said = outcome.summary.split("\n");
		expect(outcome.summary.length).toBeLessThanOrEqual(FINISHED_CHARS);
		expect(outcome.summary.length, "most of its room is used").toBeGreaterThan(
			FINISHED_CHARS - 20,
		);
		expect(said[0]).toBe("`make` exited 1 after 3 minutes.");
		expect(said[1]).toMatch(/^\[cut to its last \d+ characters\]$/);
		expect(said.at(-2), "its end is what is said").toBe(
			output.split("\n").at(-1),
		);
		expect(said.at(-1)).toBe("Full output: /tmp/s-1-j7.log");
		expect(kept).toEqual([{ name: "s-1-j7", text: output }]);
		expect(outcome.said.kept).toBe("/tmp/s-1-j7.log");
	});

	it("leaves pi's own saved output to pi, naming its file once", () => {
		const { kept, keep } = keeping();
		const trailer =
			"[Showing lines 8951-9000 of 9000. Full output: /tmp/pi-bash-1.log]";
		const output = `${lines(FINISHED_LINES + 10)}\n\n${trailer}`;

		const outcome = finishedOutcome(
			"make",
			"exited 0 after 1 minute",
			output,
			"n",
			keep,
		);

		expect(kept).toEqual([]);
		expect(outcome.summary.split("\n").at(-1)).toBe(trailer);
		expect(outcome.summary.match(/Full output: /g)).toHaveLength(1);
		expect(outcome.said.kept).toBe("/tmp/pi-bash-1.log");
	});

	it("names pi's file again where the cut took pi's own line naming it", () => {
		const { kept, keep } = keeping();
		const trailer = "[Showing lines 1-3 of 3. Full output: /tmp/pi-bash-1.log]";
		// What follows pi's trailer is longer than a summary's whole room.
		const output = `built\n\n${trailer}\n\n${"x".repeat(FINISHED_CHARS)}`;

		const outcome = finishedOutcome(
			"make",
			"exited 1 after 1 minute",
			output,
			"n",
			keep,
		);

		expect(kept).toEqual([]);
		expect(outcome.summary.length).toBeLessThanOrEqual(FINISHED_CHARS);
		expect(outcome.summary.split("\n").at(-1)).toBe(
			"Full output: /tmp/pi-bash-1.log",
		);
	});

	it("keeps a file for a command that prints such words itself, which are not pi's", () => {
		const { kept, keep } = keeping();
		const output = `Full output: /nowhere\n${lines(FINISHED_LINES + 10)}`;

		const outcome = finishedOutcome(
			"make",
			"exited 0 after 1 minute",
			output,
			"s-1-j7",
			keep,
		);

		expect(kept).toHaveLength(1);
		expect(outcome.summary.split("\n").at(-1)).toBe(
			"Full output: /tmp/s-1-j7.log",
		);
	});

	it("holds the end of what it said for a read after it, no more than a read says", () => {
		const { keep } = keeping();
		const output = lines(2_000, 40);

		const outcome = finishedOutcome(
			"make",
			"exited 0 after 1 minute",
			output,
			"n",
			keep,
		);

		expect(outcome.said.output).toHaveLength(SAID_CHARS);
		expect(outcome.said.output).toBe(output.slice(-SAID_CHARS));
	});
});
