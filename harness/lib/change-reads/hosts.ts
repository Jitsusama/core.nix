/**
 * The hosts one change reader asks, and what it takes from them.
 *
 * A host's code is another package's, and what it answers is said to
 * a model and wanted of the machine's node, so nothing is taken as it
 * came: a read counts only in the shape the node names a change in,
 * under a label of plain letters, and only where the host that said
 * it names the same read back from its unit. Each answer's fields are
 * read once, so what was judged is what is taken. A host that throws
 * reads nothing, as does one that answers a promise, whose refusal is
 * caught rather than left to end pi; the hosts after it are still
 * asked.
 *
 * A change is named to the model by the first host that knows its
 * unit, whichever host told the read, so a watch reads the same as it
 * began and as a move carries it.
 *
 * The hosts are kept by whoever makes the list, one for each load of
 * the reader, never by this module.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../internal/record.ts";
import {
	CHANGE_READS_READY,
	CHANGE_READS_REGISTER_HOST,
	type ChangeRead,
	type ChangeReadHost,
	isChangeReadHost,
} from "./host.ts";

/** The most changes one call is taken to read: more is a sweep, not a wait. */
const READS_MOST = 3;

/** One part of a unit: a host's, an owner's or a repository's name. */
const PART = "[A-Za-z0-9][A-Za-z0-9._-]{0,99}";

/** A change as the node's receptors name one. */
const UNIT = new RegExp(`^changes/${PART}/${PART}/${PART}/[1-9]\\d{0,17}$`);

/** A label fit to say to a model: plain letters, no space and no line. */
const LABEL = /^[A-Za-z0-9][A-Za-z0-9._/#-]{0,255}$/;

/**
 * The hosts a change reader asks: its own, then each other in the
 * order it registered.
 */
export interface ChangeReadHosts {
	/**
	 * Take `host`, in place of one registered under its id. One under
	 * the id of a host the reader made the list with is passed over:
	 * the reader's own are asked whatever else registers.
	 */
	register(host: ChangeReadHost): void;
	/** The id of every host, in the order they are asked. */
	list(): readonly string[];
	/**
	 * The changes a call of `tool` with `input` reads the state of, as
	 * the hosts tell them: none for a call that reads none, or reads
	 * more than a session waits on at once. A host that tells more
	 * than that by itself is passed over, so one host's sweep of every
	 * call costs the others nothing.
	 */
	reads(tool: string, input: unknown): ChangeRead[];
	/**
	 * The read that names the change at `unit`, by the first host that
	 * knows it: nothing for a unit none does, so one from outside, as a
	 * move carried, is never said to a session as it came.
	 */
	readOf(unit: string): ChangeRead | undefined;
}

/**
 * `value` as a read in the shape taken, its fields read once: what a
 * host's object answers the second time it is asked is never seen.
 */
function taken(value: unknown): ChangeRead | undefined {
	if (!isRecord(value)) return undefined;
	const { unit, label } = value;
	return typeof unit === "string" &&
		typeof label === "string" &&
		UNIT.test(unit) &&
		LABEL.test(label)
		? { unit, label }
		: undefined;
}

/** Whether `value` is a promise, or anything else waited on as one. */
function isThenable(value: unknown): value is PromiseLike<unknown> {
	return (
		typeof value === "object" &&
		value !== null &&
		typeof (value as { then?: unknown }).then === "function"
	);
}

/**
 * What `asked` answers at once, as `shaped` reads it: nothing where
 * the host's code throws, in answering or as its answer is read, and
 * nothing where it answers a promise, whose refusal is caught so that
 * it never ends pi unhandled.
 */
function answered<T>(
	asked: () => unknown,
	shaped: (answer: unknown) => T,
): T | undefined {
	try {
		const answer = asked();
		if (!isThenable(answer)) return shaped(answer);
		// A host's refusal reads nothing, as its throw does.
		Promise.resolve(answer).catch(() => {});
		return undefined;
	} catch {
		return undefined;
	}
}

/** The read `host` names at `unit`, where it names one in the shape taken. */
function namedBy(host: ChangeReadHost, unit: string): ChangeRead | undefined {
	const read = answered(() => host.readOf(unit), taken);
	return read?.unit === unit ? read : undefined;
}

/**
 * The units `host` tells of a call, each once and each as the host
 * names it back: none where it tells more than a session waits on.
 */
function toldBy(
	host: ChangeReadHost,
	tool: string,
	input: Readonly<Record<string, unknown>>,
): string[] {
	const told = answered(
		() => host.reads(tool, input),
		(answer) => (Array.isArray(answer) ? answer.map((one) => taken(one)) : []),
	);
	const units = new Set<string>();
	for (const read of told ?? []) {
		if (read === undefined) continue;
		if (namedBy(host, read.unit)?.label === read.label) units.add(read.unit);
	}
	return units.size > READS_MOST ? [] : [...units];
}

/**
 * A list of hosts holding `own`, the reader's own, which are asked
 * first and which nothing that registers replaces.
 */
export function newChangeReadHosts(
	own: readonly ChangeReadHost[] = [],
): ChangeReadHosts {
	const kept = new Map(own.map((host) => [host.id, host]));
	const registered = new Map<string, ChangeReadHost>();
	const asked = () => [...kept.values(), ...registered.values()];
	const readOf = (unit: string): ChangeRead | undefined => {
		if (!UNIT.test(unit)) return undefined;
		for (const host of asked()) {
			const read = namedBy(host, unit);
			if (read !== undefined) return read;
		}
		return undefined;
	};
	return {
		register(host) {
			if (!kept.has(host.id)) registered.set(host.id, host);
		},
		list() {
			return asked().map((host) => host.id);
		},
		reads(tool, input) {
			if (!isRecord(input)) return [];
			const reads = new Map<string, ChangeRead>();
			for (const host of asked()) {
				for (const unit of toldBy(host, tool, input)) {
					const read = reads.has(unit) ? undefined : readOf(unit);
					if (read !== undefined) reads.set(unit, read);
				}
			}
			return reads.size > READS_MOST ? [] : [...reads.values()];
		},
		readOf,
	};
}

/**
 * Take into `hosts` each host that registers over `bus`, and announce
 * the reader, so one that loaded first registers again.
 */
export function hearChangeReadHosts(
	bus: Pick<EventBus, "emit" | "on">,
	hosts: ChangeReadHosts,
): void {
	bus.on(CHANGE_READS_REGISTER_HOST, (data: unknown) => {
		if (isChangeReadHost(data)) hosts.register(data);
	});
	bus.emit(CHANGE_READS_READY, undefined);
}
