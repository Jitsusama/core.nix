/**
 * The count of machines whose mycelium node is more than an hour
 * behind the newest build any machine runs, read from this machine's
 * node with no pi session, as a timer or a hand does.
 *
 * It asks the node which machines there are (`mycelium machines`),
 * asks each ready one how the take of the build it runs went
 * (`mycelium stood`, a few at a time), reads what the checked commit
 * is now from core's remote where git reaches it, and prints the count
 * `lib/mesh/behind-green.ts` describes. A machine that doesn't answer
 * how its take went is counted by what the list says of its last take,
 * and failing that by the build it says it runs.
 * `--json` writes the count whole, for a reader to check a row against.
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/behind-green.ts [--json <file>] [--remote <url>]
 */

import { execFile } from "node:child_process";
import { writeFileSync } from "node:fs";
import { isRecord } from "../lib/internal/record.ts";
import {
	type Behind,
	behindOf,
	type Machine,
	renderBehind,
	type Stood,
	type Taken,
} from "../lib/mesh/behind-green.ts";
import { nodesMycelium } from "../lib/mesh/nodes-program.ts";

/** Where core's checked commit is read from. */
const REMOTE = "https://github.com/Jitsusama/core.nix";
const GREEN = "refs/mycelium/green";
/** How long the node may take to list the machines, or git to answer. */
const LIST_MS = 30_000;
/** How long one machine may take to say how its take went. */
const STOOD_MS = 20_000;
/** How many machines are asked at once. */
const AT_ONCE = 8;
const OUTPUT_BYTES = 64 * 1024 * 1024;

/** What a program printed, or undefined where it failed, was slow or is missing. */
export type Ask = (
	program: string,
	args: readonly string[],
	withinMs: number,
) => Promise<string | undefined>;

/** Ask a program on this machine. */
export const ask: Ask = (program, args, withinMs) =>
	new Promise((resolve) => {
		execFile(
			program,
			[...args],
			{ encoding: "utf8", timeout: withinMs, maxBuffer: OUTPUT_BYTES },
			(error, out) => resolve(error ? undefined : out),
		);
	});

function parsed(text: string | undefined): unknown {
	if (text === undefined) return undefined;
	try {
		return JSON.parse(text);
	} catch {
		return undefined;
	}
}

function text(value: unknown): string | undefined {
	return typeof value === "string" && value !== "" ? value : undefined;
}

function number(value: unknown): number | undefined {
	return typeof value === "number" ? value : undefined;
}

/** A machine's last take in the list's word of it, where it says one. */
function takenIn(value: unknown): Taken | undefined {
	if (!isRecord(value)) return undefined;
	return {
		kind: text(value.kind),
		ended: text(value.ended),
		at: text(value.at),
		path: text(value.path),
	};
}

/** The machines in what `mycelium machines -o json` printed, or undefined where it isn't that. */
export function machinesIn(printed: string | undefined): Machine[] | undefined {
	const answer = parsed(printed);
	const ok = isRecord(answer) ? answer.Ok : undefined;
	const list = isRecord(ok) ? ok.Machines : undefined;
	if (!Array.isArray(list)) return undefined;
	return list.flatMap((one): Machine[] => {
		const name = isRecord(one) ? text(one.name) : undefined;
		if (!isRecord(one) || name === undefined) return [];
		const taken = takenIn(one.taken);
		return [
			{
				name,
				state: text(one.state) ?? "",
				revision: number(one.revision),
				madeBy: text(one.made_by),
				holds: number(one.holds),
				...(taken === undefined ? {} : { taken }),
			},
		];
	});
}

/** What `mycelium stood` printed of one machine, or undefined where it isn't that. */
export function stoodIn(printed: string | undefined): Stood | undefined {
	const answer = parsed(printed);
	const machine = isRecord(answer) ? text(answer.machine) : undefined;
	if (!isRecord(answer) || machine === undefined) return undefined;
	return {
		machine,
		commit: text(answer.commit),
		revision: number(answer.revision),
		took: text(answer.took),
		wentBack: text(answer.went_back),
	};
}

/** Each machine's answer, a few asked at a time. */
async function stoodOf(
	asks: Ask,
	machines: readonly string[],
): Promise<Stood[]> {
	const left = [...machines];
	const stood: Stood[] = [];
	const one = async (): Promise<void> => {
		for (let name = left.shift(); name !== undefined; name = left.shift()) {
			const said = stoodIn(
				await asks(nodesMycelium(), ["stood", name, "-o", "json"], STOOD_MS),
			);
			if (said !== undefined) stood.push(said);
		}
	};
	await Promise.all(Array.from({ length: AT_ONCE }, one));
	return stood;
}

/** The count now, or undefined where this machine's node lists no machines. */
export async function count(opts: {
	now: number;
	ask?: Ask;
	remote?: string;
}): Promise<Behind | undefined> {
	const asks = opts.ask ?? ask;
	const machines = machinesIn(
		await asks(nodesMycelium(), ["machines", "-o", "json"], LIST_MS),
	);
	if (machines === undefined) return undefined;
	const ready = machines
		.filter((one) => one.state === "ready")
		.map((one) => one.name);
	const [stood, remote] = await Promise.all([
		stoodOf(asks, ready),
		asks("git", ["ls-remote", opts.remote ?? REMOTE, GREEN], LIST_MS),
	]);
	const green = /^[0-9a-f]{40}(?=\s)/.exec(remote ?? "")?.[0];
	return behindOf({ machines, stood, now: opts.now, green });
}

/** The count as a report's section, saying so where the node gave none. */
export async function section(opts: {
	now: number;
	ask?: Ask;
}): Promise<string> {
	const counted = await count(opts);
	return counted === undefined
		? "# Nodes Behind Green\n\nNot read: this machine's node listed no machines.\n"
		: renderBehind(counted);
}

async function main(): Promise<void> {
	const args = process.argv.slice(2);
	const option = (name: string) => {
		const index = args.indexOf(name);
		return index >= 0 ? args[index + 1] : undefined;
	};
	const remote = option("--remote");
	const counted = await count({
		now: Date.now(),
		...(remote ? { remote } : {}),
	});
	if (counted === undefined) {
		console.error("This machine's node listed no machines.");
		process.exit(1);
	}
	const json = option("--json");
	if (json) writeFileSync(json, `${JSON.stringify(counted, null, "\t")}\n`);
	console.log(renderBehind(counted));
}

if (import.meta.main) {
	await main();
}
