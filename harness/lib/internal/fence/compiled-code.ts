/**
 * The caches of compiled code this machine's pis share, each with the
 * pass that keeps it bounded: the one pi's loader keeps in the
 * temporary folder, on disk (temp-code-aging.ts), and the one node
 * keeps in the login's runtime folder, in memory
 * (compile-cache-sweep.ts). One list, so the session that starts the
 * passes and the program that runs them look at the same folders.
 */

import type { LeastUsedAged } from "../files/least-used.ts";
import { loginNodeCompiled } from "./compile-cache-place.ts";
import {
	runtimeCompiledDue,
	sweepRuntimeCompiled,
} from "./compile-cache-sweep.ts";
import { tempJitiCaches } from "./fence-temp-caches.ts";
import { ageTempCode, tempCodePassDue } from "./temp-code-aging.ts";

/** One cache of compiled code, and the pass over it. */
export interface CompiledCache {
	readonly folder: string;
	/** Whether a pass over it is due at `now`: one read of a small file. */
	readonly due: (now: number) => Promise<boolean>;
	/** Run a pass over it, which says what it took and left. */
	readonly aged: () => Promise<LeastUsedAged>;
}

/** The cache pi's loader keeps at `folder` of a temporary folder. */
export function tempCodeCache(folder: string): CompiledCache {
	return {
		folder,
		due: (now) => tempCodePassDue(folder, now),
		aged: () => ageTempCode(folder),
	};
}

/** The cache node keeps at `folder` of the login's runtime folder. */
export function runtimeCodeCache(folder: string): CompiledCache {
	return {
		folder,
		due: (now) => runtimeCompiledDue(folder, now),
		aged: () => sweepRuntimeCompiled(folder),
	};
}

/**
 * This machine's caches: the loader's in each temporary folder it
 * keeps one in, and node's in the login's runtime folder where one
 * stands there, as on Linux. A `runtime` of null names none, as a test
 * asks.
 */
export function compiledCaches(
	temps: readonly string[] = tempJitiCaches(),
	runtime: string | null = loginNodeCompiled() ?? null,
): CompiledCache[] {
	return [
		...temps.map(tempCodeCache),
		...(runtime === null ? [] : [runtimeCodeCache(runtime)]),
	];
}
