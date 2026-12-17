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
 * It stays a `.ts` file of this name because the programs that start
 * it name it so, some of them outside this repository. Node strips
 * these few lines itself at each start, and nothing else.
 */

import "../lib/internal/stripped-source-start.mjs";

await import("./carry/pi-carry.ts");
