/**
 * What this machine's hyphae say of the trees a carry brought, for the
 * sweep's pass over them (`lib/core/work/carried-swept.ts`).
 *
 * That pass takes a tree once every session its records name is over,
 * and the node's word settles only the sessions it watched leave. One
 * it says was carried on, or says nothing of, is over where its hypha
 * is one nobody will come back to, and a hypha that lists the folder
 * among its trees keeps it while it is not. So this reads which
 * hyphae name a tree's sessions, in a README or in any machine's file
 * of its sessions beside it, kept there or taken out, and which list
 * its folder for this machine, and
 * says of each whether nobody will come back to it: by the one
 * judgement the pass over ended hyphae's trees goes by
 * (`ended-trees-swept.ts`), with its conditions and its refusals. A
 * hypha a cell present extends is not ended, sealed or not.
 *
 * It says, too, the sessions the cells present on this machine's mesh
 * run as, from every machine its node brings: one of those keeps its
 * tree whatever its hypha, since a session may have taken up another.
 *
 * Every machine's file is read, not this machine's alone, since a
 * session carried on is taken out of the file of the machine it left
 * and written into the next one's: on 18 December 2026 the first
 * listing on two cloud machines kept 44 trees whose sessions had been
 * carried on, each saying no hypha read there named its session,
 * while the hypha's record stood there with another machine's file
 * naming it. A file that is there and can't be read leaves the whole
 * reading unsaid: it may name a session for a hypha that lives.
 *
 * A hypha that isn't sealed is ended by seven days without a live
 * cell, and that is counted from this machine's records of sessions
 * alone, while a carried tree's session is by its nature one that
 * went on to another machine. So of a session another machine's file
 * still keeps attached, such a hypha isn't said to be ended: it may
 * be worked there daily. Its sealing says so on every machine.
 *
 * Whether the node is there is asked as the pass over ended hyphae's
 * trees asks it, by the reader, which a node answers from outside
 * every hold, and held to the check of how the node is asked that the
 * sweep's runner hands in: left out, nothing is said of any hypha, and
 * the pass this answers takes nothing. A presence file on this
 * machine's mesh that reads as none, while no node says its session
 * ended, leaves it unsaid too, as it does there.
 *
 * Known wrong: a hypha keeps a session's record only so long, so a
 * session none names any more is no hypha's here, and its tree stays
 * unless the node saw it end or a hypha lists the folder.
 */

import type {
	CarriedAsked,
	HyphaeWord,
	HyphaOfCarried,
} from "../../../../lib/core/work/carried-judged.ts";
import { resolvedPath } from "../../../../lib/core/work/in-use.ts";
import { LeftUnread } from "../../../../lib/internal/carry/beside-record.ts";
import { thisMachine } from "../../../../lib/internal/machine/machine.ts";
import type { QuestEntry } from "../../../../lib/internal/quest/discovery/discovery.ts";
import {
	everySeatsSessions,
	sessionsRead,
} from "../../../../lib/internal/quest/sessions/seat-sessions.ts";
import { treesHere } from "../../../../lib/internal/quest/workspace/tree-place.ts";
import { type EndedTreesAsking, endedHyphae } from "./ended-trees-swept.ts";

/** A hypha with what it is to the trees asked after. */
interface Found extends HyphaOfCarried {
	/** The sessions asked after that it names. */
	readonly names: readonly string[];
	/** The folders asked after that it lists, each as it really stands. */
	readonly lists: readonly string[];
	/** The sessions asked after that another machine's file keeps attached. */
	readonly elsewhere: readonly string[];
}

/** Why a hypha seven days quiet here isn't ended for a session kept elsewhere. */
const KEPT_ELSEWHERE =
	"isn't sealed, and another machine's file of its sessions keeps that session attached, so nothing read here says nobody works on it there";

/** What is said of a hypha ended only by its quiet days here. */
const QUIET = "has had no live cell for seven days";

/**
 * What the hyphae under `questsRoot`, in any realm, say of `trees`:
 * the hyphae of each, and which of them nobody will come back to; or
 * why that can't be told.
 */
export async function hyphaeOfCarried(
	asking: Pick<EndedTreesAsking, "questsRoot" | "env" | "frees" | "sight">,
	trees: readonly CarriedAsked[],
): Promise<HyphaeWord> {
	const sessions = new Set(trees.flatMap((tree) => tree.sessions));
	const folders = new Set(trees.map((tree) => resolvedPath(tree.path)));
	const found = new Map<string, Found>();
	const passed = new Set<string>();
	const here = thisMachine(asking.env);
	const asked = (entry: QuestEntry): boolean => {
		const { id, sessions: named, trees: listed } = entry.doc.frontMatter;
		// Asked more than once of each hypha, and read once.
		if (found.has(id)) return true;
		if (passed.has(id)) return false;
		const seats = everySeatsSessions(entry.dir);
		const beside = seats.flatMap((seat) => [
			...seat.sessions.map((one) => one.id),
			...seat.gone,
		]);
		const elsewhere = seats
			.filter((seat) => seat.machine !== here)
			.flatMap((seat) => seat.sessions)
			.filter((one) => one.status !== "detached" && sessions.has(one.id))
			.map((one) => one.id);
		const names = [
			...new Set([
				...sessionsRead(entry.dir, named ?? []).map((one) => one.id),
				...beside,
			]),
		].filter((one) => sessions.has(one));
		const lists = treesHere(listed ?? [])
			.map((tree) => resolvedPath(tree.path))
			.filter((path) => folders.has(path));
		if (names.length + lists.length === 0) {
			passed.add(id);
			return false;
		}
		found.set(id, { id, dir: entry.dir, names, lists, elsewhere });
		return true;
	};
	let judged: Awaited<ReturnType<typeof endedHyphae>>;
	try {
		judged = await endedHyphae(asking, asked);
	} catch (error) {
		if (!(error instanceof LeftUnread)) throw error;
		return {
			none: `a machine's file of a hypha's sessions couldn't be read, and it may name a session for a hypha that lives: ${error.message}`,
			once: "that is mended",
		};
	}
	if ("none" in judged) return judged;
	const why = new Map(
		judged.ended.map((one) => [one.id, one.sealed ? "is sealed" : QUIET]),
	);
	const hyphae = [...found.values()].map((one) => {
		const over = why.get(one.id);
		return over === undefined ? one : { ...one, ended: over };
	});
	return {
		naming: (session) =>
			hyphae
				.filter((one) => one.names.includes(session))
				.map((one) => {
					if (one.ended !== QUIET || !one.elsewhere.includes(session)) {
						return one;
					}
					const { ended: _, ...unended } = one;
					return { ...unended, keeps: KEPT_ELSEWHERE };
				}),
		listing: (path) => {
			const at = resolvedPath(path);
			return hyphae.filter((one) => one.lists.includes(at));
		},
		// Read once, with the cells that keep their hyphae from ending.
		present: new Set(judged.sessions),
	};
}
