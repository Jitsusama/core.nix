/**
 * The hypha tool saying, into its machine's own count of pains, what
 * it sees wrong with the hyphae as it lists or loads them: one open
 * with nobody alive on it, and one with a second live session.
 *
 * Until 17 December 2026 both were found by a cell that watched
 * (K205V7, nine of eleven records in its week), and Joel ruled the
 * watching out the day before (`../../own-pain-workflow/README.md`).
 * The tool that reads the hyphae is where each shows, so it says each
 * as a program's pain, `program:hypha-state`, and five alike in a day
 * on one machine go sore and are put to the network by a session.
 *
 * - **Open with nobody alive**, by the rules of
 *   `lib/internal/quest/sessions/left-open.ts`, looked for at a list
 *   or a load and no oftener than {@link LOOK_EVERY_MS} a machine. A
 *   hypha so found is said once in {@link SAID_AGAIN_MS}, and a look
 *   says {@link MOST_SAID_A_LOOK} at most, since every program of the
 *   machine shares one hour's lines. A machine that names a node's
 *   worker socket holds copies of hyphae kept elsewhere, and a copy
 *   reads `active` for good once its hypha was sealed at home (eight
 *   of ten said on one worker, 17 December), so there the node is
 *   asked what home says first, by the hypha's open view: a node
 *   answers a record it holds by its own copy, and passes a view to the
 *   machine it hangs from whatever it holds. One home reads as no
 *   longer active is not said, and not asked after again inside
 *   {@link SAID_AGAIN_MS}; one the node gave no record of, or a copy
 *   on a machine beside where home said nothing, is left for the next
 *   look; and one the node answers by its own copy is said as the copy
 *   reads. One home reads as concluded or retired is sealed here as
 *   well (`home-seal.ts`), so its copy reads as home's does and its
 *   Journey names what this machine still holds for it; nothing of it
 *   is removed.
 * - **A second live session**, said where a session loading a hypha
 *   finds another's process alive on it (`../peers.ts`), once in
 *   {@link SAID_AGAIN_MS} a hypha. A session attached by hand is meant
 *   and is not counted.
 *
 * Which hyphae were said, and when, is kept in
 * {@link hyphaStateLedger}, a small file of the realm's: a pain's six
 * words name no hypha, so the cell that takes the need reads it there.
 *
 * None is named where the reading isn't whole: a hypha left out of the
 * walk, a record that wouldn't read and was touched inside the day, or
 * a mesh where this session's own presence doesn't show, which says
 * nothing of who else is alive.
 *
 * Where it is wrong: two processes that look in the same instant may
 * each say a hypha, so a count can run one high. A second session
 * started on purpose by a cell on its own hypha reads as any other,
 * since nothing in the record says it was meant. A node from before
 * the ask, one that refuses a hypha, or a home that says nothing gives
 * no word of home's, so a hypha truly left is not said on its machine
 * while that lasts. Nothing here
 * throws, and no list or load waits on it.
 */

import { randomUUID } from "node:crypto";
import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { stat } from "node:fs/promises";
import { dirname, join } from "node:path";
import {
	type ProgramPain,
	sayProgramPain,
} from "../../../lib/internal/pain/said.ts";
import { everyRealmsDir, stateDir } from "../../../lib/internal/paths.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import {
	type HyphaOpen,
	NOBODY_ALIVE_MS,
	openWithNobodyAlive,
} from "../../../lib/internal/quest/sessions/left-open.ts";
import {
	type RecordsRead,
	readRecordsSeen,
} from "../../../lib/internal/quest/sessions/records-seen.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { askHypha, type Hypha } from "../../../lib/mesh/hyphae.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { anyLeftOut } from "../claims.ts";
import { defaultWorkspaceRoot, workspaceDirOf } from "../workspace.ts";
import { type SealedAs, sealCopyAsHome, sealedAs } from "./home-seal.ts";

/** The name the hypha tool's pains are kept under. */
const PROGRAM = "hypha-state";

/**
 * What is said of a hypha open with nobody alive: six words, since six
 * are kept and a session is told them.
 */
export const NOBODY_ALIVE_SAID = "A hypha open with nobody alive";

/** What is said of a hypha a second live session is on, in six words too. */
export const SECOND_LIVE_SAID = "A hypha has two live sessions";

/** The least time between two looks for hyphae left open, on a machine. */
export const LOOK_EVERY_MS = 60 * 60 * 1000;

/** How long a hypha said once is not said again. */
export const SAID_AGAIN_MS = 24 * 60 * 60 * 1000;

/** The most hyphae one look says, of the thirty lines an hour the programs share. */
export const MOST_SAID_A_LOOK = 10;

/** How long the node is waited on for what home says of one hypha. */
const HOME_PATIENCE_MS = 10_000;

/** The word that asks a node for a hypha's open view (mycelium's `OPEN`). */
const OPEN_VIEW = "open";

/** A cell present on the mesh, and the hypha it has loaded. */
export interface PresentCell {
	readonly session: string;
	readonly quest?: string;
}

/** What the reading goes by beside the hyphae, given in tests. */
export interface HyphaStateSight {
	/** The time now, in milliseconds since the epoch. */
	readonly now?: () => number;
	/** The session records this machine holds; every realm's by default. */
	readonly records?: () => Promise<RecordsRead> | RecordsRead;
	/** The cells present on the mesh; the realm's presences by default. */
	readonly present?: () =>
		| Promise<readonly PresentCell[]>
		| readonly PresentCell[];
	/** Whether this machine holds the tree or scratch folder at `path`. */
	readonly stands?: (path: string) => Promise<boolean> | boolean;
	/** Keeps a pain, answering whether it was kept; the machine's count by default. */
	readonly say?: (pain: ProgramPain, now: Date) => Promise<{ kept: boolean }>;
	/** The file that keeps what was said; {@link hyphaStateLedger} by default. */
	readonly ledger?: string;
	/**
	 * What the node says the hypha `id`'s home holds of it, and nothing
	 * on a machine with no node to ask, whose own files are every hypha
	 * it has; this machine's worker socket by default.
	 */
	readonly home?: (
		id: string,
	) => Promise<Hypha | undefined> | Hypha | undefined;
}

/** What the ledger keeps: the last look, and each hypha said with when. */
interface Ledger {
	readonly lookedAt?: string;
	readonly nobodyAlive: Readonly<Record<string, string>>;
	readonly secondLive: Readonly<Record<string, string>>;
	/** Each hypha home read as no longer active, with when it was asked. */
	readonly sealedAtHome: Readonly<Record<string, string>>;
}

/** Where the realm's sessions on this machine keep what the tool said. */
export function hyphaStateLedger(): string {
	return join(stateDir("quest-workflow"), "hypha-state.json");
}

/** The entries of `value` that are an id against a time that reads. */
function saidIn(value: unknown): Record<string, string> {
	if (!isRecord(value)) return {};
	return Object.fromEntries(
		Object.entries(value).filter(
			(entry): entry is [string, string] =>
				typeof entry[1] === "string" && !Number.isNaN(Date.parse(entry[1])),
		),
	);
}

/** The ledger at `path`, empty where there is none or it won't read. */
function ledgerAt(path: string): Ledger {
	try {
		const read: unknown = JSON.parse(readFileSync(path, "utf8"));
		if (isRecord(read)) {
			const { lookedAt } = read;
			return {
				...(typeof lookedAt === "string" && !Number.isNaN(Date.parse(lookedAt))
					? { lookedAt }
					: {}),
				nobodyAlive: saidIn(read.nobodyAlive),
				secondLive: saidIn(read.secondLive),
				sealedAtHome: saidIn(read.sealedAtHome),
			};
		}
	} catch {
		// None yet, or half of one: nothing was said that this can count on.
	}
	return { nobodyAlive: {}, secondLive: {}, sealedAtHome: {} };
}

/** `said` without what was said longer ago than is kept from saying again. */
function saidStill(
	said: Readonly<Record<string, string>>,
	now: number,
): Record<string, string> {
	return Object.fromEntries(
		Object.entries(said).filter(
			([, at]) => now - Date.parse(at) < SAID_AGAIN_MS,
		),
	);
}

/** Write `ledger` whole at `path`, forgetting what is past saying again. */
function keepLedger(path: string, ledger: Ledger, now: number): void {
	mkdirSync(dirname(path), { recursive: true });
	// A name of its own each write, so two writers never share a staged file.
	const staged = `${path}.${randomUUID()}.writing`;
	writeFileSync(
		staged,
		JSON.stringify({
			...ledger,
			nobodyAlive: saidStill(ledger.nobodyAlive, now),
			secondLive: saidStill(ledger.secondLive, now),
			sealedAtHome: saidStill(ledger.sealedAtHome, now),
		}),
	);
	renameSync(staged, path);
}

/** Whether a folder or file stands at `path` on this machine. */
function standsHere(path: string): Promise<boolean> {
	return stat(path).then(
		() => true,
		() => false,
	);
}

/** Every realm's session records on this machine. */
function everyRealmsRecords(): Promise<RecordsRead> {
	return readRecordsSeen(
		everyRealmsDir("state", "quest-workflow").map((dir) =>
			join(dir, "sessions"),
		),
	);
}

/** The cells the realm's mesh shows present, read off the thread. */
function presentOnMesh(): Promise<readonly PresentCell[]> {
	return createPresences(join(stateDir("mesh-workflow"), "presence")).listed();
}

/**
 * What the node at this machine's worker socket answers for `id`'s
 * open view, which it asks of the machine it hangs from whether or not
 * it holds the hypha itself; nothing where the machine names no socket.
 */
export async function askedOfHome(
	id: string,
	socket: string | undefined = workerSocket(),
	ask: typeof askHypha = askHypha,
): Promise<Hypha | undefined> {
	if (socket === undefined) return undefined;
	return ask(socket, id, OPEN_VIEW, HOME_PATIENCE_MS);
}

/**
 * What `answer` says of a hypha this machine reads as left: `sealed`
 * where home's own record is no longer active, `left` where home's
 * reads active too or the node answered by this machine's own copy,
 * which says no more than the file read already, and `unheard` where
 * no word of home's came: no record, one with no status, or a copy on
 * a machine beside, home having said nothing.
 */
function byHome(answer: Hypha): "sealed" | "left" | "unheard" {
	if (!("record" in answer) || answer.asked !== undefined) return "unheard";
	if (answer.from === undefined) return "left";
	const { status } = answer.record;
	if (status === undefined) return "unheard";
	return status === "active" ? "left" : "sealed";
}

/** The status the record in `answer` reads, where it holds one. */
function statusAtHome(answer: Hypha | undefined): string | undefined {
	return answer !== undefined && "record" in answer
		? answer.record.status
		: undefined;
}

/**
 * Seal this machine's copy of the hypha `id` under `questsRoot` as its
 * home reads, `as`. Nothing where the walk no longer holds it.
 */
async function sealedHere(
	questsRoot: string,
	id: string,
	as: SealedAs,
	stands: (path: string) => Promise<boolean> | boolean,
): Promise<void> {
	const entry = discoverQuests(questsRoot).index.quests.get(id);
	if (entry === undefined) return;
	const trees = (entry.doc.frontMatter.trees ?? []).map((tree) => tree.path);
	const scratch = workspaceDirOf(defaultWorkspaceRoot(), id);
	const copy = {
		dir: entry.dir,
		trees,
		...(scratch === undefined ? {} : { scratch }),
	};
	await sealCopyAsHome(copy, as, stands);
}

/**
 * The hyphae under `questsRoot` as the reading takes them, each active
 * one with whether this machine holds a tree or scratch of its; nothing
 * where a hypha was left out of the walk. One not active is kept for
 * what it branches from alone, so a cell on a hypha under a sealed one
 * still speaks for the hypha above both.
 */
async function everyHypha(
	questsRoot: string,
	stands: (path: string) => Promise<boolean> | boolean,
): Promise<HyphaOpen[] | undefined> {
	const walk = discoverQuests(questsRoot);
	if (anyLeftOut([questsRoot], [walk])) return undefined;
	const workspaces = defaultWorkspaceRoot();
	const hyphae: HyphaOpen[] = [];
	for (const entry of walk.index.quests.values()) {
		const { id, status, priority, parent, started, sessions, trees } =
			entry.doc.frontMatter;
		const scratch = workspaceDirOf(workspaces, id);
		const folders =
			status === "active"
				? [
						...(trees ?? []).map((tree) => tree.path),
						...(scratch === undefined ? [] : [scratch]),
					]
				: [];
		let holdsHere = false;
		for (const folder of folders) {
			if (await stands(folder)) {
				holdsHere = true;
				break;
			}
		}
		hyphae.push({ id, status, priority, parent, started, sessions, holdsHere });
	}
	return hyphae;
}

/**
 * Look, where no look was made within the hour, for the hyphae under
 * `questsRoot` open with nobody alive, as the session `session` on
 * this machine reads it, and say each not said within the day as a
 * pain of the machine's own. Answers the ids said. Never throws.
 */
export async function lookAtHyphaState(
	questsRoot: string,
	session: string | undefined,
	sight: HyphaStateSight = {},
): Promise<string[]> {
	try {
		const now = sight.now?.() ?? Date.now();
		const path = sight.ledger ?? hyphaStateLedger();
		const before = ledgerAt(path);
		if (
			before.lookedAt !== undefined &&
			now - Date.parse(before.lookedAt) < LOOK_EVERY_MS
		) {
			return [];
		}
		// Kept before anything is read, so another session of the machine
		// listing at the same moment finds the look made.
		const at = new Date(now).toISOString();
		keepLedger(path, { ...before, lookedAt: at }, now);
		const hyphae = await everyHypha(questsRoot, sight.stands ?? standsHere);
		if (hyphae === undefined || !hyphae.some((one) => one.holdsHere)) return [];
		const present = await (sight.present ?? presentOnMesh)();
		// A mesh that doesn't show this session shows nobody it can count on.
		if (!present.some((cell) => cell.session === session)) return [];
		const { seen, unreadAt } = await (sight.records ?? everyRealmsRecords)();
		// A record that wouldn't read may be a session's living inside the day.
		if (unreadAt >= now - NOBODY_ALIVE_MS) return [];
		const left = openWithNobodyAlive(
			hyphae,
			seen,
			present.flatMap((cell) => (cell.quest === undefined ? [] : [cell.quest])),
			now,
		);
		const saidAlready = {
			...saidStill(before.nobodyAlive, now),
			...saidStill(before.sealedAtHome, now),
		};
		const said: string[] = [];
		const sealed: string[] = [];
		for (const id of left) {
			if (said.length >= MOST_SAID_A_LOOK) break;
			if (saidAlready[id] !== undefined) continue;
			const home = await (sight.home ?? ((of) => askedOfHome(of)))(id);
			const read = home === undefined ? "left" : byHome(home);
			// No word of home's, by a node that didn't answer, refused or is
			// from before the ask: a later look asks again, so a node out of
			// reach hides no hypha for a day.
			if (read === "unheard") continue;
			if (read === "sealed") {
				sealed.push(id);
				// Paused or blocked at home is still open: only an end at
				// home ends the copy here.
				const as = sealedAs(statusAtHome(home));
				if (as !== undefined) {
					const stands = sight.stands ?? standsHere;
					await sealedHere(questsRoot, id, as, stands);
				}
				continue;
			}
			const became = await (sight.say ?? sayProgramPain)(
				{ kind: "failed", name: PROGRAM, said: NOBODY_ALIVE_SAID },
				new Date(now),
			);
			// The programs' hour is full, or the folder takes no line: the
			// rest wait for the next look.
			if (!became.kept) break;
			said.push(id);
		}
		if (said.length > 0 || sealed.length > 0) {
			// Read again: a load may have said a second session meanwhile.
			const after = ledgerAt(path);
			keepLedger(
				path,
				{
					...after,
					nobodyAlive: {
						...after.nobodyAlive,
						...Object.fromEntries(said.map((id) => [id, at])),
					},
					sealedAtHome: {
						...after.sealedAtHome,
						...Object.fromEntries(sealed.map((id) => [id, at])),
					},
				},
				now,
			);
		}
		return said;
	} catch {
		// A state folder that takes no write, or a store that won't read:
		// nothing is said this look, and the list or load is none the worse.
		return [];
	}
}

/**
 * Say, where it was not said within the day, that the hypha `questId`
 * has a second live session on it. Answers whether it was said. Never
 * throws.
 */
export async function saySecondLive(
	questId: string,
	sight: HyphaStateSight = {},
): Promise<boolean> {
	try {
		const now = sight.now?.() ?? Date.now();
		const path = sight.ledger ?? hyphaStateLedger();
		const before = ledgerAt(path);
		if (saidStill(before.secondLive, now)[questId] !== undefined) return false;
		const at = new Date(now).toISOString();
		// Kept first, as a look is, so two sessions that each find the
		// other say it once between them where one writes before the other reads.
		keepLedger(
			path,
			{ ...before, secondLive: { ...before.secondLive, [questId]: at } },
			now,
		);
		const became = await (sight.say ?? sayProgramPain)(
			{ kind: "failed", name: PROGRAM, said: SECOND_LIVE_SAID },
			new Date(now),
		);
		return became.kept;
	} catch {
		// As a look's: nothing said, and the load none the worse.
		return false;
	}
}
