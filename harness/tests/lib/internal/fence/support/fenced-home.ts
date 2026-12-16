/**
 * A command run through a real bubblewrap in the agent fence of a home
 * folder a test made, and the command that tries a link at a folder's
 * name there, for the fence's tests that run one.
 */

import { spawnSync } from "node:child_process";
import {
	type FencePlace,
	fenceArgs,
} from "../../../../../lib/internal/fence/fence.ts";

/** Whether `script` succeeds as a command in the agent fence of `place`, through `bwrap`. */
export function ranFenced(
	bwrap: string | undefined,
	place: FencePlace,
	script: string,
): boolean {
	const ran = spawnSync(
		bwrap ?? "bwrap",
		["--unshare-user", ...fenceArgs(place), "sh", "-c", script],
		{ encoding: "utf8" },
	);
	return ran.status === 0;
}

/**
 * A command that takes the folder `at` away, by removing it or moving
 * it aside, and lays a link to `to` at its name. `ln` alone makes its
 * link inside a folder that stands, which says nothing of the name.
 */
export const linkedOver = (at: string, to: string): string =>
	`rm -rf ${at}; mv ${at} ${at}.aside; ln -sT ${to} ${at}`;
