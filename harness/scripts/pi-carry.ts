/**
 * pi-carry, as a launcher, a room's pi and mycelium start it: this
 * path is the one they name, and pi-carry-run.ts is the program, whose
 * head says how to ask it and what each form answers.
 *
 * It turns node's compile cache on before the program loads, so a
 * start after the first reads the program's modules back as compiled
 * code and takes half the time (lib/internal/carry/compiled-kept.ts
 * says where that is kept, which starts keep none, and why). Only what
 * loads before that is compiled afresh each time, so this file and
 * what it imports stay few and small.
 *
 * Two forms never load the program. One is `packs-tree`, which a carry
 * leaving a cloud room starts for each of its trees, twenty at once,
 * from a session's own node, where the cache saves nothing measured
 * (node 22). It loads the packing of one tree alone
 * (lib/internal/carry/tree-hand.ts), which answers and exits: 0.31 s
 * where the program took 1.13 s to load, a start, on 18 December
 * 2026. The other is `begins` asked as a room's launcher asks it,
 * `--session ID` and nothing more, before every start of a session by
 * its id: pi waits on the answer, which is nothing for a session never
 * carried, so a hand that loads seven files gives it
 * (lib/internal/carry/begins-hand.ts) and exits. A `begins` asked any
 * other way is the program's to answer, as every other form is.
 */

import { enableCompileCache } from "node:module";
import { keepCompiled } from "../lib/internal/carry/compiled-kept.ts";

keepCompiled(process.argv.slice(2), { enable: enableCompileCache });

if (process.argv[2] === "packs-tree") {
	const hand = await import("../lib/internal/carry/tree-hand.ts");
	await hand.packsTreeAsked(process.argv.slice(2));
	// It exits itself; were that ever to change, the program is not
	// loaded behind a hand that answered.
	process.exit(1);
}

if (process.argv[2] === "begins") {
	const hand = await import("../lib/internal/carry/begins-hand.ts");
	hand.beginsAskedAlone(process.argv.slice(3));
}

await import("./pi-carry-run.ts");
