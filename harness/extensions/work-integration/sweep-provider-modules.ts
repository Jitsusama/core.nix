/**
 * Loading the modules the sweeper outside the hosts is told give
 * providers (`scripts/pi-sweep.ts`, PI_SWEEP_PROVIDERS), and the
 * providers of hyphae's trees such a module may give beside its own.
 *
 * A module runs with the account's own rights, outside the fence, so
 * one in a work tree or a hypha's scratch, two of the places a
 * sandboxed command writes, is never loaded. Those two are all that is
 * checked, so the setting must name a module no sandboxed command can
 * write.
 *
 * A module's default export gives the working layer's providers, which
 * the tree sweep judges by. Its `hyphaTreeProviders` export, where it
 * has one, gives the providers a hypha cuts and releases its own trees
 * by (`lib/core/tree`): the sweep's pass over the trees of hyphae
 * nobody will come back to asks a tree's release of the provider its
 * record names and of no other, so a provider no module gives keeps
 * its trees standing, each said with why. The harness's own provider
 * of plain git worktrees is always loaded.
 */

import { isAbsolute } from "node:path";
import { pathToFileURL } from "node:url";
import {
	registerBuiltinTreeProviders,
	registerTreeProvider,
	type TreeProvider,
} from "../../lib/core/tree/index.ts";
import { within } from "../../lib/core/work/watched-provider.ts";
import { questWorkspacesRoot } from "../../lib/internal/quest/workspace/workspace-root.ts";
import { within as liesWithin } from "../../lib/internal/sandbox/tree-git.ts";
import { cutTreeDir } from "../../lib/internal/work-records.ts";

/**
 * Two of the folders a fenced session's commands write in, its trees and
 * its scratch; the fence lets them write elsewhere too.
 */
function fencedWrites(): string[] {
	return [cutTreeDir(), questWorkspacesRoot()];
}

/** The module at `path`, loaded within `withinMs`; throws why it isn't. */
export async function moduleAt(
	path: string,
	withinMs: number,
): Promise<Record<string, unknown>> {
	// The unit's working folder is no setting of the machine's.
	if (!isAbsolute(path)) throw new Error("it isn't an absolute path");
	// It runs outside the fence, so a module a sandboxed command could
	// write would let that command out.
	if (fencedWrites().some((folder) => liesWithin(path, folder))) {
		throw new Error(
			"it sits where a sandboxed command can write, and it would run outside the fence",
		);
	}
	return await within(withinMs, import(pathToFileURL(path).href));
}

/** Whether `data` is a provider a hypha cuts and releases trees by. */
function isHyphaTreeProvider(data: unknown): data is TreeProvider {
	if (typeof data !== "object" || data === null) return false;
	const one = data as Partial<TreeProvider>;
	return (
		typeof one.id === "string" &&
		typeof one.priority === "number" &&
		typeof one.appliesTo === "function" &&
		typeof one.create === "function" &&
		typeof one.release === "function"
	);
}

/**
 * Register the harness's own provider of hyphae's trees and those each
 * module in `modules`, colon-separated, gives by `hyphaTreeProviders`,
 * all of a module's or none, telling each module passed over and why.
 * A module with no such export gives none, which is no fault.
 */
export async function loadHyphaTreeProviders(
	modules: string | undefined,
	withinMs: number,
	tell: (line: string) => void,
): Promise<void> {
	registerBuiltinTreeProviders();
	for (const path of (modules ?? "").split(":")) {
		if (path === "") continue;
		try {
			const give = (await moduleAt(path, withinMs)).hyphaTreeProviders;
			if (give === undefined) continue;
			if (typeof give !== "function") {
				throw new Error("its hyphaTreeProviders export gives no providers");
			}
			const given: unknown = await within(withinMs, Promise.resolve(give()));
			if (!Array.isArray(given) || !given.every(isHyphaTreeProvider)) {
				throw new Error(
					"its hyphaTreeProviders export gave something that is no provider of a hypha's trees",
				);
			}
			for (const provider of given) registerTreeProvider(provider);
		} catch (error) {
			const why = error instanceof Error ? error.message : String(error);
			tell(
				`passed over the hypha tree providers of ${path}: ${why}; the trees they cut stay until a run loads them`,
			);
		}
	}
}
