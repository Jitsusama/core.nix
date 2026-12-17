/**
 * A UTC day's recalls on this machine, counted: how many named a record
 * another machine keeps, and how long this machine's node took over
 * each.
 *
 * A recall reads the quests its own machine holds and asks its node
 * which other machines' records say the same words
 * (extensions/mesh-workflow/tools/recall-far.ts). Each is kept as a
 * line of its day (lib/mesh/recall-kept.ts), so whether cells find
 * context kept on a machine other than their own is counted from a
 * record and not judged from messages. It reads the lines and writes
 * nothing. A day's measure says the same count of the day before, as
 * a section (measure.ts).
 *
 * Usage: node scripts/recalls-elsewhere.ts [--day YYYY-MM-DD] [--mesh DIR]
 *
 * With no day it counts the last whole UTC day; with no folder, this
 * machine's mesh.
 */

import { readFileSync } from "node:fs";
import { thisMachine } from "../lib/internal/machine/machine.ts";
import { stateDir } from "../lib/internal/paths.ts";
import { isRecord } from "../lib/internal/record.ts";
import { recallsFile } from "../lib/mesh/recall-kept.ts";
import { count } from "../lib/ui/count.ts";

const DAY_MS = 24 * 60 * 60 * 1000;

/** A day's recalls, counted. */
export interface RecallsCount {
	/** The lines that are a recall. */
	readonly recalls: number;
	/** The lines that are none: cut short, or no line of this shape. */
	readonly unread: number;
	/** The recalls that named a record another machine keeps. */
	readonly elsewhere: number;
	/** How many recalls named a record on each such machine. */
	readonly machines: ReadonlyMap<string, number>;
	/** The recalls whose node was asked for other machines' records. */
	readonly asked: number;
	/** Those where it asked a machine other than its own. */
	readonly reached: number;
	/** Those where a machine it asked said nothing. */
	readonly silent: number;
	/** Those where it named no machine, by why. */
	readonly none: ReadonlyMap<string, number>;
	/** How long the node took over each recall that asked it, shortest first. */
	readonly ms: readonly number[];
}

/** A whole number a line holds, or nought. */
function whole(value: unknown): number {
	return typeof value === "number" && Number.isSafeInteger(value) && value > 0
		? value
		: 0;
}

/** `by` with one more counted under `key`. */
function oneMore(by: Map<string, number>, key: string): void {
	by.set(key, (by.get(key) ?? 0) + 1);
}

/** The machines other than the asker's that a recall's records are kept on. */
function machinesOf(found: unknown): Set<string> {
	const machines = new Set<string>();
	for (const one of Array.isArray(found) ? found : []) {
		if (isRecord(one) && typeof one.machine === "string") {
			machines.add(one.machine);
		}
	}
	return machines;
}

/** The recalls a day's file `text` holds, counted. */
export function recallsCounted(text: string): RecallsCount {
	const machines = new Map<string, number>();
	const none = new Map<string, number>();
	const ms: number[] = [];
	let [recalls, unread, elsewhere, reached, silent] = [0, 0, 0, 0, 0];
	for (const line of text.split("\n")) {
		if (line.trim() === "") continue;
		let kept: unknown;
		try {
			kept = JSON.parse(line);
		} catch {
			// A line cut short as its machine stopped: counted, never guessed at.
			kept = undefined;
		}
		if (!isRecord(kept) || typeof kept.asker !== "string") {
			unread += 1;
			continue;
		}
		recalls += 1;
		const on = machinesOf(kept.found);
		if (on.size > 0) elsewhere += 1;
		for (const machine of on) oneMore(machines, machine);
		const { node } = kept;
		if (!isRecord(node)) continue;
		ms.push(whole(node.ms));
		if (whole(node.asked) > 0) reached += 1;
		if (whole(node.silent) > 0) silent += 1;
		if (typeof node.none === "string") oneMore(none, node.none);
	}
	ms.sort((a, b) => a - b);
	return {
		recalls,
		unread,
		elsewhere,
		machines,
		asked: ms.length,
		reached,
		silent,
		none,
		ms,
	};
}

/** The time `share` of the sorted `ms` are within. */
function within(ms: readonly number[], share: number): number {
	return ms[Math.min(ms.length - 1, Math.ceil(ms.length * share) - 1)] ?? 0;
}

/** `by` as `a 2, b 1`, the most first, then by name. */
function listed(by: ReadonlyMap<string, number>): string {
	return [...by]
		.sort(([a, x], [b, y]) => y - x || a.localeCompare(b))
		.map(([key, times]) => `${key} ${times}`)
		.join(", ");
}

/** A day's count as `machine` says it, a line a fact. */
export function formatRecallsCount(
	machine: string,
	day: string,
	counted: RecallsCount,
): string {
	const { recalls, unread, elsewhere, asked, reached, silent, ms } = counted;
	const lines = [
		`Recalls on ${machine} on ${day} (UTC): ${recalls}${unread > 0 ? `, and ${count(unread, "line")} that couldn't be read` : ""}.`,
		`Named a record another machine keeps: ${elsewhere}${elsewhere > 0 ? ` (on ${listed(counted.machines)})` : ""}.`,
		`Asked this machine's node: ${asked}. It asked another machine for ${reached}, a machine it asked was silent in ${silent}, and it named no machine in ${asked - reached}${counted.none.size > 0 ? ` (${listed(counted.none)})` : ""}.`,
	];
	if (ms.length > 0) {
		lines.push(
			`The node took, over ${count(ms.length, "recall")}: half within ${within(ms, 0.5)} ms, nine in ten within ${within(ms, 0.9)} ms, the longest ${ms.at(-1)} ms.`,
		);
	}
	return `${lines.join("\n")}\n`;
}

/** What the count leaves out, said under it in a day's measure. */
const KNOWN_WRONG =
	"Known wrong: it counts this machine's recalls alone, so the realm's count is each machine's added. A recall by a harness from before the line was kept leaves none, and a node from before the ask names no machine (`older`).";

/** Whether `error` is a file that isn't there. */
function isAbsent(error: unknown): boolean {
	return isRecord(error) && error.code === "ENOENT";
}

/**
 * What the recalls kept in `mesh` say of `day`, as the section a day's
 * measure holds; this machine's mesh and name unless given. A day with
 * no file is said as that, since a machine where nothing recalled
 * keeps none, and a file that can't be read is said with why: the
 * sections before it are made already.
 */
export function recallsSection(
	day: string,
	mesh: string = stateDir("mesh-workflow"),
	machine: string = thisMachine(),
): string {
	let said: string;
	try {
		const file = recallsFile(mesh, Date.parse(`${day}T00:00:00Z`));
		said = formatRecallsCount(
			machine,
			day,
			recallsCounted(readFileSync(file, "utf8")),
		);
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		said = isAbsent(error)
			? `No recall was kept on ${machine} on ${day} (UTC).`
			: `Not counted for ${day}: ${why}`;
	}
	return [
		"## Recalls That Named Another Machine's Record",
		"",
		said.trimEnd(),
		"",
		KNOWN_WRONG,
		"",
	].join("\n");
}

const USAGE =
	"Usage: node scripts/recalls-elsewhere.ts [--day YYYY-MM-DD] [--mesh DIR]";

/** What `args` ask: a day and a folder, or why they ask nothing. */
export function asked(
	args: readonly string[],
	now: number,
): { readonly day: string; readonly mesh?: string } | string {
	let day = new Date(now - DAY_MS).toISOString().slice(0, 10);
	let mesh: string | undefined;
	for (let at = 0; at < args.length; at += 2) {
		const [name, value] = [args[at], args[at + 1]];
		if (value === undefined || value.startsWith("--")) {
			return `${name} wants a value`;
		}
		if (name === "--day" && /^\d{4}-\d{2}-\d{2}$/u.test(value)) day = value;
		else if (name === "--mesh") mesh = value;
		else return `Not an option this takes: ${name} ${value}`;
	}
	return { day, ...(mesh === undefined ? {} : { mesh }) };
}

function main(): void {
	const wanted = asked(process.argv.slice(2), Date.now());
	if (typeof wanted === "string") {
		console.error(`${wanted}\n${USAGE}`);
		process.exit(2);
	}
	const file = recallsFile(
		wanted.mesh ?? stateDir("mesh-workflow"),
		Date.parse(`${wanted.day}T00:00:00Z`),
	);
	let text: string;
	try {
		text = readFileSync(file, "utf8");
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		console.error(
			`No recall was kept for ${wanted.day}, or its day's file can't be read: ${why}`,
		);
		process.exit(1);
	}
	process.stdout.write(
		formatRecallsCount(thisMachine(), wanted.day, recallsCounted(text)),
	);
}

if (import.meta.main) main();
