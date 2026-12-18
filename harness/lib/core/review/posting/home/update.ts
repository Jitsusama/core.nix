/**
 * A pull's branch brought up from its base, for a machine the host
 * refuses and on any other.
 *
 * A session on a machine the host refuses by its address could not
 * bring its own pull's branch up, so the person's steward did it by
 * hand. Both ends are here. `updateAtHome` is what the host is asked,
 * with the sign-in of the machine it runs on, and it is the one judge:
 * the host says the pull is open and its author is the account signed
 * in, or nothing is asked of the host. A session's own tool runs it on
 * its own machine first; where the host refuses that machine,
 * `updatingHome` asks the machine that made it for the act
 * `pull-update`, whose program (`scripts/pi-pull-update-at-home.ts`)
 * runs the same judge there. What crosses is the pull's page alone.
 *
 * Every pass and refusal is one line of the record of the machine that
 * judged it, written before the act ends.
 */

import { isRecord } from "../../../../internal/record.ts";
import type { Exec } from "../../../exec/index.ts";
import type { HomeRoad } from "../../../web/at-home.ts";
import { actedAtHome, type HomeAct } from "./acted.ts";
import { type Asked, asked, pullSaid } from "./at-home.ts";
import { ENDS } from "./wire.ts";

/** The act a machine declares for bringing a pull's branch up. */
export const UPDATE_ACT = "pull-update";

/** What the host says where the branch already holds its base. */
const NOTHING_NEW = /no new commits on the base branch/i;

/** What the host says where the head is no longer the one named. */
const HEAD_MOVED = /expected head sha/i;

/** A pull's branch as the host was asked to bring it up. */
export interface Updated {
	/** The commit the branch stood at when the host was asked. */
	readonly was: string;
	/** Whether the branch held its base already, so nothing was asked. */
	readonly upToDate: boolean;
}

/** How a run ended: its answer, or the code and the line it ends with. */
export type UpdateEnded =
	| { readonly out: string; readonly updated: Updated }
	| { readonly code: number; readonly why: string };

/** What the judge is given on the machine it runs on. */
export interface UpdateDeps {
	readonly exec: Exec;
	/** Keeps one line of the record, or throws where it can't. */
	readonly record: (line: Record<string, unknown>) => void;
	readonly now?: () => Date;
}

/** The answer as it is written. */
export function updatedWritten(updated: Updated): string {
	return `${JSON.stringify(updated)}\n`;
}

/** The answer read, or nothing where it is no such answer. */
export function updatedFrom(stdout: string): Updated | undefined {
	try {
		const read: unknown = JSON.parse(stdout);
		if (!isRecord(read)) return undefined;
		const { was, upToDate } = read;
		return typeof was === "string" && typeof upToDate === "boolean"
			? { was, upToDate }
			: undefined;
	} catch {
		// No JSON: an answer that did not arrive whole.
		return undefined;
	}
}

/** What the host answered an ask to bring the branch up, judged. */
async function hostAsked(
	exec: Exec,
	ask: Asked & { ok: true },
	head: string,
): Promise<UpdateEnded> {
	const ran = await exec("gh", [
		"api",
		"-X",
		"PUT",
		`repos/${ask.owner}/${ask.repo}/pulls/${ask.number}/update-branch`,
		"-f",
		`expected_head_sha=${head}`,
	]);
	const said = `${ran.stderr}\n${ran.stdout}`.replace(/\s+/g, " ").trim();
	if (ran.code === 0 || NOTHING_NEW.test(said)) {
		const updated = { was: head, upToDate: ran.code !== 0 };
		return { out: updatedWritten(updated), updated };
	}
	return HEAD_MOVED.test(said)
		? {
				code: ENDS.moved,
				why: `the branch of ${ask.page} moved while it was asked: ${said}`,
			}
		: {
				code: ENDS.failed,
				why: `the host did not bring the branch of ${ask.page} up: ${said}`,
			};
}

/** What the host says of the pull, judged, and then the host asked. */
async function judged(
	exec: Exec,
	ask: Asked & { ok: true },
): Promise<UpdateEnded> {
	const pull = await pullSaid(
		exec,
		ask,
		`github:${ask.owner}/${ask.repo}`,
		async () => undefined,
	);
	if (!pull.open) {
		return { code: ENDS.moved, why: `the host says ${ask.page} is not open` };
	}
	if (pull.signedIn?.toLowerCase() !== pull.author.toLowerCase()) {
		return {
			code: ENDS.held,
			why: `${pull.author} wrote ${ask.page}, and a pull's branch is brought up for another machine only on a pull the account signed in here wrote`,
		};
	}
	return hostAsked(exec, ask, pull.head);
}

/**
 * Bring up the branch of the pull the `words` name, on this machine,
 * where the host says the pull is open and its author is the account
 * signed in here. The words are the act's row's, then the pull's page
 * last: `--host NAME [--host NAME]... [--repo OWNER/NAME]... PAGE`.
 */
export async function updateAtHome(
	deps: UpdateDeps,
	words: readonly string[],
): Promise<UpdateEnded> {
	const ask = asked(words, "a pull's branch is brought up on");
	let ended: UpdateEnded;
	if (!ask.ok) {
		ended = { code: ENDS.shape, why: ask.why };
	} else {
		try {
			ended = await judged(deps.exec, ask);
		} catch (error) {
			const why = error instanceof Error ? error.message : String(error);
			ended = { code: ENDS.failed, why };
		}
	}
	deps.record({
		at: (deps.now?.() ?? new Date()).toISOString(),
		act: UPDATE_ACT,
		page: words.at(-1) ?? "",
		...("out" in ended
			? { ended: 0, ...ended.updated }
			: { ended: ended.code, why: ended.why }),
	});
	return ended;
}

/** The act as it is asked of the person's own machine for `page`. */
export function updateOf(page: string): HomeAct {
	return {
		act: UPDATE_ACT,
		word: page,
		what: `the update of ${page}'s branch from its base`,
		moved:
			"A branch is brought up only on a pull that is open, at the commit it stood at when asked. Where the pull is open still, ask again.",
	};
}

/**
 * Has the person's own machine bring the branch of the pull at `page`
 * up, by `road`.
 *
 * @throws {HomeActRefused} Where it was not, or that is not known.
 */
export async function updatingHome(
	road: HomeRoad,
	page: string,
	signal?: AbortSignal,
): Promise<Updated & { readonly home: string }> {
	const acted = await actedAtHome(
		road,
		updateOf(page),
		(stdout) => updatedFrom(stdout) !== undefined,
		signal,
	);
	const updated = updatedFrom(acted.stdout);
	if (updated === undefined) throw new Error("an answer read whole is read");
	return { ...updated, home: acted.home };
}
