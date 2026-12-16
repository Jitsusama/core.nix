/**
 * Counting how much text a reader searches, to show what a read costs.
 *
 * A reader that joins each piece of a long line to what it holds and
 * searches the whole again does work that grows as the square of the
 * line. A timing of that is as slow as the fault and wavers with the
 * machine; the characters searched are counted the same on every run.
 */

import { vi } from "vitest";

/**
 * How many characters were searched for `sought` while `run` ran: the
 * length of every string `indexOf` was asked to find it in, summed.
 */
export async function charactersSearched(
	sought: string,
	run: () => void | Promise<void>,
): Promise<number> {
	const searched = vi.spyOn(String.prototype, "indexOf");
	try {
		await run();
		return searched.mock.calls.reduce(
			(sum, [asked], call) =>
				asked === sought
					? sum + String(searched.mock.contexts[call]).length
					: sum,
			0,
		);
	} finally {
		searched.mockRestore();
	}
}
