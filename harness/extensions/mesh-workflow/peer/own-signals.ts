/**
 * A switch to a commit that no daemon hears, judged by the session
 * that waits on it.
 *
 * On a machine made to run sessions no desktop's daemon runs, and the
 * person's own machine judges, for an item raised elsewhere, only its
 * own boot or plain switch: whether it runs a commit is not asked of
 * it. So mesh_wait kept nothing for `switch:<commit>` there, and a
 * session that had merged a change could not wait on the person's
 * machine running it: 75 such waits were refused on twelve of those
 * machines in one day (17 December). What that daemon reads is told
 * to every machine now: a node says the commit each machine the
 * person works at is built from (lib/mesh/built-from.ts). So the
 * session hears it itself, paced as its own checks are
 * (own-checks.ts): it asks its node what those machines are built
 * from and, where a build is not the commit itself, asks the
 * commit's host which repository holds the commit and whether the
 * build is that commit or ahead of it there.
 *
 * An item that names a machine is held to that machine; one that
 * names none is heard once any machine the person works at is built
 * from the commit or past it, since a change is theirs once a machine
 * they work at runs it. A machine no node says a build of is never
 * heard, so such an item waits until its session settles it.
 *
 * Not held: a build's answer is kept for the life of this load, so a
 * build once found behind a commit is not asked of again, and a
 * history rewritten under it is not seen. A host that is not asked
 * through `gh`, or that answers nothing, says nothing: the item
 * waits, and its session settles it with done: true. The system's
 * commit is all a node says, so a tool an account installs for itself
 * may still be a build of another commit.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { type BuiltFrom, builtFromAt } from "../../../lib/mesh/built-from.ts";
import type { RunGh } from "../../../lib/mesh/looks/trunk-held.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";

/** How long one ask of a commit's host may take as a switch is heard. */
const SWITCH_HOST_PATIENCE_MS = 15_000;

/** A signal an item waits on, with the machine the item names, if any. */
export interface OwnSignal {
	readonly signal: string;
	readonly machine?: string;
}

/**
 * Whether a signal has come, as its item's own session hears it. It
 * answers false, never throws, where nothing can say yet.
 */
export type HearsSignal = (
	asked: OwnSignal,
	ending?: AbortSignal,
) => Promise<boolean>;

/** What hearing a switch asks: the node, and the commit's host. */
export interface SwitchAsks {
	/** The machines that say what they are built from; nothing where no node answers. */
	readonly built: () => Promise<readonly BuiltFrom[] | undefined>;
	/** Runs `gh`; one that answers nothing asks no host. */
	readonly gh: RunGh;
}

/** A switch to a commit: the commit, by seven to forty of its hex. */
const TO_A_COMMIT = /^switch:([0-9a-f]{7,40})$/;

/** A repository as its host names one: an owner, a slash and a name. */
const REPOSITORY = /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/;

/** The most repositories asked of for one commit, where forks hold it too. */
const MOST_REPOSITORIES = 3;

/** Whether `signal` is one its item's session hears itself: a switch to a commit. */
export function hearsItself(signal: string): boolean {
	return TO_A_COMMIT.test(signal);
}

/**
 * What hears a switch to a commit for a session on this machine, or
 * nothing where the machine is not one made to run sessions: there a
 * desktop's daemon hears it, or nothing does yet and the item's
 * answer says so.
 */
export function hearsHere(
	pi: Pick<ExtensionAPI, "exec">,
	env: NodeJS.ProcessEnv,
): HearsSignal | undefined {
	if (workerSocket(env) === undefined) return undefined;
	return switchHeard({
		built: () => builtFromAt(),
		gh: async (args) =>
			(await pi.exec("gh", [...args], { timeout: SWITCH_HOST_PATIENCE_MS }))
				.stdout,
	});
}

/**
 * What hears a switch to a commit through `asks`, keeping each
 * answer a host gave of a build and a commit so neither is asked of
 * twice.
 */
export function switchHeard(asks: SwitchAsks): HearsSignal {
	// The repositories that hold a commit, and whether a build holds it.
	const holders = new Map<string, readonly string[]>();
	const holds = new Map<string, boolean>();
	const holdersOf = async (commit: string) => {
		const known = holders.get(commit);
		if (known) return known;
		const answer = await asks.gh([
			"api",
			`search/commits?q=hash:${commit}`,
			"--jq",
			".items[].repository.full_name",
		]);
		const found = (answer ?? "")
			.split("\n")
			.map((line) => line.trim())
			.filter((line) => REPOSITORY.test(line) && !line.includes(".."))
			.slice(0, MOST_REPOSITORIES);
		if (found.length > 0) holders.set(commit, found);
		return found;
	};
	const reaches = async (build: string, commit: string) => {
		if (build.startsWith(commit)) return true;
		const key = `${commit} ${build}`;
		const known = holds.get(key);
		if (known !== undefined) return known;
		const said: string[] = [];
		for (const repository of await holdersOf(commit)) {
			const answer = await asks.gh([
				"api",
				`repos/${repository}/compare/${commit}...${build}`,
				"--jq",
				".status",
			]);
			said.push(answer?.trim() ?? "");
		}
		const reached = said.some((one) => one === "ahead" || one === "identical");
		// Kept only where every repository that holds the commit answered.
		if (reached || (said.length > 0 && said.every((one) => one !== ""))) {
			holds.set(key, reached);
		}
		return reached;
	};
	return async ({ signal, machine }) => {
		const commit = TO_A_COMMIT.exec(signal)?.[1];
		if (commit === undefined) return false;
		try {
			const built = (await asks.built()) ?? [];
			for (const one of built) {
				if (machine !== undefined && one.machine !== machine) continue;
				if (await reaches(one.commit, commit)) return true;
			}
		} catch {
			// A node or a host that failed now: the next look asks again.
		}
		return false;
	};
}
