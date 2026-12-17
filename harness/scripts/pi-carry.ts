/**
 * pi-carry's entry, as a node, a launcher and a room's bar start it:
 *
 *   node scripts/pi-carry.ts <what it is asked>
 *
 * It starts the stripped-source cache before node loads any of the
 * carry's TypeScript, so a start after an install's first reads back
 * what node stripped rather than stripping some five hundred files
 * again (lib/internal/stripped-source.mjs). A session's move starts
 * pi-carry on the machine it lands on before its pi, so each start's
 * six tenths of a second were the move's. Then it runs
 * carry/pi-carry.ts, which says what each command line does.
 *
 * Asked for its help or what its arrival takes, it starts no cache:
 * both say they read none of the person's state, and the cache lies in
 * pi's, so those two are stripped by node as they always were.
 *
 * It stays a `.ts` file of this name because the programs that start
 * it name it so, some of them outside this repository. Node strips
 * these few lines and the help's words itself at each start, and
 * nothing else. On a node whose own compile cache keeps what it
 * strips, the cache stands aside and this changes nothing.
 */

import { asksForHelp } from "../lib/internal/carry/help.ts";

const words = process.argv.slice(2);
if (!asksForHelp(words) && words[0] !== "takes")
	await import("../lib/internal/stripped-source-start.mjs");

await import("./carry/pi-carry.ts");
