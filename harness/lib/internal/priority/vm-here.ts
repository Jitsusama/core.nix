/**
 * Which steps of a bash call run a VM on this machine, for the guard
 * that refuses one the lent builder could take (send.ts's
 * `refusedHere`). A VM here starves the person's desktop: on 30 October
 * ten of them took it to load 43, and prompts waited a minute.
 *
 * Each step is read alone, in the folder it runs in, so a step that
 * stays here speaks for itself and never for VM work beside it. Read
 * whole, one timed run, one run asking for a prompt or one dry run
 * anywhere in a command let every VM check beside it run here (council
 * 000033, F70). A timed run still stays here with what it wraps, which
 * is its own step.
 *
 * Where a step's shape can't be read, as past three groups deep or
 * where a word of it runs commands of its own (`$(...)`), it is read
 * as the whole command once was: all of it at once, from no folder,
 * after every move before it. That reading is coarse and known to be,
 * so the finer one never refuses less than it for want of
 * understanding a step.
 */

import { homedir } from "node:os";
import { stepsOf } from "../shell/steps.ts";
import { kindOf, type Where } from "./queue.ts";
import {
	MOST_SHELLS_DEEP,
	pastShellBodies,
	shellBodies,
} from "./shell-bodies.ts";
import { withoutComments } from "./steps.ts";
import { HERE_ONLY } from "./there.ts";

/** A step that runs a VM here, and the folder it runs in where known. */
export interface VmStep {
	readonly text: string;
	readonly cwd: string | undefined;
}

/**
 * The group a step opens with, past the words a compound command or a
 * function's name puts before one: `( ... )` or `{ ...; }`, whose steps
 * the shell runs as its own.
 */
const OPENS_GROUP =
	/^\s*(?:(?:do|then|else|elif|if|while|until|!|time)\s+)*(?:(?:function\s+[\w-]+(?:\s*\(\s*\))?|[\w-]+\s*\(\s*\))\s*)?([({])/;

/** A step that runs commands of its own inside a word, which no step here reads. */
const SUBSTITUTES = /\$\(|`/;

/** A step that moves to a folder, kept to read a step whose folder is unknown. */
const MOVES = /^\s*cd(?:\s|$)/;

/** Where a step is read: its folder where known, the moves before it, how deep. */
interface At {
	readonly folder: string | undefined;
	readonly moves: readonly string[];
	readonly depth: number;
	readonly where: Where;
}

/**
 * Whether `command`, read whole and from no folder, runs a VM here as
 * the queue would read it. A flag that keeps a run here
 * ({@link HERE_ONLY}) anywhere in it makes it none.
 */
export function runsVmHere(
	command: string,
	timedProjects: readonly string[],
): boolean {
	return runsVm(command, command, { home: homedir(), timedProjects });
}

/**
 * Whether the step `text` runs a VM, read as `read`: itself, or itself
 * after the moves before it.
 */
function runsVm(text: string, read: string, where: Where): boolean {
	const kind = kindOf(read, where);
	if (kind !== "vm-check" && kind !== "vm-test") return false;
	return !text.split(/\s+/).some((word) => HERE_ONLY.has(word));
}

/**
 * Each step of `command`, run from `cwd`, that runs a VM here, read
 * alone in the folder it runs in: the steps the shell runs at the top,
 * those of a group or a function's body a step opens with, and those of
 * a shell's one quoted word (`shellBodies`). A timed run is read with
 * the shell it wraps, whatever stands before it. Comments and heredocs'
 * bodies are no steps. A step whose folder can't be followed, as after
 * `cd "$there"`, is read after the moves before it, as the whole
 * command once was, so a timed run reached that way still stays.
 *
 * Nothing for a command whose steps can't be read, as one holding a
 * here-string. `refusedHere` reads every command whole as well, as it
 * always did, so a step misread here never lets through what that
 * reading refuses.
 */
export function vmStepsHere(
	command: string,
	cwd: string,
	timedProjects: readonly string[],
	home = homedir(),
): VmStep[] | undefined {
	return vmStepsWithin(withoutComments(command), {
		folder: cwd,
		moves: [],
		depth: 0,
		where: { home, timedProjects },
	});
}

/** {@link vmStepsHere} of what runs at `at`: a command, a group or a shell's word. */
function vmStepsWithin(command: string, at: At): VmStep[] | undefined {
	const steps = stepsOf(command, at.folder ?? "/", at.where.home);
	if (!steps) return undefined;
	const vms: VmStep[] = [];
	const moves = [...at.moves];
	for (const step of steps) {
		const folder = at.folder === undefined ? undefined : step.cwd;
		vms.push(...vmsOfStep(step.text, { ...at, folder, moves: [...moves] }));
		if (MOVES.test(step.text)) moves.push(moveOf(step.text));
	}
	return vms;
}

/**
 * A move as the steps after it are read with: `cd` and the first word
 * of where to, with nothing that opens a quote or a group, so no other
 * word on its line speaks for them and none of them is read as quoted.
 */
function moveOf(step: string): string {
	const words = step.trim().split(/\s+/).slice(0, 2).join(" ");
	return words.replace(/["'`(){}]/g, "");
}

/** The VM steps of one step: itself, or those of the group or shells it runs. */
function vmsOfStep(text: string, at: At): VmStep[] {
	const whole: VmStep = { text, cwd: at.folder };
	const there =
		at.folder === undefined ? at.where : { ...at.where, cwd: at.folder };
	const after = (read: string): string =>
		at.folder === undefined ? [...at.moves, read].join("\n") : read;
	const alone = (): VmStep[] =>
		runsVm(text, after(text), there) ? [whole] : [];
	const coarsely = (): VmStep[] =>
		runsVm(text, [...at.moves, text].join("\n"), at.where) ? [whole] : [];
	const within = (parts: readonly string[]): VmStep[] => {
		const read = parts.map((part) =>
			vmStepsWithin(part, { ...at, depth: at.depth + 1 }),
		);
		return read.includes(undefined)
			? coarsely()
			: read.flatMap((found) => found ?? []);
	};

	if (OPENS_GROUP.test(text)) {
		const group = at.depth < MOST_SHELLS_DEEP ? groupOf(text) : undefined;
		return group ? within(group) : coarsely();
	}
	const bodies = shellBodies(text);
	// What the step runs itself, apart from what its shells are given:
	// a timed run stays here with the shell it wraps, and VM work of
	// the step's own is the step.
	const own = bodies.length === 0 ? text : pastShellBodies(text);
	if (SUBSTITUTES.test(own)) return coarsely();
	if (bodies.length === 0) return alone();
	const kind = kindOf(after(own), there);
	if (kind === "timed-run" || kind === "stamp") return [];
	if (runsVm(text, after(own), there)) return [whole];
	if (at.depth >= MOST_SHELLS_DEEP) return coarsely();
	return within(bodies.map(withoutComments));
}

/**
 * What the group a step opens with holds and what follows its closer,
 * each a command of its own, or nothing where the group never closes.
 * The closer is the one that matches, so a `case` arm's `)` ends a
 * group early and leaves the rest to be read as it stands, whatever
 * redirection or joining word it opens with.
 */
function groupOf(step: string): string[] | undefined {
	const opened = OPENS_GROUP.exec(step);
	if (!opened) return undefined;
	const from = opened[0].length;
	const closes = closerOf(step, from, opened[1] === "(" ? "()" : "{}");
	if (closes === undefined) return undefined;
	return [step.slice(from, closes), step.slice(closes + 1)];
}

/** Where the group opened before `from` closes, past quoted words and groups inside it. */
function closerOf(
	text: string,
	from: number,
	[open, close]: string,
): number | undefined {
	let depth = 1;
	for (let at = from; at < text.length; at += 1) {
		const char = text[at];
		if (char === "\\") at += 1;
		else if (char === "'" || char === '"') at = quoteEnd(text, at);
		else if (char === open) depth += 1;
		else if (char === close) depth -= 1;
		if (depth === 0) return at;
	}
	return undefined;
}

/** Where the quoted word opening at `at` ends, or the text's end when it never does. */
function quoteEnd(text: string, at: number): number {
	if (text[at] === "'") {
		const end = text.indexOf("'", at + 1);
		return end < 0 ? text.length : end;
	}
	let end = at + 1;
	while (end < text.length && text[end] !== '"') {
		end += text[end] === "\\" ? 2 : 1;
	}
	return end;
}
