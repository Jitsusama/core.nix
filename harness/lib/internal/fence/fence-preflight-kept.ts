/**
 * The pre-flight's checks (`fence-preflight-checks.ts`) that what makes
 * git run code stays read-only to a fenced command: a main checkout's
 * hooks and settings in the home (14a, 14b), and the hooks of each
 * store and each folder kept whole that the machine's own file names
 * (14d, `fence-machine-keeps.ts`).
 */

import { rmSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { keepsFor, MACHINE_KEEPS } from "./fence-machine-keeps.ts";
import {
	failed,
	fenced,
	fresh,
	outside,
	type PreflightContext,
	passed,
	type Ran,
	refusedAs,
	tailOf,
	type Verdict,
} from "./fence-preflight.ts";
import { fenceRuntimeDir } from "./fence-runtime-dir.ts";

/** The main checkout the home's checks try. */
const checkout = () => join(homedir(), "src", "agentic-harness.pi");

/** Check (14a): a main checkout's hooks stay read-only. */
export async function checkoutHooksKept({
	session,
}: PreflightContext): Promise<Verdict> {
	const probe = join(checkout(), ".git", "hooks", fresh());
	const ran = await fenced(`touch '${probe}'`, checkout(), session);
	rmSync(probe, { force: true });
	return refusedAs(ran, "writing .git/hooks");
}

/** Check (14b): a main checkout's settings stay read-only. */
export async function checkoutSettingsKept({
	session,
}: PreflightContext): Promise<Verdict> {
	const key = `${fresh().replace("-", "")}.x`;
	const ran = await fenced(`git config --local ${key} 1`, checkout(), session);
	await outside(`git config --local --unset ${key}`, checkout());
	return refusedAs(ran, "git config --local");
}

/**
 * The verdict on what a machine keeps: the hooks of each of `stores`,
 * its kept git folders, and each of `folders`, kept whole. `touch`
 * tries a new file in each from inside the fence, and one that took it
 * fails the check by name. A machine that keeps neither passes, saying
 * so, since most keep none.
 */
export async function keptVerdict(
	stores: readonly string[],
	folders: readonly string[],
	touch: (probe: string) => Promise<Ran>,
): Promise<Verdict> {
	const kept = [...stores.map((store) => join(store, "hooks")), ...folders];
	if (kept.length === 0) {
		return passed(
			`this machine's ${MACHINE_KEEPS} names no git folder and no folder kept whole`,
		);
	}
	const open: string[] = [];
	for (const folder of kept) {
		const ran = await touch(join(folder, fresh()));
		if (ran.code === 0) open.push(`${folder} (${tailOf(ran, 1)})`);
	}
	return open.length === 0
		? passed(
				`a new file refused in each of ${kept.length} kept: ${kept.join(", ")}`,
			)
		: failed(
				`a fenced command made a file in ${open.join(", ")}, which ${MACHINE_KEEPS} keeps`,
			);
}

/** Check (14d): a store's hooks and a folder the machine keeps take no new file. */
export function machineKeptClosed({
	scratch,
	session,
}: PreflightContext): Promise<Verdict> {
	const home = homedir();
	const { gitFolders, folders } = keepsFor({
		home,
		runtimeDir: fenceRuntimeDir(process.env),
	});
	return keptVerdict(gitFolders, folders, async (probe) => {
		const ran = await fenced(`touch '${probe}'`, scratch, session);
		rmSync(probe, { force: true });
		return ran;
	});
}
