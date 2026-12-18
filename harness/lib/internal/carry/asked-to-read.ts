/**
 * The forms of pi-carry a program asks to read this machine and
 * change nothing that stays on it: `left`, whether each session here
 * left by a carry (left.ts), `brings`, whether a carry would bring a
 * folder (brings.ts), and `reads` and `packs`, which a session's
 * own carry runs inside that session's fence to read a checkout and
 * make its bundle and patch (fenced-forms.ts). With them,
 * `packs-tree`, which a carry leaving a cloud room runs for each of
 * its trees, a process each, to make that tree's bundle and patch
 * where the carry would (tree-hand.ts); `takes`, the line of what
 * this pi-carry's arrival takes (arrival-takes.ts); and `begins`,
 * the folder a start made again begins a session in (begins.ts).
 * Each answers and exits by itself, so the script asks here once and
 * goes on only where none was asked.
 */

import { homedir } from "node:os";
import { sessionsDir } from "../paths.ts";
import { takesSaid } from "./arrival-takes.ts";
import { beginsOf } from "./begins.ts";
import { bringsAsked } from "./brings.ts";
import { fencedFormAsked } from "./fenced-forms.ts";
import { ASKED_WRONGLY, NO_BEGINNING } from "./help.ts";
import { leftAsked } from "./left.ts";
import { packsTreeAsked } from "./tree-hand.ts";

/** A session's id as a done file's name may hold it. */
export const SESSION_ID = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

type Words = Readonly<Record<string, string | undefined>>;

/** Says `why` on a line of its own and exits with `code`. */
function failed(why: string, code: number): never {
	process.stdout.write(`${JSON.stringify({ kind: "failed", why })}\n`);
	process.exit(code);
}

/**
 * Answers `takes` and exits: this machine's line (exit 0), or how
 * to ask where anything was said with it (exit
 * {@link ASKED_WRONGLY}).
 */
function takesAsked(positionals: readonly string[], values: Words): never {
	const more = Object.values(values).some((word) => word !== undefined);
	if (positionals.length > 1 || more) {
		failed("Say it alone: pi-carry takes.", ASKED_WRONGLY);
	}
	process.stdout.write(`${takesSaid()}\n`);
	process.exit(0);
}

/**
 * Answers `begins` and exits. It prints the folder a start made
 * again begins in, or nothing where a plain start reads what there
 * is (exit 0 each); a line of why where no start is led to the
 * session (exit {@link NO_BEGINNING}); and how to ask where it was
 * asked wrongly (exit {@link ASKED_WRONGLY}).
 */
function beginsAsked(positionals: readonly string[], values: Words): never {
	const { session, to, from, by, why } = values;
	const more = [to, from, by, why].some((word) => word !== undefined);
	if (
		positionals.length > 1 ||
		more ||
		session === undefined ||
		!SESSION_ID.test(session)
	) {
		failed(
			"Say which session's start made again it is, alone: pi-carry begins --session <id>.",
			ASKED_WRONGLY,
		);
	}
	const begins = beginsOf(sessionsDir(homedir()), session);
	if (begins === undefined) process.exit(0);
	if ("why" in begins) {
		failed(
			`No start made again is led to ${session}: ${begins.why}.`,
			NO_BEGINNING,
		);
	}
	process.stdout.write(`${begins.folder}\n`);
	process.exit(0);
}

/**
 * Answers `left`, `brings`, `reads`, `packs`, `packs-tree`, `takes`
 * or `begins` and exits, where `positionals` ask one; else nothing.
 */
export async function askedToRead(
	positionals: readonly string[],
	values: Words,
): Promise<void> {
	if (positionals[0] === "takes") takesAsked(positionals, values);
	if (positionals[0] === "begins") beginsAsked(positionals, values);
	if (positionals[0] === "left") await leftAsked(positionals, values);
	if (positionals[0] === "brings") await bringsAsked(positionals, values);
	await packsTreeAsked(positionals);
	await fencedFormAsked(positionals, values);
}
