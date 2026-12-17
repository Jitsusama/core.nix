/**
 * The cells that hold a change a repository's host named, found from
 * what the machines' nodes keep.
 *
 * A branch read from the host alone names no cell (heads-proposed.ts),
 * so a session told of a clash with it was left to find the cell by
 * hand, and nothing was kept of the telling. Every machine writes the
 * changes its sessions proposed beside their hypha's record, with the
 * branch of each (lib/internal/carry/shared-changes.ts), and a node
 * answers a document of a hypha another machine keeps (hyphae.ts). So
 * the cell is found in two steps, both asked of the session's own
 * node: which hyphae's records say the branch's name (chemosense.ts),
 * a guess from words; then, for each such hypha a live cell is on,
 * the file of changes each of its cells' machines wrote, which holds
 * this change on this branch or doesn't. Only a file that holds it
 * names a cell, so a guess names nobody.
 *
 * Nothing another machine's record says is said on: it is compared and
 * no more, and the cells named are those this machine's presences
 * place on the hypha. On one machine another made (17 December) the
 * words were answered in 332 ms and a file in 123 ms, and of the 40
 * open changes that moved last the cells of 9 were named: a node
 * finds a hypha by its branch only where its journey says the name,
 * so most are still told by their change alone.
 */

import { relative } from "node:path";
import {
	sharedChangesIn,
	sharedChangesPath,
} from "../internal/carry/shared-changes.ts";
import { type Chemosensed, chemosenseWords, ROWS_MOST } from "./chemosense.ts";
import type { HeadCell } from "./heads.ts";
import { cellsByHypha, changeIsOf } from "./heads-recorded.ts";
import type { Hypha } from "./hyphae.ts";
import type { Presence } from "./presence.ts";

/** The most hyphae whose files one finding asks for, so it costs a bound. */
export const MOST_HYPHAE_ASKED = 6;

/** The most machines' files asked for of one hypha. */
const MOST_MACHINES_ASKED = 3;

/** The shortest part of a branch's name asked as a word of its own. */
const SHORTEST_PART = 3;

/** What a finding asks of the session's node, which a test stands in for. */
export interface HolderAsk {
	/** Which hyphae's records say `words`, at most `most` a machine. */
	sense(words: readonly string[], most: number): Promise<Chemosensed>;
	/** The text of `document` of `hypha`'s record, wherever it is kept. */
	read(hypha: string, document: string): Promise<Hypha>;
}

/**
 * The words a node is asked for `branch`: its name after the last
 * slash, whole where a node takes it as one word, and else its parts.
 * What stands before the slash is whose it is, which every branch of
 * theirs says.
 */
export function branchWords(branch: string): string[] {
	const name = branch.slice(branch.lastIndexOf("/") + 1);
	const whole = chemosenseWords([name]);
	if (whole.length > 0) return whole;
	return chemosenseWords([
		...new Set(
			name
				.split(/[^\p{Alphabetic}\p{N}]+/u)
				.filter((part) => part.length >= SHORTEST_PART),
		),
	]);
}

/**
 * Whether `text`, a machine's file of the changes `hypha` proposed,
 * holds the change numbered `change` of `repo` on `branch`, read at
 * `now`. A file that can't be read whole as that machine's holds
 * nothing.
 */
export function holdsChange(
	text: string,
	at: { readonly hypha: string; readonly machine: string },
	head: { readonly branch: string; readonly change: number },
	repo: string,
	now: number,
): boolean {
	const file = sharedChangesIn(text, at.hypha, at.machine, now);
	if (typeof file === "string") return false;
	return file.changes.some(
		(one) =>
			changeIsOf(repo, one.url) &&
			one.url.endsWith(`/pull/${head.change}`) &&
			one.stands?.head === head.branch,
	);
}

/**
 * The hyphae a node's answer names, each once, in the order said;
 * nothing where it is no answer of the machines asked.
 */
function hyphaeSaid(sensed: Chemosensed): string[] | undefined {
	if (!("machines" in sensed)) return undefined;
	return [
		...new Set(
			sensed.machines.flatMap((one) =>
				"said" in one ? one.said.rows.map((row) => row.quest) : [],
			),
		),
	];
}

/**
 * The cells on the hypha whose record holds the open change `head` of
 * `repo`, by what `ask` reaches at `now`; none where no record says
 * the branch's name or none that does holds the change, and nothing
 * where no node answered, which is no word that none holds it. Only a
 * hypha a session that hasn't ended is on is asked of, the session's
 * own left out, and of the files its cells' machines wrote.
 */
export async function changeHolders(
	ask: HolderAsk,
	self: { readonly session: string; readonly hypha?: string },
	repo: string,
	head: { readonly branch: string; readonly change: number },
	everyone: readonly Presence[],
	now: number,
): Promise<readonly HeadCell[] | undefined> {
	const words = branchWords(head.branch);
	if (words.length === 0) return [];
	const cells = cellsByHypha(self, everyone);
	const said = hyphaeSaid(await ask.sense(words, ROWS_MOST));
	if (said === undefined) return undefined;
	const named = said
		.filter((hypha) => cells.has(hypha))
		.slice(0, MOST_HYPHAE_ASKED);
	for (const hypha of named) {
		const on = cells.get(hypha) ?? [];
		const machines = [
			...new Set(on.flatMap((cell) => cell.machine ?? [])),
		].slice(0, MOST_MACHINES_ASKED);
		for (const machine of machines) {
			const document = relative("/", sharedChangesPath("/", machine));
			const answer = await ask.read(hypha, document);
			const text =
				"document" in answer && answer.document && "said" in answer.document
					? answer.document.said
					: undefined;
			if (text === undefined) continue;
			if (holdsChange(text, { hypha, machine }, head, repo, now)) return on;
		}
	}
	return [];
}
