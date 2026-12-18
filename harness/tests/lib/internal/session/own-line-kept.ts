/**
 * A line of the person's kept in a record of his own lines, as the
 * record's writer keeps one, for the tests that count what such lines
 * ask of the cells they are said to.
 */

import { expect } from "vitest";
import {
	keepOwnLine,
	type OwnLine,
} from "../../../../lib/internal/session/own-lines.ts";

/** Two sessions of the realm. */
export const ALPHA = "019a0000-0000-7000-8000-0000abcd1234";
export const BRAVO = "019a0000-0000-7000-8000-0000dcba4321";

/** Two hyphae a session may be on. */
export const GATE = "QEST-20261211-GATE01";
export const PAGE = "QEST-20261211-PAGE02";

/**
 * Keeps `words` said `at` in the record at `folder`: typed to ALPHA
 * on kestrel, but for what `given` says otherwise.
 */
export function keepSaid(
	folder: string,
	at: number,
	words: string,
	given: Partial<OwnLine> = {},
): void {
	const line = { at, session: ALPHA, machine: "kestrel", words, ...given };
	const why = keepOwnLine(folder, { how: "typed", ...line }, "UTC");
	expect(why, "the line was kept").toBeUndefined();
}
