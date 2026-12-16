/**
 * The numbers the sweep's rules of 16 December go by, a row each, so
 * whoever reads one in the sweep's log line or means to change one
 * finds it here. The older rules keep theirs beside their code
 * (`IDLE_HELD_MS`, `IDLE_WORKTREE_MS`, `LOST_HOLDS_FOR_MS`).
 */

/**
 * The row {@link SWEEP_NUMBERS.sessionlessHyphaDays}, named here so
 * the rule that holds every clock to the table of clocks
 * (`data/clocks.json`) can read {@link SESSIONLESS_HYPHA_MS} from it.
 */
const SESSIONLESS_HYPHA_DAYS = 7;

export const SWEEP_NUMBERS = {
	/**
	 * How many days from its park a parked session's folder keeps the
	 * tree it lies in: a session woken after a weekend finds its tree as
	 * it left it, and one parked for a month holds nothing. Counted from
	 * the park alone, with no boot starting it again.
	 */
	parkedFolderDays: 7,
	/**
	 * How many takes one run of a host's own sweep tries of those only
	 * a paced run makes (work put aside first, a branch no remote
	 * holds), where no sweeper outside the hosts starts: a backlog of
	 * hundreds goes a few a run, on a thread the host's sessions share.
	 * A try counts whether or not its tree goes.
	 */
	hostPacedTakes: 5,
	/**
	 * How many seconds a host's own sweep waits between two takes it
	 * paces, those and its idle ones, as the sweeper outside waits two
	 * before each idle take, so the disk's directory locks are free
	 * between its removals.
	 */
	hostPacedPauseSeconds: 2,
	/**
	 * How many characters a line may run to, short of this, in what a
	 * session woken where its tree was taken is told (`tree-taken.ts`):
	 * a line its window shows whole, and a model reads as one thing.
	 */
	takenLineChars: 240,
	/**
	 * The most lines of a folder's file a session is told: a sweep
	 * writes under twenty, and a file by that name that something else
	 * wrote is told no further than this.
	 */
	takenLinesMost: 24,
	/**
	 * How many days a hypha goes with no living session before its claim
	 * keeps no clean snapshot from the idle rules: a week, as a parked
	 * session's folder keeps its tree, so work picked up after a weekend
	 * finds every snapshot it left, and a hypha benched for a month keeps
	 * none it can cut again by asking.
	 */
	sessionlessHyphaDays: SESSIONLESS_HYPHA_DAYS,
} as const;

/** {@link SWEEP_NUMBERS.parkedFolderDays} in milliseconds. */
export const PARKED_FOLDER_HOLDS_MS =
	SWEEP_NUMBERS.parkedFolderDays * 24 * 60 * 60 * 1000;

/** {@link SWEEP_NUMBERS.sessionlessHyphaDays} in milliseconds. */
export const SESSIONLESS_HYPHA_MS =
	SESSIONLESS_HYPHA_DAYS * 24 * 60 * 60 * 1000;
