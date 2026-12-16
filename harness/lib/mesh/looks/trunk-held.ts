/**
 * The newest point of a repository's trunk that a commit holds, asked
 * of the repository's host once a commit and kept, so what a machine
 * is built from can be held against when a change merged (reach.ts).
 *
 * A node says the commit a machine is built from and nothing of when
 * that commit was made or which repository it is of. GitHub's compare
 * of a trunk with a commit answers both in one call: it knows the
 * commit or it doesn't, and where it does, the newest commit the two
 * share is the point of trunk the machine holds, with its time. For a
 * commit on trunk that is the commit itself; for one on a branch cut
 * from trunk, where the branch left it. A commit's history never
 * changes, so an answer is kept for good, one file a commit, and a
 * repository that doesn't hold the commit is asked of again only
 * after {@link ASK_AGAIN_MS}, since a fork can push it later.
 *
 * Only a repository on github.com is asked: every other host's
 * changes stay not known as reached.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { stateDir } from "../../internal/paths.ts";
import { isRecord } from "../../internal/record.ts";
import { writeWhole } from "../../internal/write-whole.ts";
import type { TrunkHeld } from "./reach.ts";

/** The version of a kept answer's shape. */
const HELD_VERSION = 1;

/** Where this machine keeps what each commit holds of each trunk. */
export function trunkHeldDir(): string {
	return stateDir("trunk-held");
}

/** How long a repository that didn't hold a commit waits to be asked again. */
export const ASK_AGAIN_MS = 60 * 60_000;

/** A commit as it names a file: git's hex, whole. */
const COMMIT = /^[0-9a-f]{40,64}$/;

/** A repository on GitHub, as a change's URL names it (own-landed.ts). */
const ON_GITHUB = /^github\.com\/([\w.-]+)\/([\w.-]+)$/;

/** A branch as a host names one: no space, and nothing a path walks by. */
const BRANCH = /^[\w./-]+$/;

/** A repository asked of a commit that it didn't hold, and when. */
interface NotHeld {
	readonly repository: string;
	/** When the ask that found so began, in milliseconds. */
	readonly at: number;
}

/** What is kept of one commit: where it holds a trunk, and where it holds none. */
export interface KeptOfCommit {
	readonly held: readonly TrunkHeld[];
	readonly not: readonly NotHeld[];
}

/** A repository and the branch that is its trunk. */
export interface Trunk {
	readonly repository: string;
	readonly trunk: string;
}

/** The file `dir` keeps what is known of `commit` in. */
function heldFile(dir: string, commit: string): string {
	return join(dir, `${commit}.json`);
}

/** The held points a kept file lists, each read whole or left out. */
function heldIn(list: unknown): TrunkHeld[] {
	if (!Array.isArray(list)) return [];
	return list.flatMap((one: unknown) =>
		isRecord(one) &&
		typeof one.repository === "string" &&
		typeof one.made === "number" &&
		Number.isFinite(one.made)
			? [{ repository: one.repository, made: one.made }]
			: [],
	);
}

/** The repositories a kept file lists as not holding the commit. */
function notIn(list: unknown): NotHeld[] {
	if (!Array.isArray(list)) return [];
	return list.flatMap((one: unknown) =>
		isRecord(one) &&
		typeof one.repository === "string" &&
		typeof one.at === "number" &&
		Number.isFinite(one.at)
			? [{ repository: one.repository, at: one.at }]
			: [],
	);
}

/**
 * What `dir` keeps of `commit`: nothing held and nothing asked where
 * no file is there, it can't be read or it is of another shape, so a
 * torn file is asked of afresh rather than trusted.
 */
export function keptOfCommit(dir: string, commit: string): KeptOfCommit {
	const none = { held: [], not: [] };
	if (!COMMIT.test(commit)) return none;
	try {
		const kept: unknown = JSON.parse(
			readFileSync(heldFile(dir, commit), "utf8"),
		);
		if (!isRecord(kept) || kept.v !== HELD_VERSION) return none;
		return { held: heldIn(kept.held), not: notIn(kept.not) };
	} catch {
		// No file yet, or one that can't be read: nothing is known.
		return none;
	}
}

/**
 * The repositories among `trunks` to ask of `commit` at `now`: each on
 * GitHub that `kept` neither holds a point for nor found without the
 * commit in the last {@link ASK_AGAIN_MS}, once.
 */
export function dueOfCommit(
	kept: KeptOfCommit,
	trunks: readonly Trunk[],
	now: number,
): Trunk[] {
	const held = new Set(kept.held.map((one) => one.repository));
	const lately = new Set(
		kept.not
			.filter((one) => now - one.at < ASK_AGAIN_MS)
			.map((one) => one.repository),
	);
	const due = new Map<string, Trunk>();
	for (const one of trunks) {
		if (!ON_GITHUB.test(one.repository) || !BRANCH.test(one.trunk)) continue;
		if (held.has(one.repository) || lately.has(one.repository)) continue;
		if (!due.has(one.repository)) due.set(one.repository, one);
	}
	return [...due.values()];
}

/**
 * What `gh` is run with to ask where `commit` holds `asked`'s trunk, or
 * nothing where the repository is not on GitHub or the commit or the
 * branch is not shaped as one. Its answer is cut to the two fields
 * {@link heldFrom} reads, since a compare lists every commit between.
 */
export function heldAskOf(asked: Trunk, commit: string): string[] | undefined {
	const found = ON_GITHUB.exec(asked.repository);
	if (!found?.[1] || !found[2]) return undefined;
	if (!COMMIT.test(commit) || !BRANCH.test(asked.trunk)) return undefined;
	return [
		"api",
		// The repository is one of github.com's, whatever host gh would
		// otherwise ask.
		"--hostname",
		"github.com",
		`repos/${found[1]}/${found[2]}/compare/${asked.trunk}...${commit}`,
		"--jq",
		"{status: .status, made: .merge_base_commit.commit.committer.date}",
	];
}

/**
 * What the host's answer says: when the point of trunk the commit
 * holds was made, in milliseconds; `"not-held"` where the host says it
 * knows no such commit there; or nothing where the answer is neither,
 * as one cut short or refused for another reason, which is asked of
 * again rather than kept.
 */
export function heldFrom(answer: string): number | "not-held" | undefined {
	let said: unknown;
	try {
		said = JSON.parse(answer.trim().split("\n")[0] ?? "");
	} catch {
		// No answer this reader knows.
		return undefined;
	}
	if (!isRecord(said)) return undefined;
	if (said.status === "404" || said.status === 404) return "not-held";
	const made =
		typeof said.made === "string" ? Date.parse(said.made) : Number.NaN;
	return Number.isFinite(made) ? made : undefined;
}

/**
 * Keep what the ask of `repository` begun at `now` found of `commit`,
 * beside what is kept: the point it holds, which stands for good, or
 * that the repository holds no such commit. Whether it was written.
 */
export function keepOfCommit(
	dir: string,
	commit: string,
	repository: string,
	found: number | "not-held",
	now: number,
): boolean {
	if (!COMMIT.test(commit)) return false;
	const kept = keptOfCommit(dir, commit);
	const others = <T extends { readonly repository: string }>(
		list: readonly T[],
	) => list.filter((one) => one.repository !== repository);
	const held =
		found === "not-held"
			? kept.held
			: [...others(kept.held), { repository, made: found }];
	const not =
		found === "not-held"
			? [...others(kept.not), { repository, at: now }]
			: others(kept.not);
	try {
		writeWhole(
			heldFile(dir, commit),
			`${JSON.stringify({ v: HELD_VERSION, commit, held, not })}\n`,
		);
		return true;
	} catch {
		// Unwritable now: asked again by whoever reads next.
		return false;
	}
}

/**
 * The repositories among `trunks` that `dir` keeps no answer of for
 * `commit`: neither a point it holds nor that the repository doesn't
 * hold it. Whether a machine built from the commit holds their trunk
 * is not known yet, which is not its being built from something else:
 * a host that couldn't be asked leaves a repository here, and so does
 * one on a host that is never asked.
 */
export function unansweredOf(
	dir: string,
	commit: string,
	trunks: readonly Trunk[],
): string[] {
	const kept = keptOfCommit(dir, commit);
	const answered = new Set(
		[...kept.held, ...kept.not].map((one) => one.repository),
	);
	return [
		...new Set(
			trunks
				.map((one) => one.repository)
				.filter((repository) => !answered.has(repository)),
		),
	];
}

/** Runs `gh` with `args`, answering what it wrote, or nothing where it couldn't run. */
export type RunGh = (args: readonly string[]) => Promise<string | undefined>;

/**
 * Where `commit` holds each of `trunks`, asking the host of what `dir`
 * doesn't keep yet and keeping what it says. A host that can't be
 * asked now leaves what was kept, so a reading made meanwhile says
 * less, never something else.
 */
export async function trunkHeldBy(
	dir: string,
	commit: string,
	trunks: readonly Trunk[],
	run: RunGh,
	now: number,
): Promise<TrunkHeld[]> {
	const due = dueOfCommit(keptOfCommit(dir, commit), trunks, now);
	await Promise.all(
		due.map(async (asked) => {
			const args = heldAskOf(asked, commit);
			if (args === undefined) return;
			const answer = await run(args).catch(() => undefined);
			const found = answer === undefined ? undefined : heldFrom(answer);
			if (found !== undefined) {
				keepOfCommit(dir, commit, asked.repository, found, now);
			}
		}),
	);
	return [...keptOfCommit(dir, commit).held];
}
