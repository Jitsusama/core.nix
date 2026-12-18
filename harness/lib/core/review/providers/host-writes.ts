/**
 * How a provider's writes to its code host go on a machine: where
 * each runs, and whether the machine's host program takes a mutation.
 *
 * A machine may keep the program that reaches a host, as `gh` does
 * GitHub, and judge a write by the folder it runs in: on 18 December a
 * proposal was refused on such a machine, whose program takes a write
 * only from a checkout of the repository written to, and every write
 * here ran in whatever folder pi did. A write says which repository it is for, so it is run in a
 * checkout of that repository wherever the machine can name one, the
 * first of the places it is given whose origin is the repository. A
 * write for a repository no place holds runs as it always did, since
 * most machines ask nothing of where one runs; where it then fails
 * and nothing shows the host or the network failed it, what it wrote
 * ends on how to give a checkout. A checkout once found is used for
 * the repository's later writes while git still says it is one, so a
 * run of writes walks the places once.
 *
 * Such a machine may refuse a mutation outright, and says so in its
 * settings rather than leaving each act to fail in the program's own
 * words. A provider asks before an act only a mutation does, and
 * refuses it with {@link mutationRefused}.
 */

import type { Exec, ExecResult } from "../../exec/index.ts";
import {
	namesOneRepository,
	remoteSpelledBy,
} from "../../work/kept-checkout.ts";
import type { RepoLocator } from "../change.ts";

/** How writes to a code host go on this machine. */
export interface HostWrites {
	/**
	 * The exec a write to `repo`'s host runs through: in a checkout of
	 * `repo` where the machine names one, and as any command runs where
	 * it names none.
	 */
	execFor(repo: RepoLocator): Promise<Exec>;
	/** Whether the machine's settings say its host program refuses mutations. */
	refusesMutations(): Promise<boolean>;
}

/** Writes that run wherever `exec` does, on a machine that takes mutations. */
export function writesAnywhere(exec: Exec): HostWrites {
	return {
		execFor: async () => exec,
		refusesMutations: async () => false,
	};
}

/** What a machine gives the search for a checkout to write from. */
export interface CheckoutSearch {
	/** Run a command, in `cwd` where one is named. */
	readonly run: (
		command: string,
		args: string[],
		cwd?: string,
	) => Promise<ExecResult>;
	/**
	 * Where a checkout of a repository may stand, the likeliest first.
	 * Each is asked only where those before it held none, since a later
	 * one may walk folders.
	 */
	readonly places: readonly ((
		repo: RepoLocator,
	) => Promise<readonly string[]>)[];
	/** Whether the machine's settings say its host program refuses mutations. */
	readonly refusesMutations: () => Promise<boolean>;
}

/** How the host's program says the host itself answered a call. */
const HOST_ANSWERED = /\(HTTP \d{3}\)/;

/** How a program says it never reached its host. */
const HOST_UNREACHED =
	/\b(?:error connecting|dial tcp|no such host|timed out|timeout)\b/i;

/**
 * Whether a failed call may have been refused for where it ran: it
 * said why, and nothing it wrote shows the host answered (a status,
 * or a body on stdout, as a refused GraphQL call leaves) or was never
 * reached. A call that was killed says nothing and is none.
 */
function maybeRefusedHere(ran: ExecResult): boolean {
	return (
		ran.code !== 0 &&
		ran.stderr.trim() !== "" &&
		ran.stdout.trim() === "" &&
		!HOST_ANSWERED.test(ran.stderr) &&
		!HOST_UNREACHED.test(ran.stderr)
	);
}

/** What a failed write that ran in no checkout of `key` ends on. */
function noCheckoutOf(key: string): string {
	return `This machine found no checkout of ${key} to run that in, so it ran where pi does: of the checkout the call named, the one its review settings name, this session's trees and the folders its settings name as homes of repositories, git said of none that its origin is that repository. If its host program refused the write for where it ran, give it a checkout and ask again: name one with \`repo\`, or cut a tree of it with \`work tree\`.`;
}

/**
 * Writes that run in a checkout of the repository written to, found
 * by `search`: the first folder of its places whose origin, as git
 * says it there, is the repository.
 */
export function hostWritesIn(search: CheckoutSearch): HostWrites {
	const anywhere: Exec = (command, args) => search.run(command, args);

	/** The checkout each remote's last write ran in. */
	const found = new Map<string, string>();

	async function holds(folder: string, remote: string): Promise<boolean> {
		const origin = await search
			.run("git", ["-C", folder, "remote", "get-url", "origin"])
			// A git that can't run in a folder proves no checkout there.
			.catch(() => undefined);
		return (
			origin?.code === 0 && namesOneRepository(origin.stdout.trim(), remote)
		);
	}

	async function checkoutOf(remote: string, repo: RepoLocator) {
		const before = found.get(remote);
		if (before !== undefined && (await holds(before, remote))) return before;
		found.delete(remote);
		for (const place of search.places) {
			// A place that can't be read holds no checkout: the write still
			// runs, by the places after it or as it always did.
			const folders = await place(repo).catch(() => []);
			for (const folder of folders) {
				if (await holds(folder, remote)) {
					found.set(remote, folder);
					return folder;
				}
			}
		}
		return undefined;
	}

	return {
		async execFor(repo) {
			const remote = remoteSpelledBy(repo.key);
			if (remote === undefined) return anywhere;
			const checkout = await checkoutOf(remote, repo);
			if (checkout !== undefined) {
				return (command, args) => search.run(command, args, checkout);
			}
			return async (command, args) => {
				const ran = await search.run(command, args);
				if (!maybeRefusedHere(ran)) return ran;
				const heard = ran.stderr.replace(/\n+$/, "");
				return {
					...ran,
					stderr: `${heard}${heard === "" ? "" : "\n"}${noCheckoutOf(repo.key)}`,
				};
			};
		},
		refusesMutations: search.refusesMutations,
	};
}

/**
 * Why an act the host does only by a mutation is refused on a machine
 * whose settings say its host program refuses them. `does` says the
 * host and the act, as `GitHub marks a pull request ready`, and `left`
 * what was left as it was, as `o/r#7 was not marked ready`.
 */
export function mutationRefused(does: string, left: string): string {
	return `This machine's settings say its host program refuses mutations (review.hostMutations), and ${does} only by one, so ${left}. Ask the network for a session on a machine whose settings don't say so: \`mesh_send\` to \`need\`, \`about\` the repository, saying the change, the act and that this machine's host program refuses it.`;
}
