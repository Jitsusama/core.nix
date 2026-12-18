/**
 * The ledgers of other machines mirrored under runs-from, and what a
 * refusal says of them.
 *
 * The own-council gate (reviewed-first.ts) asks this machine's ledger
 * and then each mirror here. A mirror is filled from outside the
 * harness, so a round run on another machine counts only once its file
 * has crossed. On 17 December a move to ready was refused on one
 * machine while another held a council at the change's head, written
 * five minutes before: the refusal named the mirror as asked and
 * nothing of its age, so it read as no council anywhere and the way
 * through looked like a second round. So each mirror read is said with
 * the age of its newest file, and where a council is named as missing
 * the refusal says a round run on another machine counts once its
 * mirror carries it: ask again then, and run no second council.
 *
 * The age is the newest ledger file's time of writing as this machine's
 * disk says it. A copy that keeps the writer's times says when the
 * other machine last wrote a round; one that doesn't says when the
 * mirror last took one. Either way a mirror whose newest file is older
 * than a round doesn't hold that round yet.
 */

import { constants as fsConstants } from "node:fs";
import { access, readdir, stat } from "node:fs/promises";
import { basename, join } from "node:path";
import {
	type AskRun,
	type ChangeRef,
	createRunStore,
} from "../../lib/core/review/index.ts";
import { mirroredRunsDir, runDir } from "./engine.ts";
import { type RoundsRoad, roundsAsked } from "./rounds-asked.ts";
import { timedRead } from "./slow-calls.ts";

/** A mirror that could be read: its folder, and when its newest ledger was written. */
interface Mirror {
	readonly path: string;
	/** The newest ledger file's time of writing, in ms, or nothing where it holds none. */
	readonly newestAt?: number;
}

/**
 * The mirrors under runs-from that could be read, and, as sentences,
 * why the rest, or the folder itself, couldn't be.
 */
export interface Mirrors {
	readonly ledgers: readonly Mirror[];
	readonly trouble: readonly string[];
}

/** What a refusal tells a session whose round may have run on another machine. */
const COUNTS_ONCE_CARRIED =
	"A round run on another machine counts here once its mirror carries it: where one was held there on this change, ask again once that mirror holds it rather than running a second council. A mirror whose newest file is older than the round doesn't hold it yet.";

/**
 * Each machine's mirrored ledger, a folder or a link to one a node, in
 * name order. A stray file beside them is left out.
 */
async function mirroredLedgers(): Promise<Mirrors> {
	const root = mirroredRunsDir();
	let nodes: Awaited<ReturnType<typeof readNodes>>;
	try {
		nodes = await readNodes(root);
	} catch (error) {
		// No mirror on this machine is ordinary: only the local ledger is
		// asked, as before mirrors existed. Any other failure is said.
		if (hasCode(error, "ENOENT")) return { ledgers: [], trouble: [] };
		return {
			ledgers: [],
			trouble: [
				`The councils mirrored under ${root} couldn't be listed (${messageOf(error)}), so only this machine's ledger was asked.`,
			],
		};
	}
	const ledgers: Mirror[] = [];
	const trouble: string[] = [];
	const sorted = [...nodes].sort((a, b) => a.name.localeCompare(b.name));
	for (const node of sorted) {
		if (!node.isDirectory() && !node.isSymbolicLink()) continue;
		const path = join(root, node.name);
		const read = await readNode(path, node.isSymbolicLink());
		if (read.kind === "file") continue;
		if (read.kind === "unread") {
			trouble.push(
				`The mirror from ${node.name} couldn't be read (${read.why}), so it wasn't asked.`,
			);
			continue;
		}
		ledgers.push({
			path,
			...(read.newestAt === undefined ? {} : { newestAt: read.newestAt }),
		});
		if (read.oneTooHigh) {
			trouble.push(
				`The mirror from ${node.name} holds a runs folder and no ledger, as if mirrored one folder too high.`,
			);
		}
	}
	return { ledgers, trouble };
}

/**
 * The mirrors as they stand once each machine named has been asked for
 * the rounds it holds on the change at `page`, where it has one, or
 * on its head commit `head`, and its answer laid among them
 * (rounds-asked.ts), by `road` where a test gives one. What came of the asks
 * is said first among the trouble.
 */
export async function mirrorsOnceAsked(
	page: string | undefined,
	head?: string,
	road?: RoundsRoad,
): Promise<Mirrors> {
	const asked = await roundsAsked(page, head, road);
	const read = await mirroredLedgers();
	return asked === undefined
		? read
		: { ...read, trouble: [asked, ...read.trouble] };
}

/**
 * What a refusal says of the mirrors asked, as sentences each led by a
 * space: which were read and how old each one's newest file is at
 * `now`, and any that couldn't be. Where the refusal names a council
 * as `missing` and a mirror was read, it says too that a round run on
 * another machine counts once its mirror carries it. Nothing where
 * this machine has no mirror.
 */
export function mirrorsSaid(
	{ ledgers, trouble }: Mirrors,
	missing: boolean,
	now: number = Date.now(),
): string {
	if (ledgers.length === 0) return spaced(trouble);
	const nodes = ledgers
		.map((mirror) => `${basename(mirror.path)} (${aged(mirror, now)})`)
		.join(", ");
	return spaced([
		`Asked this machine's ledger and those mirrored from ${nodes}.`,
		...(missing ? [COUNTS_ONCE_CARRIED] : []),
		...trouble,
	]);
}

/** Sentences as a refusal takes them on its end, each led by a space. */
function spaced(lines: readonly string[]): string {
	return lines.map((line) => ` ${line}`).join("");
}

const SECOND_MS = 1000;
const MINUTE_MS = 60 * SECOND_MS;
const HOUR_MS = 60 * MINUTE_MS;
const DAY_MS = 24 * HOUR_MS;

/** How far ahead of this machine's clock a file may be dated and still be read as new. */
const AHEAD_ALLOWED_MS = 5 * SECOND_MS;

/**
 * How old a mirror's newest file is, in the largest unit that still
 * counts at least two of it, so a mirror a minute behind isn't said as
 * one an hour behind.
 */
function aged(mirror: Mirror, now: number): string {
	if (mirror.newestAt === undefined) return "no file";
	const age = now - mirror.newestAt;
	if (age < -AHEAD_ALLOWED_MS)
		return "newest file dated ahead of this machine's clock";
	const ms = Math.max(0, age);
	const [span, unit] =
		ms < 2 * MINUTE_MS
			? [SECOND_MS, "s"]
			: ms < 2 * HOUR_MS
				? [MINUTE_MS, "min"]
				: ms < 2 * DAY_MS
					? [HOUR_MS, "h"]
					: [DAY_MS, "d"];
	return `newest file ${Math.floor(ms / span)} ${unit} old`;
}

/** What a node under runs-from turned out to be when listed. */
type NodeRead =
	| { kind: "folder"; oneTooHigh: boolean; newestAt?: number }
	| { kind: "file" }
	| { kind: "unread"; why: string };

/**
 * List a node's folder, following a link, and open each ledger it
 * lists, so one that can't be read is said rather than asked and taken
 * as empty: the store reading it later passes over a file it can't
 * open without a word, and a folder that lists can still hold files
 * that don't open. A link to a file is a stray, like a file beside the
 * folders. The newest ledger's time of writing is kept, for the
 * mirror's age.
 */
async function readNode(path: string, isLink: boolean): Promise<NodeRead> {
	let names: string[];
	try {
		names = await readdir(path);
	} catch (error) {
		if (hasCode(error, "ENOTDIR")) return { kind: "file" };
		if (hasCode(error, "ENOENT")) {
			const why = isLink ? "it is a link to nothing" : "it was gone when read";
			return { kind: "unread", why };
		}
		return { kind: "unread", why: messageOf(error) };
	}
	const ledgers = names.filter((name) => name.endsWith(".json"));
	let newestAt: number | undefined;
	for (const name of ledgers) {
		try {
			await access(join(path, name), fsConstants.R_OK);
			const written = (await stat(join(path, name))).mtimeMs;
			if (newestAt === undefined || written > newestAt) newestAt = written;
		} catch (error) {
			// A ledger the mirror replaced between the listing and here is
			// read afresh by the store; only one that is there and won't
			// open leaves the node unread.
			if (hasCode(error, "ENOENT")) continue;
			return {
				kind: "unread",
				why: `its ledger ${name} wouldn't open: ${messageOf(error)}`,
			};
		}
	}
	const oneTooHigh = names.includes("runs") && ledgers.length === 0;
	return {
		kind: "folder",
		oneTooHigh,
		...(newestAt === undefined ? {} : { newestAt }),
	};
}

/** An error's message, or the thing thrown as text. */
function messageOf(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/** The entries under runs-from, with their types. */
function readNodes(root: string) {
	return readdir(root, { withFileTypes: true });
}

/** Whether `error` carries the errno `code`. */
function hasCode(error: unknown, code: string): boolean {
	return (
		typeof error === "object" &&
		error !== null &&
		"code" in error &&
		error.code === code
	);
}

/** Whether a council in `repo`, finished or still asking, read one of `commits`. */
export type Witnesses = (
	repo: string,
	commits: ReadonlySet<string>,
) => Promise<boolean>;

/** The ledgers one judgement asks, and what to say of them on a refusal. */
export interface Ledgers {
	readonly witnessed: Witnesses;
	/** The councils held on `change`, finished or still asking, in every ledger asked. */
	readonly readOn: (change: ChangeRef) => Promise<AskRun[]>;
	/**
	 * Which mirrors were asked and how old each is, or why they couldn't
	 * be, as sentences; where the refusal names a council as `missing`,
	 * that a round run on another machine counts once mirrored, too.
	 */
	readonly said: (missing?: "missing") => Promise<string>;
}

/**
 * This machine's ledger, then, only on a miss, each mirrored one. A
 * council run on another machine of the realm is still our own review:
 * the Mac runs rounds while the desktop's memory holds councils back,
 * and its ledger is mirrored here rather than merged into ours. The
 * mirrors are listed once for the judgement, however often it asks.
 *
 * runs-from is the machine's, as runs is, so a mirror counts for every
 * realm here. Whatever fills it is trusted as this machine's own ledger
 * is: the other machine, anything there that can write its ledger, the
 * copy between, and whoever writes where a node's link leads. A council
 * entry carries no proof it ran, so the gate is only as true as they
 * are. A node is meant to be a local copy: a link to a network mount
 * that hangs would hang the gate with it.
 *
 * `page` and `head` are the hosted change's, by which each machine
 * named is first asked for its rounds; `road` is a test's.
 */
export function realmLedgers(
	page?: string,
	head?: string,
	road?: RoundsRoad,
): Ledgers {
	let listing: Promise<Mirrors> | undefined;
	const mirrors = () => {
		listing ??= mirrorsOnceAsked(page, head, road);
		return listing;
	};
	return {
		witnessed: (repo, commits) =>
			timedRead(`the ledgers asked of ${repo}`, async () => {
				const here = await createRunStore(runDir()).witnessed(repo, commits);
				if (here !== undefined) return true;
				for (const { path } of (await mirrors()).ledgers) {
					const read = await createRunStore(path).witnessed(repo, commits);
					if (read !== undefined) return true;
				}
				return false;
			}),
		readOn: async (change) => {
			const { ledgers } = await mirrors();
			// A ledger torn or unreadable lends nothing, as witnessed passes
			// over it: the refusal it leaves says what else to do.
			const read = await Promise.allSettled(
				[runDir(), ...ledgers.map(({ path }) => path)].map((ledger) =>
					createRunStore(ledger).readOn(change),
				),
			);
			return read
				.flatMap((one) => (one.status === "fulfilled" ? one.value : []))
				.sort((a, b) => a.startedAt.localeCompare(b.startedAt));
		},
		said: async (missing) =>
			mirrorsSaid(await mirrors(), missing === "missing"),
	};
}
