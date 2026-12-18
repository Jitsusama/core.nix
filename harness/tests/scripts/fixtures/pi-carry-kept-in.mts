/**
 * pi-carry started as its own first lines start it (scripts/pi-carry.ts),
 * but for where its compiled code is kept: the folder its environment
 * names in `PI_CARRY_TEST_KEPT`, in place of the login's runtime
 * folder, which a test can't have as its own. So a test starts the
 * program with node's compile cache on, which the script as it stands
 * turns on nowhere a suite runs.
 */

import { enableCompileCache } from "node:module";
import { keepCompiled } from "../../../lib/internal/carry/compiled-kept.ts";

keepCompiled(process.argv.slice(2), {
	enable: enableCompileCache,
	folder: (env) => env.PI_CARRY_TEST_KEPT,
});

await import("../../../scripts/pi-carry-run.ts");
