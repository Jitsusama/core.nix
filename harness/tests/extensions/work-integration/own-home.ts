/**
 * A home of a test's own, so the repositories pi's git accepts, and so
 * the checkouts the work tool cuts a tree from, are the test's and
 * none of the machine's running it.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { ownConfigPath } from "../../../lib/internal/workplace/own-config.ts";

/** A home in place of the machine's, and the way back to the machine's. */
export interface OwnHome {
	/** The home folder, whose `src` the sandbox keeps read-only. */
	home: string;
	/** Put the machine's own home back. */
	restore: () => void;
}

/**
 * Stand a home up under `under` and make it this process's: its
 * config lays the machine out as no cloud machine, with a room of its
 * own beside it that holds nothing.
 */
export function ownHome(under: string): OwnHome {
	const home = join(under, "home");
	const config = ownConfigPath(home);
	mkdirSync(dirname(config), { recursive: true });
	const room = { root: join(under, "atoll"), store: "reef.git" };
	writeFileSync(
		config,
		JSON.stringify({ version: 1, sections: { workplace: { room } } }),
	);
	const saved = process.env.HOME;
	process.env.HOME = home;
	return {
		home,
		restore: () => {
			if (saved === undefined) delete process.env.HOME;
			else process.env.HOME = saved;
		},
	};
}

/** Where a checkout named `name` is kept under `home`, read-only to the sandbox. */
export function keptUnder(home: string, name: string): string {
	const src = join(home, "src");
	mkdirSync(src, { recursive: true });
	return join(src, name);
}
