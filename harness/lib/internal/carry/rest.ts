/**
 * What `pi-carry` carries of a quest once its steered sessions have
 * carried their own: each resting session (one nobody closed that no pi
 * runs or holds parked) without a done file yet, with the trees the work
 * broker's records say it holds, and then every tree of the quest no done
 * file names, under a done file named for the quest.
 *
 * A session a host's roster here keeps that no pi runs stays, and the
 * trees the records say it holds with it: nothing can tell it to carry
 * itself, and its host takes it up here again, so a carried copy would
 * be a second writer on its log. One that is another quest's by now
 * keeps only its trees back, and is said only where it holds one. A
 * resting session that holds a tree with one that stays, stays too:
 * carried without that tree it would start where none of its work is.
 * While a roster can't be read, a host may keep any session, one whose
 * record says it closed among them: each resting session stays, and
 * each tree a session of the quest holds, unless that session's done
 * file is written. Only a done file that reads as that session's of
 * this quest excuses one, since a fenced command can write a file of
 * its name. A session whose pi can't be asked after from where the
 * carry is asked, counted in a pid namespace this one can't see into,
 * stays the same way with the trees it holds: it may run, and carried
 * while it does its log would be copied under it. Each leaves the
 * carry not whole, said once with what ends it; the quest's other
 * trees go all the same.
 *
 * It costs that a quest with such a session isn't carried whole until
 * its host runs it and the carry is asked again, or a person mends
 * the roster; that a tree such a session only works in, which no
 * record says it holds, still goes with the quest; and that where the
 * tree records can't be read, no tree is known to be held, so only the
 * session is left.
 *
 * A tree goes once: one a session's done file already names, as a
 * steered session's does, isn't carried again under another. A done
 * file whose session file the share refuses as too large, as an earlier
 * harness left one, counts as not written, so that session goes again.
 *
 * A tree the broker's records name a snapshot stays here, said with
 * why, where git reads no tree in it (carry-away.ts's `pinned`), so it
 * keeps neither its session nor the quest's other trees back.
 *
 * Each done file's carry is timed step by step and handed back under the
 * done file's name, the session's id or the quest's, so a line in
 * mycelium's timings log pairs with the arrival that takes it up.
 */

import { readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { readKept } from "../session/kept-wants.ts";
import { cutTreeDir, snapshotsAmong } from "../work-records.ts";
import { alongPlace, placeIn } from "./along-placed.ts";
import { type Carrying, carryAway, carryQuestTrees } from "./carry-away.ts";
import { doneFileOf, doneNames, readHandover } from "./handover.ts";
import { folderNamed } from "./held-once.ts";
import { SHARE_TAKES, ZIPPED } from "./log-copy.ts";
import { looksAlong } from "./looks-along.ts";
import { messageOf } from "./message.ts";
import { proposedAlong } from "./proposed-along.ts";
import type { QuestHere } from "./quest-here.ts";
import type { RoomTrees } from "./room-git.ts";
import {
	type Reading,
	type Stopwatch,
	type Timed,
	timedAct,
} from "./timings.ts";
import type { TreeCarried } from "./tree-away.ts";
import { waitingAlong } from "./waiting-along.ts";

/** One line carrying the rest says, as `pi-carry` prints it. */
export type RestLine =
	| {
			readonly kind: "tree";
			/** The done file's name: a session's id, or the quest's. */
			readonly under: string;
			readonly path: string;
			readonly did: TreeCarried["kind"];
			readonly why?: string;
	  }
	| { readonly kind: "done"; readonly files: readonly string[] }
	/**
	 * Every tree refused, each with its why, said once at the end, since
	 * mycelium reads only a failed line for why `pi-carry` exited 1.
	 */
	| { readonly kind: "failed"; readonly why: string };

/**
 * Why a session the host `host` keeps stays, and what has it go:
 * core.nix names each host's unit after its key. It says whose the
 * command is before the command, since a session that reads the line
 * and runs it would restart every session that host runs.
 */
function hostedWhy(host: string): string {
	return `a session the ${host} host on this machine keeps that no pi runs can't be told to carry itself, and that host would take it up here again, a second writer on its log; ask the carry again once that host runs it. Starting the host is for whoever keeps this machine, never for a session in the middle of work, since it restarts every session that host runs: systemctl --user restart pi-host-${host}.service`;
}

/**
 * Why a session whose pi can't be asked after from here stays, and
 * what has it go.
 */
export const UNSEEN_WHY =
	"its record names a pi counted in another pid namespace than the one this carry was asked from, which can't see whether that pi still runs, and a session carried while its pi runs would have its log copied under it; ask the carry again from the machine's own pid namespace, which sees every process, or once the session has carried itself or ended";

/** `sessions` as a line names those that stay. */
function staying(sessions: readonly string[]): string {
	return sessions.length === 1
		? `session ${sessions[0]} stays`
		: `sessions ${sessions.join(", ")} stay`;
}

/** What carrying the rest needs. */
export interface CarryingRest {
	readonly exec: Exec;
	/** This machine's handover folder for the quest. */
	readonly into: string;
	readonly home: string;
	readonly here: QuestHere;
	/** The folder the work tool cuts trees in here; its own unless a test names one. */
	readonly trees?: string;
	/**
	 * The cloud room this machine is, where each tree's git runs with
	 * the tree's own settings put aside (room-git.ts); none elsewhere.
	 */
	readonly room?: RoomTrees | undefined;
	readonly say: (line: RestLine) => void;
	/** The time each carry is timed by; a test gives a fake one. */
	readonly clock: Reading;
	/**
	 * Takes how long each done file's carry took, step by step, once it
	 * ends, whole, refused or thrown, under the name of the done file: the
	 * session's id, or the quest's for its own trees, as arriving names it.
	 */
	readonly timed: (subject: string, timed: Timed) => undefined;
	/**
	 * The largest file the share takes, a session's gzipped log or a
	 * tree's bundle or patch; `SHARE_TAKES` unless a test names one, which
	 * then is also the size past which a log goes gzipped.
	 */
	readonly largestFile?: number;
	/**
	 * Where this machine keeps what each session waits on its person
	 * for; its state's own folder (../session/kept-wants.ts) unless a
	 * test names one.
	 */
	readonly wantsFrom?: string;
	/**
	 * This machine's looks folder, where each session's standing looks
	 * are read (looks-along.ts); its own unless a test names one.
	 */
	readonly looksFrom?: string;
	/**
	 * This machine's folder of what waits on the person, where each
	 * quest's items are read (waiting-along.ts); its own unless a test
	 * names one.
	 */
	readonly waitingFrom?: string;
	/** The session this carry packs where it lies parked (pack-parked.ts); none for any other carry. */
	readonly packs?: RestPacks | undefined;
}

/**
 * A resting session packed where it lies parked, and how its carry
 * differs from the rest's.
 *
 * It is carried after the hypha's own trees rather than before them,
 * so its done file is the last written: its node ends its wait on
 * that file. The trees it holds go with it, never under the hypha.
 * A done file of its name that stands already is believed for
 * nothing, since a fenced command writes the handover: the session
 * is carried all the same, and that file goes aside as an earlier
 * carry's does.
 */
export interface RestPacks {
	readonly session: string;
	/**
	 * What more its carry is given, which a pi carrying itself would
	 * give: its park, its hypha's scratch and what of it the machine
	 * it goes to lays, the fence it ran in, and that it goes whole or
	 * not at all.
	 */
	readonly along: RestAlong;
	/**
	 * Nothing else of its hypha goes: the hypha's own trees stay, and
	 * its earlier done file with what that names, which a carry of no
	 * tree would take out.
	 */
	readonly alone?: boolean;
}

/** What {@link RestPacks.along} gives its session's carry. */
export type RestAlong = Pick<
	Carrying,
	"park" | "scratch" | "hiddenGoes" | "fence" | "whole"
>;

/**
 * Carries what the quest's steered sessions left, ending with the done
 * files written; answers whether every tree went.
 */
export async function carryRest(carrying: CarryingRest): Promise<boolean> {
	const { exec, into, home, here, say } = carrying;
	const largest = carrying.largestFile ?? SHARE_TAKES;
	const { packs } = carrying;
	const already = doneNames(listing(into))
		.filter((name) => !tooLargeToShare(into, name, largest))
		.filter((name) => name !== packs?.session);
	// By the folder each leads to, since two records may spell one
	// folder two ways and a done file names it a third (held-once.ts).
	const handled = new Set(
		already
			.filter((name) => name !== here.quest)
			.flatMap((name) => readHandover(doneFileOf(into, name))?.trees ?? [])
			.map((tree) => folderNamed(tree.path, home)),
	);
	// A listed tree a session's carry named at a place of its own went
	// there (along-placed.ts): carried again under the quest, named
	// where it stands, it would be refused wherever it arrives.
	const cut = placeIn({ home, trees: carrying.trees ?? cutTreeDir() });
	if (cut !== undefined) {
		for (const tree of here.trees) {
			const folder = folderNamed(tree, home);
			const place = alongPlace(folder, here.quest, cut);
			if (handled.has(folderNamed(place, home))) handled.add(folder);
		}
	}
	const files: string[] = [];
	const refused: string[] = [];
	// Each tree is said once, and tried once, whatever became of it: but
	// a snapshot a session's carry left here whose work the quest's
	// earlier carry holds, which the quest's carry is refused for too.
	const tell = (under: string, trees: readonly TreeCarried[]) => {
		for (const tree of trees) {
			if (tree.kind === "refused") refused.push(`${tree.path}: ${tree.why}`);
			handled.add(folderNamed(tree.path, home));
			say({
				kind: "tree",
				under,
				path: tree.path,
				did: tree.kind,
				...(tree.kind === "carried" ? {} : { why: tree.why }),
			});
		}
	};
	const unhandled = (path: string) => !handled.has(folderNamed(path, home));
	// Only a done file that reads as this session's of this quest: a
	// fenced command can write a file of its name (handover.ts).
	const went = (session: string) => {
		if (!already.includes(session)) return false;
		const done = readHandover(doneFileOf(into, session));
		return done?.session === session && done.quest === here.quest;
	};
	const holds = (session: string) =>
		here.held.filter(
			(tree) => tree.sessions.includes(session) && unhandled(tree.path),
		);
	// Leaves the trees `session` holds here, each said once.
	const leaves = (session: string, why: string): number => {
		const trees = holds(session);
		for (const tree of trees) {
			handled.add(folderNamed(tree.path, home));
			say({
				kind: "tree",
				under: session,
				path: tree.path,
				did: "refused",
				why,
			});
		}
		return trees.length;
	};
	const stayed = new Set<string>();
	const byHost = new Map<string, string[]>();
	for (const session of here.hosted) {
		if (went(session.id)) continue;
		if (session.elsewhere && holds(session.id).length === 0) continue;
		stayed.add(session.id);
		byHost.set(session.host, [...(byHost.get(session.host) ?? []), session.id]);
	}
	for (const [host, sessions] of byHost) {
		refused.push(`${staying(sessions)} here: ${hostedWhy(host)}`);
		for (const session of sessions) {
			leaves(
				session,
				`its session ${session} stays here, kept by the ${host} host; the failed line says what ends that`,
			);
		}
	}
	const unseen = here.unseen.filter((session) => !went(session));
	if (unseen.length > 0) {
		refused.push(`${staying(unseen)} here: ${UNSEEN_WHY}`);
		for (const session of unseen) {
			stayed.add(session);
			leaves(
				session,
				`its session ${session} stays here, since whether its pi runs can't be told from the pid namespace asked from; the failed line says what ends that`,
			);
		}
	}
	if (here.doubt === undefined) {
		// Until none is added: one that stays for a tree may hold another.
		for (let added = true; added; ) {
			added = false;
			for (const session of here.resting) {
				if (stayed.has(session.id) || already.includes(session.id)) continue;
				const shared = here.held.find(
					(tree) =>
						tree.sessions.includes(session.id) &&
						tree.sessions.some((one) => stayed.has(one)),
				);
				const other = shared?.sessions.find((one) => stayed.has(one));
				if (shared === undefined || other === undefined) continue;
				stayed.add(session.id);
				added = true;
				refused.push(
					`session ${session.id} stays here: it holds ${shared.path} with session ${other}, which stays`,
				);
				leaves(
					session.id,
					`its session ${session.id} stays here, since it holds a tree with a session that stays; the failed line says which`,
				);
			}
		}
	} else {
		const resting = here.resting
			.map((session) => session.id)
			.filter((session) => !stayed.has(session) && !went(session));
		for (const session of resting) stayed.add(session);
		let trees = 0;
		for (const session of here.sessions) {
			if (went(session)) continue;
			trees += leaves(
				session,
				`session ${session} of this hypha holds it and wrote no done file, and a host's roster here couldn't be read; the failed line says what ends that`,
			);
		}
		const left = [
			...(resting.length > 0 ? [staying(resting)] : []),
			...(trees === 1 ? ["one tree a session of this hypha holds stays"] : []),
			...(trees > 1 ? [`${trees} trees sessions of this hypha hold stay`] : []),
		];
		if (left.length > 0) {
			refused.push(`${left.join(" and ")} here: ${here.doubt}`);
		}
	}
	const pinned = snapshotsAmong(here.held);
	const carries = (session: QuestHere["resting"][number]) =>
		!already.includes(session.id) && !stayed.has(session.id);
	// Carries one resting session with the trees it holds, its done file last.
	const carried = async (session: QuestHere["resting"][number]) => {
		const trees = here.held
			.filter((tree) => tree.sessions.includes(session.id))
			.map((tree) => tree.path)
			.filter(unhandled);
		let away: Awaited<ReturnType<typeof carryAway>>;
		try {
			away = await timing(carrying, session.id, (watch) =>
				carryAway({
					exec,
					into,
					home,
					quest: here.quest,
					session,
					trees,
					room: carrying.room,
					pinned,
					above: here.above,
					// As its file says, though no pi runs it; one that kept no
					// file says nothing, and a roll's record still speaks for
					// it where it lands.
					wants: readKept(session.id, carrying.wantsFrom),
					// Its looks stand in this machine's folder whether a pi runs it.
					looks: looksAlong(session.id, carrying.looksFrom),
					// What it raised stands in its quest's file here the same.
					waiting: waitingAlong(session.id, here.quest, carrying.waitingFrom),
					// What its quest put up is kept beside the looks the same.
					proposed: proposedAlong(session.id, here.quest, carrying.looksFrom),
					...(session.id === packs?.session ? packs.along : {}),
					largestFile: largest,
					watch,
				}),
			);
		} catch (error) {
			// Its trees wait for it here, unhandled, so they aren't carried
			// under the quest without it.
			for (const tree of trees) handled.add(folderNamed(tree, home));
			refused.push(`session ${session.id}: ${messageOf(error)}`);
			return;
		}
		files.push(away.file);
		tell(session.id, away.trees);
	};
	const last = here.resting.find(
		(session) => session.id === packs?.session && carries(session),
	);
	for (const session of here.resting) {
		if (session !== last && carries(session)) await carried(session);
	}
	// What the session carried last holds goes with it, after these.
	const waits = new Set(
		last === undefined ? [] : holds(last.id).map((tree) => tree.path),
	);
	const left = [
		...new Set([
			...here.trees,
			...here.held
				.filter((tree) => tree.sessions.some((one) => here.sessions.has(one)))
				.map((tree) => tree.path),
		]),
	].filter((path) => unhandled(path) && !waits.has(path));
	// A pack of one session alone leaves the hypha's own as it lies.
	if (!packs?.alone)
		try {
			// Only a done file written, or a failure, is timed: with no tree
			// left, or every tree skipped, nothing will arrive to pair with it.
			const quest = await timing(
				carrying,
				here.quest,
				(watch: Stopwatch) =>
					carryQuestTrees(
						exec,
						left,
						into,
						home,
						here.quest,
						largest,
						watch,
						pinned,
						carrying.room,
					),
				(carried) => carried.file !== undefined,
			);
			tell(here.quest, quest.trees);
			if (quest.file !== undefined) files.push(quest.file);
		} catch (error) {
			// Its earlier carry was put back; mycelium hears why from the failed line.
			refused.push(`the hypha's own trees: ${messageOf(error)}`);
		}
	if (last !== undefined) await carried(last);
	say({ kind: "done", files });
	if (refused.length === 0) return true;
	say({
		kind: "failed",
		why: `${refused.length === 1 ? "one thing was" : `${refused.length} things were`} refused, so the carry isn't whole: ${refused.join("; ")}`,
	});
	return false;
}

/**
 * Runs `carry` on a stopwatch of its own, handing what it timed to
 * `carrying`'s `timed` under `subject` as {@link timedAct} does, where
 * it fails or answers what `timesIt` takes.
 */
function timing<T>(
	carrying: CarryingRest,
	subject: string,
	carry: (watch: Stopwatch) => Promise<T>,
	timesIt?: (answer: T) => boolean,
): Promise<T> {
	return timedAct(
		carrying.clock,
		(timed) => carrying.timed(subject, timed),
		carry,
		timesIt,
	);
}

/**
 * Whether the done file `name` names a session file left as it is that
 * is larger than the share carries, so it never reached the other side.
 */
function tooLargeToShare(into: string, name: string, largest: number): boolean {
	const file = readHandover(doneFileOf(into, name))?.sessionFile;
	if (file === undefined || file.endsWith(ZIPPED)) return false;
	try {
		return statSync(join(into, file)).size > largest;
	} catch {
		// Gone: nothing too large is left to share.
		return false;
	}
}

function listing(dir: string): string[] {
	try {
		return readdirSync(dir);
	} catch {
		// No handover yet: nothing has been carried from here.
		return [];
	}
}
