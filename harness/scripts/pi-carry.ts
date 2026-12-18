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
 */

import { enableCompileCache } from "node:module";
import { keepCompiled } from "../lib/internal/carry/compiled-kept.ts";

keepCompiled(process.argv.slice(2), { enable: enableCompileCache });

await import("./pi-carry-run.ts");
