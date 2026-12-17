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

/**
 * The row {@link SWEEP_NUMBERS.keptWorkDays}, named here so the same
 * rule can read {@link KEPT_WORK_HOLDS_MS} from it.
 */
const KEPT_WORK_DAYS = 30;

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
	 * How many ended trees git can't read, whose repository is gone or
	 * that pi won't run git in, one sweep sets aside whole, the two kinds
	 * together: each is a move under its record's lock, and a machine
	 * that kept 141 of them is through them in a working day of hourly
	 * runs, on a thread a host's sessions share.
	 */
	goneAsides: 20,
	/**
	 * How many trees set aside one sweep reads whole to take back,
	 * whether or not each goes: the trees that stood before the rule did
	 * go over several runs, and one that stays is read no oftener than
	 * its turn comes round. The line says how many it left.
	 */
	setAsideTakes: 3,
	/**
	 * How many minutes one sweep spends taking trees set aside before it
	 * begins no other and gives up one it is hashing or moving out of,
	 * which a later run takes up.
	 */
	setAsideTakeMinutes: 5,
	/**
	 * How many minutes the mark of a take holds another sweep off: past
	 * them it reads as left by a take that died, twelve times as long as
	 * a take may last, and the next sweep takes in its place.
	 */
	setAsideMarkMinutes: 60,
	/**
	 * How many pack indexes of one repository a take holds open to ask
	 * for blobs: a repository with more is one it couldn't read, and its
	 * tree stays, since a host has few files it may hold open at once.
	 */
	packIndexesRead: 64,
	/**
	 * How many of the files moved out of one tree set aside a sweep's
	 * line names by path; past them it counts the rest, beside the folder
	 * that holds them all.
	 */
	keptOutPathsSaid: 20,
	/**
	 * How many entries a sweep walks for each count its line carries:
	 * the trees set aside, taken together, and the folders the harness
	 * never wrote, taken together. Past them the line says they hold
	 * more, so trees that never go, or one laid there by hand, can't make
	 * every sweep slow or hold its line back.
	 */
	countedEntries: 20_000,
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
	/**
	 * How many days work kept for a session that ended stands, counted
	 * from its making, before a sweep that paces its removals takes it
	 * for good (`kept-work/goes.ts`): a ref under `refs/pi-aside/`, or a
	 * folder of what a tree set aside held that was no checkout's.
	 * Thirty, as a bundle of an ended lane's commits is kept: long
	 * enough that work picked up after a month away is still there, and
	 * short enough that a machine holds a month of it and no more.
	 */
	keptWorkDays: KEPT_WORK_DAYS,
	/**
	 * How many pieces of kept work one sweep takes: what stood before
	 * the rule did is all past its days at once, and each taking is a
	 * line the journal must carry whole, so a backlog goes a few a run.
	 */
	keptWorkTakes: 5,
	/**
	 * How many minutes one sweep spends on kept work before it begins
	 * no other taking: a tree's removal may run ten, and the run must
	 * end, logged and stamped, inside its unit's two hours.
	 */
	keptWorkMinutes: 10,
} as const;

/** {@link SWEEP_NUMBERS.parkedFolderDays} in milliseconds. */
export const PARKED_FOLDER_HOLDS_MS =
	SWEEP_NUMBERS.parkedFolderDays * 24 * 60 * 60 * 1000;

/** {@link SWEEP_NUMBERS.sessionlessHyphaDays} in milliseconds. */
export const SESSIONLESS_HYPHA_MS =
	SESSIONLESS_HYPHA_DAYS * 24 * 60 * 60 * 1000;

/** {@link SWEEP_NUMBERS.keptWorkDays} in milliseconds. */
export const KEPT_WORK_HOLDS_MS = KEPT_WORK_DAYS * 24 * 60 * 60 * 1000;
