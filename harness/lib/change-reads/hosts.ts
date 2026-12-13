/**
 * The hosts one change reader asks, and what it takes from them.
 *
 * A host's code is another package's, and what it answers is said to
 * a model and wanted of the machine's node, so nothing is taken as it
 * came: a read counts only in the shape the node names a change in,
 * under a label of plain letters, and only where the host that said
 * it names the same read back from its unit. A host that throws reads
 * nothing; the hosts after it are still asked.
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

/** The hosts a change reader asks, in the order they registered. */
export interface ChangeReadHosts {
	/** Take `host`, in place of one registered under its id. */
	register(host: ChangeReadHost): void;
	/** The id of every host, in the order they are asked. */
	list(): readonly string[];
	/**
	 * The changes a call of `tool` with `input` reads the state of, as
	 * the hosts tell them: none for a call that reads none, or reads
	 * more than a session waits on at once.
	 */
	reads(tool: string, input: unknown): ChangeRead[];
	/**
	 * The read that names the change at `unit`, by the first host that
	 * knows it: nothing for a unit none does, so one from outside, as a
	 * move carried, is never said to a session as it came.
	 */
	readOf(unit: string): ChangeRead | undefined;
}

/** Whether `value` is a read in the shape taken. */
function isChangeRead(value: unknown): value is ChangeRead {
	return (
		isRecord(value) &&
		typeof value.unit === "string" &&
		typeof value.label === "string" &&
		UNIT.test(value.unit) &&
		LABEL.test(value.label)
	);
}

/** What `asked` answers, or nothing where the host's code throws. */
function answered<T>(asked: () => T): T | undefined {
	try {
		return asked();
	} catch {
		return undefined;
	}
}

/** The read `host` names at `unit`, where it names one in the shape taken. */
function namedBy(host: ChangeReadHost, unit: string): ChangeRead | undefined {
	const read: unknown = answered(() => host.readOf(unit));
	return isChangeRead(read) && read.unit === unit
		? { unit, label: read.label }
		: undefined;
}

/** The reads `host` tells of a call, each as the host names it back. */
function toldBy(
	host: ChangeReadHost,
	tool: string,
	input: Readonly<Record<string, unknown>>,
): ChangeRead[] {
	const told: unknown = answered(() => host.reads(tool, input));
	if (!Array.isArray(told)) return [];
	const reads: ChangeRead[] = [];
	for (const read of told) {
		if (!isChangeRead(read)) continue;
		const named = namedBy(host, read.unit);
		if (named?.label === read.label) reads.push(named);
	}
	return reads;
}

/** A list of hosts, empty until one registers. */
export function newChangeReadHosts(): ChangeReadHosts {
	const hosts = new Map<string, ChangeReadHost>();
	return {
		register(host) {
			hosts.set(host.id, host);
		},
		list() {
			return [...hosts.keys()];
		},
		reads(tool, input) {
			if (!isRecord(input)) return [];
			const units = new Map<string, ChangeRead>();
			for (const host of hosts.values()) {
				for (const read of toldBy(host, tool, input)) {
					if (!units.has(read.unit)) units.set(read.unit, read);
				}
			}
			return units.size > READS_MOST ? [] : [...units.values()];
		},
		readOf(unit) {
			for (const host of hosts.values()) {
				const read = namedBy(host, unit);
				if (read !== undefined) return read;
			}
			return undefined;
		},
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
