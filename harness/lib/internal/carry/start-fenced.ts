/**
 * The checkout a session was started in, read and taken through runs
 * inside that session's fence, where its git settings are ones a
 * fenced command can write.
 *
 * The carry's own git runs as the person, outside every fence, and
 * git starts what a checkout's settings name. The fence keeps those
 * settings read-only only in the folders it guards, so a checkout
 * anywhere else was left behind (start-folder.ts): a clone in a
 * hypha's scratch, or one a person keeps outside `~/src`. Here it
 * goes. Its read, and the bundle and the patch a tree goes by, are
 * made by pi-carry itself, run inside the session's fence
 * (fenced-run.ts, fenced-forms.ts), where what the settings name has
 * what the session's own commands had and no more. So the code that
 * reads and takes a checkout the fence keeps is the code that reads
 * and takes this one; only where it runs differs.
 *
 * What comes back is a stranger's. The pi-carry inside the fence is
 * this package's, but it runs where a fenced command chose the `git`
 * on its `PATH` and may write every file it reads, so nothing it
 * says is trusted. It says everything on its standard output, which
 * is read to a size and never past it. Of its read, only which of
 * the kinds a read answers is taken, a count as a number (how many
 * files never added go, and how many stay for their age, with no
 * name of one: older-files.ts), and its
 * why cut to a length, its control characters shown as codes, said
 * inside quotes it can't close and marked as unchecked; the
 * checkout's top and the worktrees linked to it are read here, from
 * the disk, and never taken from it. Of its pack, the line that
 * leads it is held to what a done file's tree may say
 * (handover.ts), and refused where git would read a name in it as a
 * flag; its bundle and its patch are bytes cut from the carry's own
 * copy of that output at the sizes the line gives, which must add up
 * to the whole of it, each within what the share carries. No setting
 * and no hook goes with them: a done file holds none, and the machine
 * it arrives on clones the origin afresh.
 *
 * Where the session's commands run in no fence, there is nothing to
 * read it in, and the checkout stays (start-taken.ts).
 *
 * Not held: the bundle and the patch are whatever a fenced command
 * made them, as the checkout itself is, and the machine they arrive
 * on takes them as a stranger's, as it takes every done file.
 */

import { randomBytes } from "node:crypto";
import {
	closeSync,
	createReadStream,
	createWriteStream,
	mkdirSync,
	openSync,
	readSync,
	rmSync,
} from "node:fs";
import { join } from "node:path";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";
import {
	EXIT_ABORTED,
	EXIT_SAID_TOO_MUCH,
	EXIT_TIMED_OUT,
} from "../../core/exec/index.ts";
import {
	codesShown,
	cutWhole,
	oneLine,
	plainQuotes,
} from "../../mesh/one-line.ts";
import { isRecord } from "../record.ts";
import { quoted } from "../sandbox/sandbox-shell.ts";
import { WRITING } from "../write-whole.ts";
import {
	CREDENTIALS_READ_MS,
	type Kept,
	unreadBecause,
} from "./credential-files.ts";
import { EXIT_UNKEPT } from "./fenced-ran.ts";
import {
	flagIn,
	type HandedTree,
	helperIn,
	isHandedTree,
	withinHome,
} from "./handover.ts";
import { SHARE_TAKES, sized } from "./log-copy.ts";
import { messageOf } from "./message.ts";
import type { NeverAdded } from "./never-added.ts";
import type { Older } from "./older-files.ts";
import { linkedTo, type StartFolder } from "./start-folder.ts";
import { leftClean } from "./start-left.ts";
import type { FencedFor } from "./start-placed.ts";

/**
 * How long a read made inside a fence may take: the minute the read
 * allows itself in all (start-folder.ts), and the time a node takes
 * to start inside a fence on a busy machine. A read for a credential
 * is given its own clock beside it (credential-files.ts).
 */
const FENCED_READ_MS = 90_000;

/**
 * How long the making of a bundle and a patch inside a fence may
 * take. Git hashes every changed file and packs every commit no
 * remote has, up to what the share carries of each, and a filter the
 * checkout names runs on each file; seven minutes is past any seen.
 * A carry holds its session a quarter hour at most (under-way.ts)
 * and reads such a checkout twice before it packs it, so the three
 * runs take ten minutes of that at their longest and leave five for
 * the rest of the carry.
 */
export const FENCED_PACK_MS = 7 * 60_000;

/** The exit of a shell that found a command and couldn't run it, which is how a fence that runs nothing in a folder ends one. */
const EXIT_NOT_RUN = 126;

/** The most bytes read of a line a run inside a fence says: a read's answer, a pack's first line. */
const SAID_MOST = 64 * 1024;

/** The most characters of a why from inside a fence that are said on. */
const WHY_SAID = 400;

/** pi-carry, beside this package's scripts, in the version this process loaded. */
const PI_CARRY_SCRIPT = fileURLToPath(
	new URL("../../../scripts/pi-carry.ts", import.meta.url),
);

/** The kinds a read answers that say why and nothing else. */
const SAYS_WHY: readonly string[] = ["clean", "apart", "refused", "unread"];

/** The shell text that runs pi-carry's `form` on the checkout at `top`, told what `runs` holds: when its session began, and after it that its carry reads for a credential. */
function asked(form: "reads" | "packs", top: string, runs: FencedFor): string {
	const since =
		runs.began === undefined
			? []
			: [String(runs.began), ...(runs.reads ? ["credentials"] : [])];
	return [process.execPath, PI_CARRY_SCRIPT, form, top, ...since]
		.map(quoted)
		.join(" ");
}

/** The `count` files never added that a read made by `runs` said stay for their age; nothing where it said none or was told no start. */
function stayed(runs: FencedFor, count: unknown): Older | undefined {
	const said = countIn(count);
	return runs.began === undefined || said === undefined || said === 0
		? undefined
		: { count: said, names: [], since: runs.began };
}

/**
 * The files never added that a read made by `runs` said would go and
 * stay, by the counts in `said`: read as holding a credential, or
 * read by nothing. It names none, and why some went unread is said
 * in this package's words for each word it gave that a read knows;
 * nothing where it said none or its carry reads none.
 */
function keptBack(runs: FencedFor, said: unknown): Kept | undefined {
	if (runs.reads !== true || !isRecord(said)) return undefined;
	const matched = countIn(said.matched) ?? 0;
	const unread = countIn(said.unread) ?? 0;
	if (matched + unread === 0) return undefined;
	const why = unreadBecause(said.codes);
	return { matched, unread, ...(unread === 0 ? {} : { why }), names: [] };
}

/**
 * What a pack made by `runs` said of the checkout's files never
 * added, for its done file: how many went, how many its own read
 * kept back, and how many were made after that read and stayed;
 * each a count and no name. Nothing where it said none.
 */
function neverIn(runs: FencedFor, said: unknown): NeverAdded | undefined {
	const went = isRecord(said) ? countIn(said.count) : undefined;
	if (!isRecord(said) || went === undefined) return undefined;
	const kept = keptBack(runs, said.kept);
	const since = countIn(said.since) ?? 0;
	if (went === 0 && kept === undefined && since === 0) return undefined;
	return {
		count: went,
		...(kept === undefined
			? {}
			: {
					kept: {
						matched: kept.matched,
						unread: kept.unread,
						...(kept.why === undefined ? {} : { why: kept.why }),
					},
				}),
		...(since === 0 ? {} : { since }),
	};
}

/** How a run that didn't end 0 ended, in this package's words and none of its own. */
function endedSaid(code: number, clockMs: number): string {
	if (code === EXIT_TIMED_OUT) {
		return `took longer than ${clockMs / 1000} seconds`;
	}
	if (code === EXIT_SAID_TOO_MUCH) return "wrote more than a carry takes";
	if (code === EXIT_ABORTED) return "was ended as its session ended";
	if (code === EXIT_UNKEPT) return "wrote what couldn't be kept here";
	if (code === EXIT_NOT_RUN) {
		return "wasn't run: this session's fence starts nothing in that folder, or couldn't start it";
	}
	return `ended ${code}`;
}

/** The JSON object `line` holds, or nothing where it holds none. */
function objectIn(line: string): Record<string, unknown> | undefined {
	try {
		const said: unknown = JSON.parse(line);
		return isRecord(said) ? said : undefined;
	} catch {
		// No JSON: it said nothing that can be taken.
		return undefined;
	}
}

/** `value` as a count: a whole number, none below, as a file's size or a tally is. */
function countIn(value: unknown): number | undefined {
	return typeof value === "number" && Number.isSafeInteger(value) && value >= 0
		? value
		: undefined;
}

/**
 * A why said inside a fence, as it is said on: on one line, what
 * breaks one or draws as nothing folded away, cut, inside quotes it
 * can't close, and marked as words nothing checked, so a sentence
 * written there reads as no instruction of the machine's.
 */
function whySaid(why: unknown): string {
	const text =
		typeof why === "string" && why.trim() !== "" ? why : "It gave no why.";
	// Cut before it is folded: a line may hold 64 KiB of it.
	const folded = oneLine(text.slice(0, 4 * WHY_SAID));
	const shown = cutWhole(plainQuotes(codesShown(folded)), WHY_SAID);
	return `Its read, run inside this session's fence, said, in words nothing checked: "${shown}"`;
}

/**
 * What a carry would do with the checkout whose top is `top`, a
 * checkout of its own, as a pi-carry run by `runs` inside its
 * session's fence read it: one of the kinds a read answers, held as
 * the note above says, and `unread` where the run didn't end well or
 * said nothing a read says. It never throws.
 */
export async function fencedRead(
	runs: FencedFor,
	top: string,
): Promise<StartFolder> {
	const unread = (why: string): StartFolder => ({ kind: "unread", why });
	const clockMs = FENCED_READ_MS + (runs.reads ? CREDENTIALS_READ_MS : 0);
	const limits = { size: SAID_MOST, clockMs };
	const ran = await runs.said(asked("reads", top, runs), limits);
	if (ran.code !== 0) {
		return unread(
			`Its read, run inside this session's fence, ${endedSaid(ran.code, limits.clockMs)}; nothing it said is passed on.`,
		);
	}
	const said = objectIn(ran.said);
	const added = countIn(said?.added);
	const older = stayed(runs, said?.older);
	const kept = keptBack(runs, said?.kept);
	if (said?.kind === "brought" && added !== undefined) {
		return {
			kind: "brought",
			folder: top,
			linked: linkedTo(join(top, ".git")),
			// Its patch is made inside the fence, by a read of its own.
			inside: [],
			added,
			...(older === undefined ? {} : { older }),
			...(kept === undefined ? {} : { kept }),
		};
	}
	if (typeof said?.kind === "string" && SAYS_WHY.includes(said.kind)) {
		const left = leftClean(top, older, kept)?.left;
		return {
			kind: said.kind as "clean" | "apart" | "refused" | "unread",
			why: whySaid(said.why),
			...(said.kind !== "clean" || left === undefined ? {} : { left }),
		};
	}
	return unread(
		"Its read, run inside this session's fence, said nothing a read says.",
	);
}

/** A checkout taken through a run inside a fence: carried, or why not. */
export type Packed =
	| {
			readonly kind: "carried";
			readonly path: string;
			readonly tree: HandedTree;
			readonly never?: NeverAdded;
	  }
	| {
			readonly kind: "skipped" | "refused";
			readonly path: string;
			readonly why: string;
	  };

/**
 * Copies `length` bytes of `from`, starting at `start`, to a file made
 * at `to`, which is the carry's own and in its own staging.
 */
async function cut(
	from: string,
	start: number,
	length: number,
	to: string,
): Promise<void> {
	rmSync(to, { force: true });
	await pipeline(
		createReadStream(from, { start, end: start + length - 1 }),
		createWriteStream(to, { flags: "wx" }),
	);
}

/** The first line of the carry's own file at `file`, of `bytes` bytes, and where it ends; nothing where it has none within `SAID_MOST`. */
function firstLine(
	file: string,
	bytes: number,
): { readonly line: string; readonly after: number } | undefined {
	const handle = openSync(file, "r");
	try {
		const head = Buffer.alloc(Math.min(SAID_MOST, bytes));
		const got = readSync(handle, head, 0, head.length, 0);
		const end = head.subarray(0, got).indexOf(0x0a);
		if (end < 0) return undefined;
		return { line: head.subarray(0, end).toString("utf8"), after: end + 1 };
	} finally {
		closeSync(handle);
	}
}

/**
 * Takes the checkout whose top is `top` into the staging folder
 * `into`, its files named `name`, through a pi-carry run by `runs`
 * inside its session's fence: its bundle and its patch, where it has
 * them, and its tree as a done file names one, lying where `top` does
 * within `home`. Refused, saying why, where the run didn't end well,
 * what it wrote doesn't hold up as the note above says, or it
 * couldn't be kept here. Where the pack found nothing in it for a
 * carry to take, it goes as no tree: the pack reads the checkout
 * again, files never added for a credential among it, and a read
 * that keeps back what an earlier one let go refuses no carry. It
 * never throws.
 */
export async function packedAway(
	runs: FencedFor,
	top: string,
	into: string,
	name: string,
	home: string,
	largest: number = SHARE_TAKES,
): Promise<Packed> {
	const no = (why: string): Packed => ({ kind: "refused", path: top, why });
	const made = "Its bundle and its patch, made inside this session's fence,";
	const writing = join(into, WRITING);
	mkdirSync(writing, { recursive: true });
	// Named by chance: a host runs every conversation in one process.
	const whole = join(
		writing,
		`${name}.packed.${randomBytes(4).toString("hex")}`,
	);
	const limits = { size: SAID_MOST + 2 * largest, clockMs: FENCED_PACK_MS };
	try {
		const ran = await runs.into(asked("packs", top, runs), whole, limits);
		if (ran.code !== 0) {
			return no(
				`${made} weren't taken: the run ${endedSaid(ran.code, limits.clockMs)}; nothing it said is passed on.`,
			);
		}
		const first = firstLine(whole, ran.bytes);
		const said = first === undefined ? undefined : objectIn(first.line);
		if (first === undefined || said === undefined) {
			return no(`${made} weren't taken: the run said nothing a pack says.`);
		}
		if (said.kind === "clean") {
			return {
				kind: "skipped",
				path: top,
				why: `It held nothing for a carry to take when its bundle and its patch were made inside this session's fence, so it isn't carried and stays as it is. ${whySaid(said.why)}`,
			};
		}
		if (said.kind !== "packed") {
			return no(
				typeof said.kind === "string" && SAYS_WHY.includes(said.kind)
					? whySaid(said.why)
					: `${made} weren't taken: the run said nothing a pack says.`,
			);
		}
		const bundle = countIn(said.bundle);
		const patch = countIn(said.patch);
		if (
			bundle === undefined ||
			patch === undefined ||
			first.after + bundle + patch !== ran.bytes
		) {
			return no(
				`${made} weren't taken: the sizes the run gave for them don't add up to what it wrote.`,
			);
		}
		const over = [["bundle", bundle] as const, ["patch", patch] as const].find(
			([, size]) => size > largest,
		);
		if (over !== undefined) {
			return no(
				`Its ${over[0]} takes ${sized(over[1])}, over the ${sized(largest)} the share carries in one file.`,
			);
		}
		const tree: unknown = {
			path: withinHome(top, home),
			origin: said.origin,
			branch: said.branch,
			head: said.head,
			needs: said.needs,
			...(said.sparse === undefined ? {} : { sparse: said.sparse }),
			...(bundle === 0 ? {} : { bundle: `${name}.bundle` }),
			...(patch === 0 ? {} : { patch: `${name}.patch` }),
		};
		if (!isHandedTree(tree)) {
			return no(
				`${made} weren't taken: what the run said of its origin, its branch or its commits is nothing a done file may name.`,
			);
		}
		if (flagIn(tree) !== undefined) {
			return no(
				`${made} weren't taken: its origin, its branch or a branch it needs starts with a dash, which git would read as a flag, so no machine would take it.`,
			);
		}
		if (helperIn(tree) !== undefined) {
			return no(
				`${made} weren't taken: its origin names a program for git to start, which no machine takes from a done file.`,
			);
		}
		if (tree.bundle !== undefined) {
			await cut(whole, first.after, bundle, join(into, tree.bundle));
		}
		if (tree.patch !== undefined) {
			await cut(whole, first.after + bundle, patch, join(into, tree.patch));
		}
		const never = neverIn(runs, said.never);
		return {
			kind: "carried",
			path: top,
			tree,
			...(never === undefined ? {} : { never }),
		};
	} catch (error) {
		// The carry's own disk: its staging couldn't be written or read.
		return no(`${made} couldn't be kept here: ${messageOf(error)}`);
	} finally {
		rmSync(whole, { force: true });
	}
}
