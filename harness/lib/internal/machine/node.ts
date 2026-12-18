/**
 * This machine's node, asked through `mycelium`: one run of it, and
 * the machines it lists.
 *
 * Both a page read at the person's own machine (`../web/home.ts`) and
 * the own-council gate's ask for another machine's rounds run the
 * node's command and read its list of machines, so the run and the
 * reading of the list are said once, here.
 */

import { execFile } from "node:child_process";
import { nodesMycelium } from "../../mesh/nodes-program.ts";
import { isRecord } from "../record.ts";
import { isMachineName } from "./machine.ts";

/** The most a listing of machines is read as. */
const MACHINES_MOST_BYTES = 16 * 1024 * 1024;

/** How a run of `mycelium` ended, and what it wrote. */
export interface NodeRan {
	/** Its exit code, or nothing where a signal ended it. */
	readonly code: number | null;
	readonly stdout: string;
	readonly stderr: string;
}

/**
 * Run `mycelium` with `words` from the root, and say how it ended.
 * `input` is written to its standard input, which is then closed.
 */
export function mycelium(
	words: readonly string[],
	limits: { wallMs: number; mostBytes: number },
	signal?: AbortSignal,
	input?: string | Uint8Array,
): Promise<NodeRan> {
	return new Promise((answer) => {
		const child = execFile(
			nodesMycelium(),
			[...words],
			{
				// From the root, as lib/mesh runs it, since a session's
				// folder may be a tree a sweep has taken.
				cwd: "/",
				encoding: "utf8",
				maxBuffer: limits.mostBytes,
				timeout: limits.wallMs,
				...(signal ? { signal } : {}),
			},
			(error, stdout, stderr) => {
				if (error === null) return answer({ code: 0, stdout, stderr });
				const code = typeof error.code === "number" ? error.code : null;
				answer({
					code,
					stdout,
					stderr: code === null ? `${stderr}${error.message}` : stderr,
				});
			},
		);
		if (input === undefined) return;
		// A run that ends before it reads says why by how it ended.
		child.stdin?.on("error", () => undefined);
		child.stdin?.end(input);
	});
}

/**
 * The node's listing of its machines (`mycelium machines -o json`),
 * as it wrote it, or nothing where it didn't answer within `wallMs`.
 */
export async function machinesListed(
	wallMs: number,
	signal?: AbortSignal,
): Promise<string | undefined> {
	const listed = await mycelium(
		["machines", "-o", "json"],
		{ wallMs, mostBytes: MACHINES_MOST_BYTES },
		signal,
	);
	return listed.code === 0 ? listed.stdout : undefined;
}

/** Each machine a listing holds, as the node wrote it; none where it reads as no listing. */
export function machinesIn(listing: string): Record<string, unknown>[] {
	let answer: unknown;
	try {
		answer = JSON.parse(listing);
	} catch {
		// No listing this reads: no machine is named.
		return [];
	}
	const machines =
		isRecord(answer) && isRecord(answer.Ok) ? answer.Ok.Machines : undefined;
	return Array.isArray(machines) ? machines.filter(isRecord) : [];
}

/** The names of the machines a listing holds. */
export function machineNames(listing: string): string[] {
	return machinesIn(listing)
		.map((one) => one.name)
		.filter(isMachineName);
}
