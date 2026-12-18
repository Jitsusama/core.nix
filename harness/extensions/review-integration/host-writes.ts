/**
 * How this machine's writes to a code host go, for the providers the
 * package ships (`lib/core/review/host-writes.ts`).
 *
 * A write runs in a checkout of the repository it writes to, looked
 * for where a session would point first: the checkout the call named
 * or sits in, the one the config says the repository is checked out
 * at, a tree the session asked the work tool for, then the checkout
 * the machine keeps in the folders its settings name as homes of
 * repositories. Whether the machine's host program refuses mutations
 * is read from the package config's `review` section, as
 * `hostMutations`, each time it is asked: a machine's keeper writes
 * it, and a session started before it was written must still hear it.
 *
 * The same places, in the same order, are where an act that ends a
 * change's branch looks for a checkout to end it in
 * (`tools/offer-ends-branch.ts`), so they are named apart from the
 * writes.
 */

import {
	checkoutFor,
	type HostWrites,
	hostWritesIn,
	type RepoLocator,
} from "../../lib/core/review/index.ts";
import {
	keptCheckoutOf,
	remoteSpelledBy,
} from "../../lib/core/work/kept-checkout.ts";
import { repositoryHomesHere } from "../../lib/internal/room/repository-homes.ts";
import { REVIEW_COMMANDS } from "./commands.ts";
import { loadReviewConfig } from "./config.ts";
import { ownWorktreePaths, REMOTE_PROBE_MS } from "./work.ts";

/** Asks one place for the folders a checkout of `repo` may stand in. */
export type CheckoutPlace = (repo: RepoLocator) => Promise<readonly string[]>;

/**
 * Where a checkout of a repository may stand on this machine, the
 * likeliest first, for the session `session` names when asked, whose
 * trees are looked in. Each names folders only: whether one is a
 * checkout of the repository is its asker's to have git say.
 */
export function checkoutPlacesFor(session: () => string): CheckoutPlace[] {
	return [
		async (repo) => (repo.localPath === undefined ? [] : [repo.localPath]),
		async (repo) => {
			const { config } = await loadReviewConfig();
			const configured = checkoutFor(repo.key, config);
			return configured === undefined ? [] : [configured];
		},
		() => ownWorktreePaths(session()),
		async (repo) => {
			const remote = remoteSpelledBy(repo.key);
			const kept =
				remote === undefined
					? undefined
					: keptCheckoutOf(remote, repositoryHomesHere());
			return kept === undefined ? [] : [kept];
		},
	];
}

/**
 * This machine's writes to a code host, for the session `session`
 * names when asked, whose trees are looked in.
 */
export function hostWritesFor(session: () => string): HostWrites {
	return hostWritesIn({
		run: async (command, args, cwd) => {
			const { code, stdout, stderr } = await REVIEW_COMMANDS.exec(
				command,
				[...args],
				{
					...(cwd === undefined ? {} : { cwd }),
					...(command === "git" ? { timeout: REMOTE_PROBE_MS } : {}),
				},
			);
			return { code, stdout, stderr };
		},
		places: checkoutPlacesFor(session),
		refusesMutations: async () =>
			(await loadReviewConfig()).config.hostMutations === "refused",
	});
}
