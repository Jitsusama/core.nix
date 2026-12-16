/**
 * The refusals a harness said for its node to count, kept for a test
 * in place of a worker's link.
 */

import { afterEach, beforeEach } from "vitest";
import { type UnlikeKind, unlikeSaidBy } from "../../lib/mesh/worker-unlike.ts";

/**
 * Keeps each kind said during a test, from its start, and answers
 * with a reading of them in the order said.
 */
export function useUnlikeSaid(): () => readonly UnlikeKind[] {
	let said: UnlikeKind[] = [];
	beforeEach(() => {
		said = [];
		unlikeSaidBy((kind) => {
			said.push(kind);
		});
	});
	afterEach(() => unlikeSaidBy(undefined));
	return () => said;
}
