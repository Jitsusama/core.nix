/**
 * Say the review rounds this machine holds on one change, for a
 * session on another machine, as the act a machine declares runs it:
 * the ledgers that answer, whole as they are kept, as one JSON list
 * on stdout, or nothing where this machine holds none.
 *
 * A council counts wherever in the realm it ran, and each machine
 * keeps its rounds in its own ledger. So a machine whose ledger holds
 * no council for a change asks its node for the act `council-rounds`
 * on each machine that may (lib/core/review/ask/rounds-there.ts says
 * the whole road). That machine's configuration declares the act as
 * the words of one command, to which its node adds the one address
 * asked, the change's own page, with its head commit under it where
 * the asker knows it:
 *
 *     node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *         <install>/scripts/pi-rounds-here.ts [--of REPOSITORY]... \
 *         PAGE[/commits/COMMIT]
 *
 * One ledger folder may serve more than one realm of a machine, and a
 * node takes a word by its host alone. So the act's own words may name
 * the repositories it answers for: with `--of REPOSITORY`, once or
 * more, only a ledger of one of them is handed back, whatever the
 * word names. Each is a repository's key as a ledger spells it
 * (`github:example/tools`), whole and in its exact case, or a start of
 * one where it ends in `/` or `:` (`github:example/`). With none, any
 * ledger that answers the word is handed back.
 *
 * It reads the ledger folder of the account it runs as and nothing
 * else, writes no file and reaches no network, so its act is one that
 * only reads. What it prints is council ids, commit ids, reviewers'
 * names and findings: no word the person typed, and no secret.
 *
 * It ends 0 with the ledgers or with nothing; 3 where its word is no
 * https address; and 1 where it could not run. Each but 0 says why in
 * one line on stderr.
 */

import { join } from "node:path";
import {
	answered,
	heldHere,
	programAsked,
} from "../lib/core/review/ask/rounds-there.ts";
import { stateDir } from "../lib/internal/paths.ts";

/** How it ends where its word is no address it reads. */
const ENDS_MISASKED = 3;

/** How it ends where it could not run. */
const ENDS_FAILED = 1;

/** Say why on stderr, in one line, and end with `code`. */
function ends(code: number, why: string): never {
	process.stderr.write(`pi-rounds-here: ${why.replace(/\s+/g, " ")}\n`);
	process.exit(code);
}

const asked = programAsked(process.argv.slice(2));
if (asked === undefined) {
	ends(
		ENDS_MISASKED,
		"its one word is a change's page, an https address, after any --of REPOSITORY words",
	);
}

try {
	// The ledger folder as the review tools name it (`runDir` in the
	// review extension's engine.ts), said again here so the program
	// loads none of the extension.
	const held = await heldHere(
		join(stateDir("review"), "runs"),
		asked.page,
		asked.of,
	);
	process.stdout.write(answered(held), () => process.exit(0));
} catch (error) {
	ends(ENDS_FAILED, error instanceof Error ? error.message : String(error));
}
