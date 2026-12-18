/**
 * No extension stops a session's run but by name.
 *
 * In pi's window an extension's stop of the run empties pi's queue,
 * and a line the person typed that waited there goes back to the
 * editor unsent. What records how such a line left
 * (`extensions/observability-workflow/queued.ts`) reads which program
 * stopped the run from `stopRunAs`
 * (`lib/internal/session/run-stopper.ts`), and takes a queue emptied
 * with no name said for the person's own key. So an extension or pack
 * that called the context's `abort` itself would have its drop of a
 * line read as the person drawing it back. This reads every one for
 * such a call, and fails on it until the stop goes through `stopRunAs`.
 *
 * It runs under `pnpm check`, a full `pnpm test` and the merge gate,
 * which run tests/package whole.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import "../../../lib/internal/session/run-stopper.ts";
import { isCode, packageFiles } from "./package-files.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** A call of a context's own stop: `ctx.abort()`, `m.ctx.abort?.()`. */
const STOPS = /\b(?:ctx|context)\??\.abort\??\.?\(/;

/** The lines of `text`, counted from 1, that stop a run themselves: a comment's are passed by. */
function stops(text: string): number[] {
	return text
		.split("\n")
		.map((line, at) => ({ line: line.trimStart(), at: at + 1 }))
		.filter(({ line }) => !/^(?:\/\/|\*|\/\*)/.test(line))
		.filter(({ line }) => STOPS.test(line))
		.map(({ at }) => at);
}

describe("an extension's stop of a run", () => {
	it("is told from a word about one", () => {
		expect(stops("\t\tctx.abort();\n"), "a plain call").toEqual([1]);
		expect(
			stops("\t\t\tm.ctx.abort?.();\n"),
			"a call that may be absent",
		).toEqual([1]);
		expect(
			stops(
				'// ctx.abort() empties the queue\nstopRunAs(ctx, "x-workflow", "why");\nstopping.abort();\n',
			),
			"a comment, the named stop and another thing's abort",
		).toEqual([]);
	});

	it("goes through stopRunAs in every extension and pack", {
		timeout: 60_000,
	}, () => {
		const found = packageFiles(ROOT)
			.filter((file) => /^(?:extensions|packs)\//.test(file) && isCode(file))
			.flatMap((file) =>
				stops(readFileSync(join(ROOT, file), "utf8")).map(
					(line) => `${file}:${line}`,
				),
			);

		expect(
			found,
			"each of these stops a run with no name: a queued line of the person's it empties would read as drawn back by them. Stop the run with stopRunAs (lib/internal/session/run-stopper.ts), naming the extension and its reason",
		).toEqual([]);
	});
});
