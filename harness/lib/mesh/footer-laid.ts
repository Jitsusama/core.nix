/**
 * Whether a session's windows draw its line, said only once its own
 * node is read to hold a footer that says so.
 *
 * A stub, for the cases that say what is wanted to fail on: the read
 * knows no answer, and the watcher tells each footer as it is handed
 * over, as the mesh did before.
 */

/** Whether a node's answer says a session's cell holds a footer that has its windows draw the line. */
export function windowsDrawFrom(
	_line: string,
	_addresses: readonly string[],
	_session: string,
): boolean | undefined {
	return undefined;
}

/** What a watcher reads by, waits with and tells through. */
export interface LaidWatching {
	read(): Promise<boolean | undefined>;
	node(): string | undefined;
	later(afterMs: number, run: () => void): () => void;
	tell(drawn: boolean): void;
}

/** What tells who draws a session's line. */
export interface LaidWatcher {
	said(drawn: boolean): void;
	look(): void;
	stop(): void;
}

/** A watcher for one session, which tells through `at`. */
export function laidWatcher(at: LaidWatching): LaidWatcher {
	return {
		said: (drawn) => at.tell(drawn),
		look: () => undefined,
		stop: () => undefined,
	};
}
