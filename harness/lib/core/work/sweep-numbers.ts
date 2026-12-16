/**
 * The numbers the sweep's rules of 16 December go by, a row each, so
 * whoever reads one in the sweep's log line or means to change one
 * finds it here. The older rules keep theirs beside their code
 * (`IDLE_HELD_MS`, `IDLE_WORKTREE_MS`, `LOST_HOLDS_FOR_MS`).
 */
export const SWEEP_NUMBERS = {
	/**
	 * How many days from its park a parked session's folder keeps the
	 * tree it lies in: a session woken after a weekend finds its tree as
	 * it left it, and one parked for a month holds nothing. Counted from
	 * the park alone, with no boot starting it again.
	 */
	parkedFolderDays: 7,
	/**
	 * How many characters a line may run to, short of this, in what a
	 * session woken where its tree was taken is told (`tree-taken.ts`):
	 * a line its window shows whole, and a model reads as one thing.
	 */
	takenLineChars: 240,
} as const;

/** {@link SWEEP_NUMBERS.parkedFolderDays} in milliseconds. */
export const PARKED_FOLDER_HOLDS_MS =
	SWEEP_NUMBERS.parkedFolderDays * 24 * 60 * 60 * 1000;
