/**
 * What this machine's hyphae say of the trees a carry brought, for the
 * sweep's pass over them (`lib/core/work/carried-swept.ts`).
 *
 * That pass takes a tree once every session its records name is over,
 * and the node's word settles only the sessions it watched leave. One
 * it says was carried on, or says nothing of, is over where its hypha
 * is one nobody will come back to, and a hypha that lists the folder
 * among its trees keeps it while it is not. So this reads which
 * hyphae name a tree's sessions, in a README or beside it where a
 * room keeps its own, and which list its folder for this machine, and
 * says of each whether nobody will come back to it: by the one
 * judgement the pass over ended hyphae's trees goes by
 * (`ended-trees-swept.ts`), with its conditions and its refusals. A
 * hypha a cell present extends is not ended, sealed or not.
 *
 * It says, too, the sessions the cells present on this machine's mesh
 * run as, from every machine its node brings: one of those keeps its
 * tree whatever its hypha, since a session may have taken up another.
 *
 * It doesn't ask whether the node is there, as the pass over ended
 * hyphae's trees does before it reads the cells present: the pass it
 * answers asks it only once the node has said, at every socket, how
 * the trees' sessions stand, by the reader, which a node answers from
 * outside every hold. The other ask lists the node's sessions, which
 * a node does for a session's hold alone, so a sweep the machine's
 * timer runs never heard one: on 18 December 2026 two cloud machines'
 * first listings of their carried trees each said only that the node
 * didn't answer.
 *
 * Known wrong: a hypha keeps a session's record only so long, so a
 * session none names any more is no hypha's here, and its tree stays
 * unless the node saw it end or a hypha lists the folder.
 */

import type {
	CarriedAsked,
	HyphaeWord,
	HyphaOfCarried,
} from "../../../lib/core/work/carried-swept.ts";
import { resolvedPath } from "../../../lib/core/work/in-use.ts";
import type { QuestEntry } from "../../../lib/internal/quest/discovery/discovery.ts";
import { sessionsRead } from "../../../lib/internal/quest/sessions/seat-sessions.ts";
import { treesHere } from "../../../lib/internal/quest/workspace/tree-place.ts";
import {
	cellsPresent,
	type EndedTreesAsking,
	endedHyphae,
} from "./ended-trees-swept.ts";

/** A hypha with what it is to the trees asked after. */
interface Found extends HyphaOfCarried {
	/** The sessions asked after that it names. */
	readonly names: readonly string[];
	/** The folders asked after that it lists, each as it really stands. */
	readonly lists: readonly string[];
}

/** The node's answer, which the pass this answers heard before it asked. */
const NODE_ANSWERED = async (): Promise<unknown> => true;

/**
 * What the hyphae under `questsRoot`, in any realm, say of `trees`:
 * the hyphae of each, and which of them nobody will come back to; or
 * why that can't be told.
 */
export async function hyphaeOfCarried(
	asking: Pick<EndedTreesAsking, "questsRoot" | "env" | "sight">,
	trees: readonly CarriedAsked[],
): Promise<HyphaeWord> {
	const sessions = new Set(trees.flatMap((tree) => tree.sessions));
	const folders = new Set(trees.map((tree) => resolvedPath(tree.path)));
	const found = new Map<string, Found>();
	const asked = (entry: QuestEntry): boolean => {
		const { id, sessions: named, trees: listed } = entry.doc.frontMatter;
		const names = sessionsRead(entry.dir, named ?? [])
			.map((one) => one.id)
			.filter((one) => sessions.has(one));
		const lists = treesHere(listed ?? [])
			.map((tree) => resolvedPath(tree.path))
			.filter((path) => folders.has(path));
		if (names.length + lists.length === 0) return false;
		found.set(id, { id, dir: entry.dir, names, lists });
		return true;
	};
	const ended = await endedHyphae(
		{ ...asking, sight: { node: NODE_ANSWERED, ...asking.sight } },
		asked,
	);
	if (!Array.isArray(ended)) return ended;
	let present: Set<string>;
	try {
		present = new Set(
			(asking.sight?.presences ?? cellsPresent)().flatMap((one) =>
				one.session === undefined ? [] : [one.session],
			),
		);
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return {
			none: `the cells present on its mesh couldn't be read: ${why}`,
			once: "that is mended",
		};
	}
	const why = new Map(
		ended.map((one) => [
			one.id,
			one.sealed ? "is sealed" : "has had no live cell for seven days",
		]),
	);
	const hyphae = [...found.values()].map((one) => {
		const over = why.get(one.id);
		return over === undefined ? one : { ...one, ended: over };
	});
	return {
		naming: (session) => hyphae.filter((one) => one.names.includes(session)),
		listing: (path) => {
			const at = resolvedPath(path);
			return hyphae.filter((one) => one.lists.includes(at));
		},
		present,
	};
}
