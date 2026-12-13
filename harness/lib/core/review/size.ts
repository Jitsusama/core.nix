/**
 * How big a change is by what its lines are: program, tests, comments
 * and documents, counted from its diff and said in one line.
 *
 * A total says nothing of where a change grew. On 13 December 2026 a
 * change of about 85 lines of program stood at 589 of tests after its
 * review rounds, each round's mend a new test, and no line anybody
 * read said so (Joel: "we need to protect ourselves from exploding
 * things that are simple"). So the count is made by kind, wherever a
 * change is put up, marked ready, pushed or put to reviewers.
 *
 * Known wrong: a kind is read from a file's path and a comment from
 * how its line opens, so a block comment's middle lines that open
 * with no star count as program, and a data file counts as program.
 */

import type { DiffModel } from "./diff.ts";

/** What a change adds by kind, what it removes, and where. */
export interface Size {
	/** Added lines of program: any file that is no test or document. */
	readonly program: number;
	/** Added lines in tests, their comments apart. */
	readonly tests: number;
	/** Added lines that are comments, in program and tests alike. */
	readonly comments: number;
	/** Added lines in documents. */
	readonly documents: number;
	/** Removed lines, of any kind. */
	readonly removed: number;
	/** Files touched. */
	readonly files: number;
	/** The folders they lie in, two deep, in order. */
	readonly zones: readonly string[];
}

/** Count `diff` by what its lines are; a blank line is none. */
export function sizeOf(_diff: DiffModel): Size {
	return {
		program: 0,
		tests: 0,
		comments: 0,
		documents: 0,
		removed: 0,
		files: 0,
		zones: [],
	};
}

/** `size` in one line, with how its other lines stand to its program. */
export function sizeSaid(_size: Size): string {
	return "";
}
