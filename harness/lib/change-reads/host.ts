/**
 * The contract between the change reader and whatever knows how one
 * host's changes are read.
 *
 * The change reader (`extensions/change-read-interceptor`) takes a
 * session's second read of one change's state as a wait, and has the
 * machine's node watch the change instead. Which calls read a change
 * is a host's own knowledge: the commands its tools take, the tool
 * that reads its merge queue, how the node names its changes. The
 * harness knows GitHub's. A package that knows another host's
 * registers them here, as two functions: which changes a call reads,
 * and which read a unit of the node's names.
 *
 * A host registers over the event bus rather than by importing the
 * reader, so it can live in another package, and either load order
 * works: it emits {@link CHANGE_READS_REGISTER_HOST} when it
 * activates, in case the reader is already up, and again whenever the
 * reader announces {@link CHANGE_READS_READY}, in case it was not.
 * Registration is keyed by id, so registering again replaces, except
 * under an id the reader keeps as its own, as `github`, which nothing
 * registered replaces. The names are versioned because the payload is
 * a public contract; a breaking change ships as `:v2` beside the old
 * one.
 *
 * A host registers as its extension loads, in that same step, and its
 * two functions answer at once: one that answers a promise reads
 * nothing. The reader takes up a watch a move carried once, when a
 * session's extensions have loaded, and a watch of a host not
 * registered by then ends rather than waits for it. pi's bus outlives
 * a reload, but what each load heard on it is dropped with the load,
 * so the reader's next load starts from its own hosts and takes each
 * other host as it registers again.
 *
 * With no host registered, only GitHub's reads are taken as waits.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";

/** A change a call read, as the node names it and as a person would. */
export interface ChangeRead {
	/**
	 * The unit the node's receptors tell of, written
	 * `changes/HOST/OWNER/NAME/NUMBER`.
	 */
	readonly unit: string;
	/** How the change is named to the model, such as `shoal/skiff#12`. */
	readonly label: string;
}

/** Something that knows how one host's changes are read. */
export interface ChangeReadHost {
	/**
	 * Its name, which a later registration under it replaces. One the
	 * reader keeps as its own is passed over.
	 */
	readonly id: string;
	/**
	 * The changes a call of `tool` with `input` reads the state of, told
	 * by the call's own words without running anything: none for a call
	 * that reads none, or whose change can't be told from its words.
	 * More than three of one call are a sweep, and count as none.
	 */
	reads(
		tool: string,
		input: Readonly<Record<string, unknown>>,
	): readonly ChangeRead[];
	/**
	 * The read that names the change at `unit`, where `unit` is one a
	 * read of this host's would say, and nothing for any other. A read
	 * {@link ChangeReadHost.reads} answers counts only where this names
	 * it the same, so a watch a move carries is read back as it was
	 * said.
	 */
	readOf(unit: string): ChangeRead | undefined;
}

/** Emitted by the reader once it takes hosts. */
export const CHANGE_READS_READY = "change-reads:ready:v1";

/** Emitted by a host to register itself with the reader. */
export const CHANGE_READS_REGISTER_HOST = "change-reads:register-host:v1";

/** Whether a bus payload is a host of change reads. */
export function isChangeReadHost(data: unknown): data is ChangeReadHost {
	if (typeof data !== "object" || data === null) return false;
	const host = data as Record<string, unknown>;
	return (
		typeof host.id === "string" &&
		host.id.length > 0 &&
		typeof host.reads === "function" &&
		typeof host.readOf === "function"
	);
}

/**
 * Register a host with the reader now, and again whenever the reader
 * announces itself. Returns what stops the re-registering.
 */
export function registerChangeReadHost(
	bus: Pick<EventBus, "emit" | "on">,
	host: ChangeReadHost,
): () => void {
	const stop = bus.on(CHANGE_READS_READY, () =>
		bus.emit(CHANGE_READS_REGISTER_HOST, host),
	);
	bus.emit(CHANGE_READS_REGISTER_HOST, host);
	return stop;
}
