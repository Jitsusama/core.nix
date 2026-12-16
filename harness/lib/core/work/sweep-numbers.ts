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
	 * How many days a tree set aside whole stands, counted from the
	 * newest thing written in it, before a sweep that paces its removals
	 * reads which of its files are its checkout's and takes it back: as
	 * long as a parked session's folder keeps its tree, so whoever was
	 * told where it went has the same week to copy out what is wanted.
	 */
	setAsideDays: 7,
	/**
	 * How many minutes from the start of its checkout a file in a tree
	 * set aside may have been written and still be the checkout's own:
	 * one written before them or after them is moved out, and one written
	 * inside them goes only where the repository the tree was cut from
	 * holds its blob.
	 */
	checkoutMinutes: 2,
	/**
	 * How many MiB of one file are hashed to ask the repository for its
	 * blob. A longer file is moved out unread: as large as the largest
	 * file GitHub takes, and whatever ran in a tree can make a sparse
	 * file claim any length.
	 */
	hashedFileMb: 100,
	/**
	 * How many trees set aside one sweep takes back, so the trees that
	 * stood before the rule did go over several runs, and no run is held
	 * past its unit's hours by them. The line says how many it left.
	 */
	setAsideTakes: 3,
	/**
	 * How many of the files moved out of one tree set aside a sweep's
	 * line names by path; past them it counts the rest, beside the folder
	 * that holds them all.
	 */
	keptOutPathsSaid: 20,
	/**
	 * How many entries of one folder a sweep walks to count it: a tree
	 * set aside, the folder of what was moved out of them, a folder the
	 * harness never wrote. Past them its line says the folder holds more,
	 * so a tree laid there by hand, or one that never goes, can't make
	 * every sweep slow.
	 */
	countedEntries: 20_000,
} as const;

/** {@link SWEEP_NUMBERS.parkedFolderDays} in milliseconds. */
export const PARKED_FOLDER_HOLDS_MS =
	SWEEP_NUMBERS.parkedFolderDays * 24 * 60 * 60 * 1000;
