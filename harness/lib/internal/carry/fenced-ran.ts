/**
 * What a run inside a session's fence is to whoever asks one, and
 * how it ended: its limits, what it answers, and the exit of one
 * whose output couldn't be kept.
 *
 * Named apart from what makes such runs (fenced-run.ts): that starts
 * the shell a session's commands start in, which pi names, so it
 * loads pi. pi-carry is run by plain node, on a machine that may hold
 * no pi, and reaches what reads a run's answer (start-fenced.ts)
 * through the carry it makes itself; it loads this and never that.
 */

/**
 * The exit of a run whose output the carry couldn't keep, as
 * sysexits names a failed write (`EX_IOERR`): a file was already
 * where it was to make one, or the write failed.
 */
export const EXIT_UNKEPT = 74;

/**
 * The shell a run is started in, and the words it takes ahead of a
 * command's text. Never one found by `PATH`, which holds folders a
 * fenced command can write: this shell lays the fence.
 */
export type FencedShell = () => {
	readonly shell: string;
	readonly args: readonly string[];
};

/** How far a run may go before it is stopped. */
export interface FencedLimits {
	/** The most bytes of its standard output that are taken. */
	readonly size: number;
	/** How long it may run, in milliseconds. */
	readonly clockMs: number;
	/**
	 * Aborted as its session ends, which ends the run; left out, the
	 * signal of the call the carry runs for is its ending.
	 */
	readonly ending?: AbortSignal;
}

/** How a run ended and how much it wrote: nothing of its words. */
export interface FencedRan {
	/**
	 * Its exit: `EXIT_TIMED_OUT` where its clock stopped it,
	 * `EXIT_SAID_TOO_MUCH` where it wrote past its size,
	 * `EXIT_ABORTED` where its session ended and
	 * `EXIT_UNKEPT` where what it wrote couldn't be kept.
	 */
	readonly code: number;
	/** How many bytes of its standard output were taken. */
	readonly bytes: number;
}

/** The runs a carry makes inside one session's fence, in the folder it was started in. */
export interface Fenced {
	/**
	 * Runs `command` and keeps its standard output as `file`, made
	 * here where no file is and this user's alone to read. The file
	 * is there afterwards only where the run ended 0.
	 */
	readonly into: (
		command: string,
		file: string,
		limits: FencedLimits,
	) => Promise<FencedRan>;
	/**
	 * Runs `command` and answers its standard output as `said`, which
	 * is empty unless the run ended 0. A stranger's words: for a
	 * caller to check, never to pass on whole.
	 */
	readonly said: (
		command: string,
		limits: FencedLimits,
	) => Promise<FencedRan & { readonly said: string }>;
}
