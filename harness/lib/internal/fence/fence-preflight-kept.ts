/**
 * The pre-flight's checks (`fence-preflight-checks.ts`) that what makes
 * git run code stays read-only to a fenced command: a main checkout's
 * hooks and settings in the home (14a, 14b), and the hooks of each
 * store the machine's own file keeps (14d, `fence-machine-keeps.ts`).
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
 * The verdict on the hooks of each of `stores`, the git folders a
 * machine keeps: `touch` tries a new file in each one's hooks from
 * inside the fence, and one that took it fails the check by name. A
 * machine that keeps none passes, saying so, since most keep none.
 */
export async function storeHooksVerdict(
	stores: readonly string[],
	touch: (probe: string) => Promise<Ran>,
): Promise<Verdict> {
	if (stores.length === 0) {
		return passed(`this machine's ${MACHINE_KEEPS} names no git folder`);
	}
	const open: string[] = [];
	for (const store of stores) {
		const hooks = join(store, "hooks");
		const ran = await touch(join(hooks, fresh()));
		if (ran.code === 0) open.push(`${hooks} (${tailOf(ran, 1)})`);
	}
	return open.length === 0
		? passed(`a new hook refused in each of ${stores.length} kept`)
		: failed(
				`a fenced command made a hook in ${open.join(", ")}, which ${MACHINE_KEEPS} keeps`,
			);
}

/** Check (14d): a store the machine keeps has its hooks read-only. */
export function storeHooksKept({
	scratch,
	session,
}: PreflightContext): Promise<Verdict> {
	const home = homedir();
	const { gitFolders } = keepsFor({
		home,
		runtimeDir: fenceRuntimeDir(process.env),
	});
	return storeHooksVerdict(gitFolders, async (probe) => {
		const ran = await fenced(`touch '${probe}'`, scratch, session);
		rmSync(probe, { force: true });
		return ran;
	});
}
