/**
 * Give every ended hypha this machine keeps its new long id, `HYPH-`
 * where it was `QEST-`, with its day and tag kept, once.
 *
 * Joel, 16 December 2026: "we will want to re-id our quests into the
 * new vernacular, same with associated documents as part of this".
 * A record's folder takes the new id as its name, and every file of
 * the record that reads as text says it: the README, each document,
 * the Journey and the attachments. A hypha's tag, the name a session
 * types, is as it was, and the tool finds a record by its old long id
 * through that tag.
 *
 * Only an ended hypha moves, and each machine moves its own copy. The
 * node shares a record between machines by its id, so a folder renamed
 * under a live share reads there as every file deleted, on every
 * machine sharing it; an ended record is shared no longer. So a record
 * the node still shares is left, as is one a session is still on, one
 * still growing, and one that a record left behind names in its front
 * matter. A scratch folder an ended record still keeps is renamed
 * after it. The share carrying a rename of a growing hypha is the
 * node's to build (G2E0EI, 16 December 2026).
 *
 * Run it bare for what it would do. It writes only where it is told
 * two things nothing on a machine can read for it: that this machine's
 * node reads a hypha's id under `HYPH-` (`--node-takes-hyph`; a node
 * that doesn't passes a renamed record over), and where the node keeps
 * its shares (`--shared DIR`, once a realm, the `shared` folder of the
 * realm's mycelium state folder), or that it runs no node
 * (`--no-node`). Keep the printout: it is the record of what moved.
 *
 *   node scripts/hypha-re-id.ts [--shared DIR]... [--no-node]
 *     [--write --node-takes-hyph]
 */

import { join } from "node:path";
import { everyRealmsDir } from "../lib/internal/paths.ts";
import { formatPass, reIdPass } from "../lib/internal/quest/re-id/pass.ts";
import { questsSessionsAreOn } from "../lib/internal/quest/sessions/loaded.ts";
import {
	cacheWorkspacesRoot,
	questWorkspacesRoot,
} from "../lib/internal/quest/workspace/workspace-root.ts";

const USAGE =
	"Usage: node scripts/hypha-re-id.ts [--shared DIR]... [--no-node] [--write --node-takes-hyph]";

/** What the command line asked, or why it can't be done as asked. */
export interface Asked {
	readonly write: boolean;
	readonly shared: readonly string[];
	readonly refused?: string;
}

/** Read the command line's words. */
export function asked(args: readonly string[]): Asked {
	const shared: string[] = [];
	const flags = new Set<string>();
	for (let at = 0; at < args.length; at += 1) {
		const word = args[at] ?? "";
		const folder = args[at + 1];
		if (word === "--shared" && folder !== undefined) {
			shared.push(folder);
			at += 1;
		} else if (["--write", "--node-takes-hyph", "--no-node"].includes(word))
			flags.add(word);
		else return { write: false, shared, refused: USAGE };
	}
	const write = flags.has("--write");
	if (flags.has("--no-node") && shared.length > 0)
		return { write, shared, refused: USAGE };
	if (write && !flags.has("--node-takes-hyph"))
		return {
			write,
			shared,
			refused:
				"Nothing is renamed: say --node-takes-hyph once this machine's node reads a hypha's id under HYPH, since a node that doesn't passes a renamed record over.",
		};
	if (write && shared.length === 0 && !flags.has("--no-node"))
		return {
			write,
			shared,
			refused:
				"Nothing is renamed: name the folder the node keeps its shares in with --shared, once a realm, or say --no-node on a machine that runs none.",
		};
	return { write, shared };
}

async function main(): Promise<void> {
	const said = asked(process.argv.slice(2));
	if (said.refused !== undefined) {
		console.error(said.refused);
		process.exit(2);
	}
	const registries = everyRealmsDir("state", "quest-workflow").map((dir) =>
		join(dir, "sessions"),
	);
	const sessionsOn = await questsSessionsAreOn(registries);
	// A scratch folder an ended record still keeps is renamed after it.
	const beside = [...new Set([questWorkspacesRoot(), cacheWorkspacesRoot()])];
	for (const dir of everyRealmsDir("data", "quest-workflow")) {
		const root = join(dir, "quests");
		const pass = reIdPass({ root, sessionsOn, beside, ...said });
		process.stdout.write(formatPass(root, pass));
	}
	if (!said.write) console.log("Nothing was renamed; --write does it.");
}

if (import.meta.main) {
	await main();
}
