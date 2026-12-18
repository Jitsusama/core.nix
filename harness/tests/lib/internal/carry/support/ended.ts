/**
 * A machine holding an ended hypha's scratch, and one ask to shed it,
 * for the tests of what `pi-carry shed` takes of the scratch and of a
 * temporary folder that lies apart from it.
 */

import { spawnSync } from "node:child_process";
import * as disk from "node:fs";
import { join } from "node:path";
import {
	type EndedLine,
	type EndedShed,
	shedEnded,
	shedEndedTemp,
} from "../../../../../lib/internal/carry/shed-ended.ts";
import { folder, removeAll } from "./machines.ts";

/** The hypha each of these asks is for. */
export const HYPHA = "QEST-20261203-AAAAAA";

/** Every folder these made, for the test that used them to remove after. */
export const made: string[] = [];

/**
 * Removes every folder these made, opening first what a case left
 * closed to its owner, which no removal could otherwise take.
 */
export function removeMade(): void {
	spawnSync("chmod", ["-R", "u+rwX", ...made], { stdio: "ignore" });
	removeAll(made);
}

/** A machine: its scratches, its hyphae's records and its own record of what it took. */
export function machine() {
	const home = folder(made, "home");
	const root = join(home, "scratch");
	const records = join(home, "hyphae");
	const state = join(home, "state", "ended-scratch");
	disk.mkdirSync(root, { recursive: true });
	return { home, root, records, state, scratch: join(root, HYPHA) };
}

/** Writes the hypha's record on the machine, saying `status`. */
export function recordSays(at: { records: string }, status: string): void {
	disk.mkdirSync(join(at.records, HYPHA), { recursive: true });
	disk.writeFileSync(
		join(at.records, HYPHA, "README.md"),
		`---\nid: ${HYPHA}\nstatus: ${status}\n---\n\n# A Hypha\n`,
	);
}

/** An ended hypha's scratch holding 11 bytes in two files, one in a folder. */
export function endedScratch(at: { records: string; scratch: string }): void {
	recordSays(at, "concluded");
	disk.mkdirSync(join(at.scratch, "tmp", "lab"), { recursive: true });
	disk.writeFileSync(join(at.scratch, "tmp", "lab", "out.o"), "built\n");
	disk.writeFileSync(join(at.scratch, "notes"), "kept\n");
}

/**
 * The folder temporary folders lie apart under on the machine, the
 * hypha's own in it holding 4 bytes.
 */
export function tempApart(at: { home: string }) {
	const temps = join(at.home, "temps");
	const temp = join(temps, HYPHA);
	disk.mkdirSync(join(temp, "lab"), { recursive: true });
	disk.writeFileSync(join(temp, "lab", "core"), "dump");
	return { temps, temp };
}

/** A machine one of whose asks has already listed a scratch that would go. */
export function machineThatListed() {
	const at = machine();
	disk.mkdirSync(at.state, { recursive: true });
	disk.writeFileSync(join(at.state, ".listed"), "");
	return at;
}

/** Asks the scratch shed; answers what was said and why it stays, if it does. */
export async function shed(
	at: { root: string; records: string; state: string },
	over: Partial<EndedShed> = {},
): Promise<{ lines: EndedLine[]; why: string | undefined }> {
	const lines: EndedLine[] = [];
	const why = await shedEnded({
		hypha: HYPHA,
		root: at.root,
		records: at.records,
		state: at.state,
		seated: () => undefined,
		working: () => [],
		say: (line) => lines.push(line),
		...over,
	});
	return { lines, why };
}

/**
 * Takes the hypha's temporary folder under `temps` as the machine's
 * own sweep of such folders does, its scratch left alone; answers
 * what was said and why it stays, if it does. `before` is whether a
 * pass of that sweep had listed one on the machine.
 */
export async function sweptTemp(
	at: { root: string; records: string; state: string },
	temps: string,
	before: boolean,
	over: Partial<Parameters<typeof shedEndedTemp>[0]> = {},
): Promise<{ lines: EndedLine[]; why: string | undefined }> {
	const lines: EndedLine[] = [];
	const why = await shedEndedTemp(
		{
			hypha: HYPHA,
			roots: [at.root],
			temps,
			records: at.records,
			state: at.state,
			seated: () => undefined,
			working: () => [],
			say: (line) => lines.push(line),
			...over,
		},
		before,
	);
	return { lines, why };
}

/** What the machine's record holds, each line without its time. */
export function recordedIn(state: string): object[] {
	return disk
		.readFileSync(join(state, "shed.jsonl"), "utf8")
		.trim()
		.split("\n")
		.map((line) => {
			const { at: _at, ...rest } = JSON.parse(line);
			return rest;
		});
}
