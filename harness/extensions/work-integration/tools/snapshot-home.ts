/**
 * Where a snapshot is cut from once this machine's own git could not
 * give its commit: a store of commits the machine that made this one
 * fetched for it, where the repository's host refuses this machine by
 * its address.
 *
 * A snapshot that fails for any other cause fails as it did. The
 * host is asked once, by `git ls-remote`, and only where it answers
 * with that refusal is the other machine asked
 * (`lib/core/work/snapshot-home.ts`).
 */

import { join } from "node:path";
import type { Exec } from "../../../lib/core/exec/index.ts";
import { saidMachineRefused } from "../../../lib/core/exec/machine-refused.ts";
import type { HomeRoad } from "../../../lib/core/web/at-home.ts";
import { remoteSpelledBy } from "../../../lib/core/work/kept-checkout.ts";
import {
	type CameHome,
	FROM_HOME,
	snapshotFromHome,
} from "../../../lib/core/work/snapshot-home.ts";
import type { TreeRequest } from "../../../lib/core/work/tree.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { questScratch } from "../../../lib/internal/sandbox/quest-folders.ts";
import { SANDBOX_VARIABLE } from "../../../lib/internal/sandbox/sandbox.ts";
import { homeRoad } from "../../../lib/internal/web/home.ts";

/**
 * Where the stores of commits fetched by another machine are kept: the
 * work state folder, which this account can always write, and not
 * beside the trees, which on a room lie in a folder it can't make
 * another in.
 */
const storesDir = () => join(stateDir("work"), FROM_HOME);

/**
 * How the commit `request` pins came by the person's own machine, or
 * nothing where the host does not refuse this machine, so the cut's
 * own failure stands: asked after that cut failed.
 */
export async function snapshotCameHome(
	exec: Exec,
	request: TreeRequest,
	signal?: AbortSignal,
	env: NodeJS.ProcessEnv = process.env,
	road: HomeRoad = homeRoad(env),
): Promise<CameHome | undefined> {
	const remote = request.repo.remoteUrl ?? remoteSpelledBy(request.repo.key);
	if (request.intent !== "snapshot" || remote === undefined) return undefined;
	const asked = await exec("git", ["ls-remote", "--heads", remote, "HEAD"]);
	if (asked.code === 0 || !saidMachineRefused(asked.stderr)) return undefined;
	return snapshotFromHome({
		exec,
		road,
		strict: env[SANDBOX_VARIABLE]?.trim() === "strict",
		scratch: questScratch(env.TMPDIR).own,
		stores: storesDir(),
		...(signal ? { signal } : {}),
	})(remote, request.commit);
}
