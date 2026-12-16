/**
 * A home folder a test makes for itself, a command run through a real
 * bubblewrap in that home's agent fence, and the command that tries a
 * link at a folder's name there, for the fence's tests that run one.
 */

import { spawnSync } from "node:child_process";
import { mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	type FencePlace,
	fenceArgs,
} from "../../../../../lib/internal/fence/fence.ts";

/**
 * A folder of a test's own under the temporary folder, named from
 * `prefix`, by the path the fence knows it by: its links resolved,
 * since the temporary folder is a link on some machines.
 */
export const madeHome = (prefix: string): string =>
	realpathSync(mkdtempSync(join(tmpdir(), prefix)));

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
