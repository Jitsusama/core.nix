/**
 * The tools a machine's place of work adds that the ledger must know
 * by name to count them right, as its config tells them:
 *
 *     "sections": { "workplace": {
 *       "relayTools": [ { "tool": "NAME", "by": ["ARGUMENT"] } ],
 *       "retrievalTools": ["NAME"]
 *     } }
 *
 * The package holds no such tool's name. A relay is a tool that runs
 * another tool by name, as a gateway's runner does: the log shows only
 * the relay, so a session that worked through one reads as never
 * calling what it called (`../../ledger/inner.ts`). A row names the
 * relay and the arguments that may name the tool it runs, the first
 * one given winning. A retrieval tool is one whose answer to the same
 * question stays the same, so asking it twice is counted as a repeat
 * (`../../ledger/scope.ts`); the package names its own, and a place of
 * work adds the ones it brings.
 *
 * Both are settled as the section's other keys are (`workplace.ts`):
 * each on its own, a key spelt another way refused rather than passed
 * over, and a section written beside `sections` told apart from none.
 * They are read from the config the session runs with, as the keys
 * of the section that guard nothing are, so a machine that keeps its
 * config home elsewhere tells them where it tells the rest. A list
 * that can't be read names
 * nothing: the ledger then counts a relay as one call of itself and a
 * retrieval tool of the place as any other tool, as it does on a
 * machine that tells none, and loses no call it holds.
 */

import {
	type ConfigLoadResult,
	loadPackageConfigSync,
} from "../config/loader.ts";
import { isRecord } from "../record.ts";
import type { KeyRead, SettledKey } from "./workplace.ts";
import { meant, settledOne } from "./workplace.ts";

/** One tool that runs another by name. */
export interface RelayTool {
	/** The relay's own name, as a call is logged under. */
	readonly tool: string;
	/** The arguments that may name the tool it runs, the first given winning. */
	readonly by: readonly string[];
}

/** How many relays a machine names at most. */
const MOST_RELAYS = 8;

/** How many arguments one relay may name its tool by. */
const MOST_ARGUMENTS = 4;

/** How many retrieval tools a machine adds at most. */
const MOST_RETRIEVALS = 64;

/**
 * A tool's name, or an argument's: small letters, digits and
 * underscores, led by a letter, at most 64 long, as a model's tools
 * are named.
 */
const NAME = /^[a-z][a-z0-9_]{0,63}$/u;

/** Whether `value` is a name in the shape read. */
function isName(value: unknown): value is string {
	return typeof value === "string" && NAME.test(value);
}

/** Whether `values` holds names alone, no two alike, `most` at most. */
function areNames(values: unknown, most: number): values is readonly string[] {
	if (!Array.isArray(values) || values.length > most) return false;
	const names: readonly unknown[] = values;
	return names.every(isName) && new Set(names).size === names.length;
}

/** One row as it is written, or nothing where it isn't in the shape read. */
function relayIn(row: unknown): RelayTool | undefined {
	if (!isRecord(row)) return undefined;
	const unknown = Object.keys(row).some(
		(key) => key !== "tool" && key !== "by",
	);
	const { tool, by } = row;
	if (unknown || !isName(tool)) return undefined;
	return areNames(by, MOST_ARGUMENTS) && by.length > 0
		? { tool, by }
		: undefined;
}

/**
 * `relayTools` as `section` tells it, untold where it names none. The
 * key in the singular is the likeliest slip, and is refused with the
 * spellings `meant` knows.
 */
function relayToolsIn(
	section: Record<string, unknown>,
): KeyRead<readonly RelayTool[]> {
	const slipped = (key: string) =>
		meant("relayTools", key) || key === "relayTool" || meant("relayTool", key);
	if (Object.keys(section).some(slipped)) return { ok: false };
	const { relayTools } = section;
	if (relayTools === undefined) return { ok: true, value: undefined };
	if (!Array.isArray(relayTools) || relayTools.length > MOST_RELAYS) {
		return { ok: false };
	}
	const rows = relayTools.map(relayIn);
	const told = rows.filter((row) => row !== undefined);
	return told.length === rows.length &&
		new Set(told.map(({ tool }) => tool)).size === told.length
		? { ok: true, value: told }
		: { ok: false };
}

/** `retrievalTools` as `section` tells it, untold where it names none. */
function retrievalToolsIn(
	section: Record<string, unknown>,
): KeyRead<readonly string[]> {
	const slipped = (key: string) =>
		meant("retrievalTools", key) ||
		key === "retrievalTool" ||
		meant("retrievalTool", key);
	if (Object.keys(section).some(slipped)) return { ok: false };
	const { retrievalTools } = section;
	if (retrievalTools === undefined) return { ok: true, value: undefined };
	return areNames(retrievalTools, MOST_RETRIEVALS)
		? { ok: true, value: retrievalTools }
		: { ok: false };
}

/** The relays `loaded` settles: told, untold, or unread and how. */
export function settledRelayTools(
	loaded: ConfigLoadResult,
): SettledKey<readonly RelayTool[]> {
	return settledOne(loaded, relayToolsIn);
}

/** The retrieval tools `loaded` adds: told, untold, or unread and how. */
export function settledRetrievalTools(
	loaded: ConfigLoadResult,
): SettledKey<readonly string[]> {
	return settledOne(loaded, retrievalToolsIn);
}

/** What a machine's config tells the ledger of its place's tools. */
interface LedgerTools {
	readonly relays: readonly RelayTool[];
	readonly retrievals: readonly string[];
}

/**
 * What this machine tells the ledger, as the config `load` reads
 * settles it, unless the session's own: a key untold or unread names
 * nothing.
 */
export function toldLedgerTools(
	load: () => ConfigLoadResult = loadPackageConfigSync,
): LedgerTools {
	const loaded = load();
	return {
		relays: settledRelayTools(loaded).value ?? [],
		retrievals: settledRetrievalTools(loaded).value ?? [],
	};
}

/**
 * The tool a call of `name` with `args` ran, where `name` is one of
 * `relays` and an argument it names its tool by holds one.
 */
export function relayedTool(
	relays: readonly RelayTool[],
	name: string,
	args: unknown,
): string | undefined {
	const relay = relays.find(({ tool }) => tool === name);
	if (relay === undefined || !isRecord(args)) return undefined;
	return relay.by
		.map((argument) => args[argument])
		.find(
			(named): named is string => typeof named === "string" && named !== "",
		);
}
