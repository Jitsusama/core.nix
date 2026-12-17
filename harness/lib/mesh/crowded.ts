/**
 * Crowded paths: the one cell placed to end many cells' meeting on a
 * file is told so, by its own harness, and no other is.
 *
 * Joel, 14 December: cells «are able to dynamically centralize
 * responsibilities». On 17 December one change passed its whole gate
 * eight times in a morning before it merged, each pass spent by a
 * landing that moved a file it shared with other heads; of 101 heads
 * then ready to merge, 51 changed a file that five or more of them
 * changed. Those files were lists every cell adds to, or one file
 * holding what many parts need, and the ones that were cured were cut
 * by a cell after the cost: a row a file, a phrase a line, a part
 * moved out.
 *
 * What a session's reading of the heads already holds says who is
 * placed to: of the cells whose pushed heads change a file, the one
 * whose head changes it most has the most of it in hand. Every cell's
 * harness reads the same pushed heads, so each finds the same cell,
 * and only that cell is told: the others are sent nothing, and the
 * cell told is sent nothing by them. It holds this only while its head
 * stands; when it lands the next asking finds the next.
 */

import type { Exec } from "../core/exec/index.ts";
import type { HeadCell, HeadsFound } from "./heads.ts";

/** What a line of a hypha's record says a telling of crowded paths was about. */
export const ABOUT_CROWDED = "crowded";

/** How many cells' heads, this session's among them, make a path crowded. */
export const CROWDED_FROM = 4;

/** The most crowded paths a note names; the rest are counted. */
export const MOST_CROWDED_SAID = 3;

/** The most cells a note names on one path. */
export const MOST_CROWD_SAID = 5;

/** The most paths one asking weighs the lines of, so it costs a bound. */
const MOST_WEIGHED = 40;

/** A path this session's head changes more than any other cell's does. */
export interface CrowdedPath {
	readonly path: string;
	/** The other cells whose heads change it, by address. */
	readonly cells: readonly HeadCell[];
}

/** The other cells on each path `found` shares, by path. */
function crowdOf(found: HeadsFound): Map<string, Map<string, HeadCell>> {
	const crowd = new Map<string, Map<string, HeadCell>>();
	for (const other of found.shared) {
		for (const path of other.paths) {
			const on = crowd.get(path) ?? new Map<string, HeadCell>();
			for (const cell of other.cells) on.set(cell.address, cell);
			crowd.set(path, on);
		}
	}
	return crowd;
}

/**
 * The paths of `found` that the heads of `CROWDED_FROM` cells or more
 * change and that this session's head changes most, by lines added and
 * removed since each left the trunk; where two change one alike, the
 * branch whose name sorts first. Nothing where the remote gave no
 * trunk, and a path whose lines git can't count is left out.
 */
export async function crowdedFound(
	exec: Exec,
	checkout: string,
	found: HeadsFound,
): Promise<CrowdedPath[]> {
	const { trunk } = found;
	if (trunk === undefined) return [];
	const crowd = [...crowdOf(found)]
		.filter(([, cells]) => cells.size + 1 >= CROWDED_FROM)
		.sort(
			([one, some], [other, others]) =>
				others.size - some.size || one.localeCompare(other),
		)
		.slice(0, MOST_WEIGHED);
	if (crowd.length === 0) return [];
	const paths = crowd.map(([path]) => path);

	/** The lines `head` added and removed in each of the paths weighed. */
	const linesOf = async (head: string) => {
		const said = await exec("git", [
			"-C",
			checkout,
			"diff",
			"--numstat",
			"--no-renames",
			"-z",
			`${trunk}...${head}`,
			"--",
			...paths,
		]);
		const lines = new Map<string, number>();
		if (said.code !== 0) return lines;
		for (const row of said.stdout.split("\0")) {
			const [added, removed, path] = row.split("\t");
			if (added === undefined || removed === undefined || !path) continue;
			// A file that is no text counts as changed, by no lines.
			lines.set(path, (Number(added) || 0) + (Number(removed) || 0));
		}
		return lines;
	};

	const own = await linesOf(found.head);
	const theirs = new Map<string, Map<string, number>>();
	for (const other of found.shared) {
		if (!other.paths.some((path) => paths.includes(path))) continue;
		theirs.set(other.branch, await linesOf(other.head));
	}
	return crowd.flatMap(([path, cells]) => {
		const mine = own.get(path);
		if (mine === undefined) return [];
		const most = found.shared.every((other) => {
			if (!other.paths.includes(path)) return true;
			const lines = theirs.get(other.branch)?.get(path) ?? 0;
			return mine > lines || (mine === lines && found.branch < other.branch);
		});
		return most
			? [
					{
						path,
						cells: [...cells.values()].sort((one, other) =>
							one.address.localeCompare(other.address),
						),
					},
				]
			: [];
	});
}

/**
 * The rule the cell told applies, as it is told it. Joel, 26 November:
 * «They always need to coordinate and collaborate, but we can't slow
 * down work», so nothing waits on the cut and doing nothing is allowed.
 */
export const CROWDED_RULE = `The rule, which every cell's harness applies to the same pushed heads and no hub rules on: where ${CROWDED_FROM} or more cells change one file, the cell whose head changes it most is the one placed to end their meeting there, and only that cell is told, which here is this session. Nothing waits on it and work goes on. Where the file is a list each cell adds to, cut it so each addition is a file or a line of its own, in this head or one beside it, and tell those cells by mesh_send where theirs then goes. Where it is no such list, or the cut is not this session's to make, do nothing. Say what was taken on with mesh_settle (with, about), which tool_search loads. It passes to the next cell when this head lands.`;

/** The cells on a crowded path, as a note names them. */
function crowdSaid(cells: readonly HeadCell[]): string {
	const said = cells
		.slice(0, MOST_CROWD_SAID)
		.map((one) => one.address)
		.join(", ");
	const more = cells.length - MOST_CROWD_SAID;
	return more > 0 ? `${said} and ${more} more` : said;
}

/**
 * What a session is told of the crowded paths its head on `branch`
 * changes most, or nothing where there are none. Only a branch's name,
 * addresses, paths and counts fill it.
 */
export function crowdedSaid(
	branch: string,
	crowded: readonly CrowdedPath[],
): string | null {
	if (crowded.length === 0) return null;
	const named = crowded
		.slice(0, MOST_CROWDED_SAID)
		.map((one) => `${one.path}, changed too by ${crowdSaid(one.cells)}`)
		.join("; ");
	const more = crowded.length - MOST_CROWDED_SAID;
	return `Shared ground, found by this session's own harness from what each cell pushed: ${named}${more > 0 ? `; and ${more} more files` : ""}. This session's head on ${branch} changes each more than any of theirs does. ${CROWDED_RULE}`;
}

/** The addresses of every cell the crowded paths name, each once. */
export function crowdedCells(crowded: readonly CrowdedPath[]): string[] {
	return [
		...new Set(crowded.flatMap((one) => one.cells.map((cell) => cell.address))),
	].sort();
}
