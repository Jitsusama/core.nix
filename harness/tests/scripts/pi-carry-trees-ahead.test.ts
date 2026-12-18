/**
 * pi-carry, asked of a session's trees cut ahead where its landing
 * is dropped: the form of their own takes `--dropped`, which a pass
 * refuses of every other form, and a pass that drops a landing asks
 * the trees' road on the machine it runs on.
 */

import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { machineIn, piCarry } from "./support/carry-machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20260101-ABCDEF";
const SESSION = "01a19111-trees-ahead";

/** What a session that had no tree cut ahead here is said to have. */
const NONE = { cut: 0, stands: 0, left: 0, taken: 0, kept: 0, bytes: 0 };

describe("pi-carry, of a landing named ahead that is dropped", () => {
	it("takes --dropped as trees-ahead, and says it on its line", async () => {
		const one = machineIn(made, "landing", folder(made, "cache"));

		const said = await piCarry(
			one.env,
			"trees-ahead",
			QUEST,
			"--session",
			SESSION,
			"--from",
			"kestrel",
			"--dropped",
		);

		expect(said).toEqual({
			code: 0,
			lines: [
				{
					kind: "trees-ahead",
					session: SESSION,
					from: "kestrel",
					dropped: true,
					...NONE,
				},
			],
		});
	}, 60_000);

	it("asks the trees' road as a pass, whose line says what came of them", async () => {
		const one = machineIn(made, "landing", folder(made, "cache"));

		const said = await piCarry(
			one.env,
			"ahead",
			QUEST,
			"--session",
			SESSION,
			"--from",
			"kestrel",
			"--dropped",
		);

		expect(said).toEqual({
			code: 0,
			lines: [
				{ kind: "ahead-dropped", session: SESSION, had: false, trees: NONE },
			],
		});
	}, 60_000);
});
