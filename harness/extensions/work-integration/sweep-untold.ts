/**
 * What a sweep took and couldn't tell its holders, kept until a sweep
 * can.
 *
 * A host's sweep tells holders over the handle of the load that started
 * it, and pi refuses that handle once its conversation reloads or
 * closes, which a run of minutes can outlive. On 16 December a host
 * reloaded a minute before a session's sweep ended: 35 taken trees and
 * 7 deleted branches were told to nobody, for good, since no sweep said
 * a take twice. The sweeper outside the hosts tells by writing the
 * quests itself, and where its walk of them throws it left the same.
 *
 * So a tell that throws leaves what the run took in a file of its own,
 * in a folder beside the sweep's log, and every sweep on the machine
 * that comes to run, in whichever pi, says what waits there before it
 * begins, one that then rests included, and removes each file it said.
 * One stood down before it runs, for a call or for the sweeper outside
 * the hosts, says nothing. Each sweep's takes have their own file, so
 * two that fail at once lose neither's, and each file is told by
 * itself, the oldest first, so a holder is never told one sweep's
 * deleted branches with another's trees.
 *
 * Told is a tell that returned, as it is of a sweep's own takes: a
 * host's holder forgets after its handler returns, and one that then
 * fails, or a quest it can't write, says so in its own journal and is
 * not told again (extensions/quest-workflow/claims.ts). With no holder
 * loaded the tell returns too.
 *
 * Holders may hear of a take twice, where two pis tell at one moment
 * or one ends between telling and removing. A holder forgets a tree it
 * no longer lists at no cost, and names a ref it already named once,
 * where never hearing is the fault this mends. They hear of it late,
 * too, and from a sweep in another conversation: a tree cut again at a
 * taken path stands, so it stays listed. A deleted branch made again
 * since may lose its alias in the quest that listed the taken tree on
 * it, until that quest lists a tree on it again.
 */

import { randomBytes } from "node:crypto";
import { existsSync, readdirSync, rmSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import type { SweptAside } from "../../lib/core/work/events.ts";
import { readPlainAll } from "../../lib/core/work/plain-file.ts";
import type { WorkStateName } from "../../lib/core/work/work-names.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { writeWhole } from "../../lib/internal/write-whole.ts";

/**
 * The folder, beside the sweep's log, where takes nobody was told of
 * wait: a name the list of work names says is written in the work
 * state folder, so no sweep says it is unknown.
 */
const UNTOLD = "sweep-untold" satisfies WorkStateName;

/** What a sweep says of takes a holder couldn't be told of, in its log. */
const WAITS_FOR = "the next sweep";

/** What a sweep took, as its holders are told. */
interface Took {
	paths: readonly string[];
	branchesGone: readonly string[];
	asides: readonly SweptAside[];
}

/** How a sweep's runner tells holders what was taken. */
type Tell = (
	paths: readonly string[],
	branchesGone: readonly string[],
	asides: readonly SweptAside[],
) => void | Promise<void>;

/** A runner's journal, where it has one beside the sweep's log. */
type Journal = ((why: string) => void) | undefined;

/**
 * Tell holders, through `tell`, what `took` names, where it names
 * anything. Where the tell throws, what was taken is kept beside the
 * sweep's log in `dir` for the next sweep to say, and said in
 * `journal` too. Never throws: it answers the line for the sweep's
 * log, or none where the tell returned.
 */
export async function tellOrKeep(
	dir: string,
	tell: Tell,
	took: Took,
	journal?: Journal,
): Promise<Record<string, unknown> | undefined> {
	const { paths, branchesGone, asides } = took;
	if (paths.length + branchesGone.length + asides.length === 0) {
		return undefined;
	}
	try {
		await tell(paths, branchesGone, asides);
		return undefined;
	} catch (error) {
		// The trees are gone either way, and a holder that still lists one
		// lists a path to nothing until the next sweep says so; the line
		// says how many trees and deleted branches wait for it.
		return journalled(journal, {
			...counted("unforgotten", [took], messageOf(error)),
			...kept(join(dir, UNTOLD), took),
		});
	}
}

/**
 * Tell holders, through `tell`, what earlier sweeps took and couldn't
 * say, which waits beside the sweep's log in `dir`: each sweep's takes
 * by themselves, the oldest first, each removed once said. A tell that
 * throws leaves its takes and every later sweep's waiting, counted as
 * `unretold` and said in `journal` too. Never throws: it answers the
 * line for the sweep's log, or none where nothing was said.
 */
export async function tellWaiting(
	dir: string,
	tell: Tell,
	journal?: Journal,
): Promise<Record<string, unknown> | undefined> {
	const files = waitingIn(join(dir, UNTOLD));
	const told: Took[] = [];
	let passedOver = 0;
	let unremoved: string | undefined;
	const line = (rest: Record<string, unknown> = {}) => ({
		...(told.length === 0 ? {} : counted("retold", told)),
		...(unremoved === undefined ? {} : { unremoved }),
		...(passedOver === 0 ? {} : { passedOver }),
		...rest,
	});
	for (const [at, file] of files.entries()) {
		// Read as its turn comes, since another pi may have said it by
		// then. One that stands and reads as no sweep's takes is left
		// and counted: a later harness wrote it, or a hand.
		const took = tookIn(file);
		if (took === undefined) {
			if (existsSync(file)) passedOver += 1;
			continue;
		}
		try {
			// Removed in the turn the tell returns in where it waits on
			// nothing, as a host's doesn't, so the sweeps two conversations
			// begin at one moment tell once between them.
			const telling = tell(took.paths, took.branchesGone, took.asides);
			if (telling !== undefined) await telling;
		} catch (error) {
			const later = files.slice(at + 1).flatMap((one) => tookIn(one) ?? []);
			const unretold = counted("unretold", [took, ...later], messageOf(error));
			return journalled(journal, line({ ...unretold, waitsFor: WAITS_FOR }));
		}
		told.push(took);
		try {
			rmSync(file, { force: true });
		} catch (error) {
			// Told, and its file stands: the next sweep says it again,
			// which costs its holders nothing.
			unremoved = messageOf(error);
		}
	}
	return told.length === 0 ? undefined : line();
}

/**
 * `line`, said in the runner's `journal` too where it has one: the
 * log lies in the folder the takes are kept in, and a disk that takes
 * neither would leave no word of them.
 */
function journalled(
	journal: Journal,
	line: Record<string, unknown>,
): Record<string, unknown> {
	try {
		journal?.(`holders weren't told what was taken: ${JSON.stringify(line)}`);
	} catch {
		// A journal that takes no line: the log holds it.
	}
	return line;
}

/**
 * How many trees and deleted branches `tooks` name between them, as
 * the sweep's log says them under `word`, with `why` where they went
 * unsaid, and how many trees' work went aside where any did.
 */
function counted(
	word: "unforgotten" | "unretold" | "retold",
	tooks: readonly Took[],
	why?: string,
): Record<string, unknown> {
	const sum = (of: (took: Took) => number): number =>
		tooks.reduce((so, took) => so + of(took), 0);
	const asides = sum((took) => took.asides.length);
	return {
		[word]: sum((took) => took.paths.length),
		[`${word}Branches`]: sum((took) => took.branchesGone.length),
		...(why === undefined ? {} : { why }),
		...(asides === 0 ? {} : { [`${word}Asides`]: asides }),
	};
}

/**
 * Keep `took` in a file of its own in `folder`, answering what the
 * sweep's line says of it: that it waits for the next sweep, or why it
 * couldn't be kept, which leaves it told to nobody.
 */
function kept(folder: string, took: Took): Record<string, unknown> {
	// Named by when it was kept, so they are said oldest first; two kept
	// in one millisecond in either order.
	const name = `${Date.now()}-${randomBytes(4).toString("hex")}.json`;
	try {
		writeWhole(join(folder, name), JSON.stringify(took), { durable: true });
		return { waitsFor: WAITS_FOR };
	} catch (error) {
		return { unkept: messageOf(error) };
	}
}

/** The files that wait in `folder`, by name, so the oldest is first. */
function waitingIn(folder: string): string[] {
	try {
		return readdirSync(folder)
			.filter((name) => name.endsWith(".json"))
			.sort()
			.map((name) => join(folder, name));
	} catch {
		// No folder, or one that can't be listed: nothing to say from it.
		return [];
	}
}

/**
 * The takes the file at `file` holds, or none where it holds no such
 * thing. Read only where a plain file stands, so a pipe or a link of
 * that name holds no sweep. A tree's path is whole or the file says
 * nothing: a holder forgets what lies under each, and a path in part
 * lies above trees no sweep took.
 */
function tookIn(file: string): Took | undefined {
	let said: unknown;
	try {
		said = JSON.parse(readPlainAll(file)?.toString("utf8") ?? "");
	} catch {
		// Gone since it was listed, or no JSON: it says nothing.
		return undefined;
	}
	if (!isRecord(said)) return undefined;
	const paths = names(said.paths);
	const branchesGone = names(said.branchesGone);
	if (paths === undefined || branchesGone === undefined) return undefined;
	if (!paths.every(isAbsolute) || !Array.isArray(said.asides)) return undefined;
	// An aside said in part names no ref or no one tree, so it is left out.
	return { paths, branchesGone, asides: said.asides.filter(isAside) };
}

/** `value` as a list of names, where it is one. */
function names(value: unknown): string[] | undefined {
	return Array.isArray(value) &&
		value.every((one): one is string => typeof one === "string")
		? value
		: undefined;
}

/** Whether `value` says where a tree's work went, whole. */
function isAside(value: unknown): value is SweptAside {
	return (
		isRecord(value) &&
		typeof value.path === "string" &&
		isAbsolute(value.path) &&
		typeof value.ref === "string" &&
		typeof value.checkout === "string"
	);
}

/** What an error says, whatever was thrown. */
function messageOf(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}
