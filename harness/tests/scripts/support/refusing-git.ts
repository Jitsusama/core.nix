/**
 * An origin that refuses connections, as the cases of the gate's
 * scripts meet one: refusing-git.sh put first on a test machine's
 * path as its git, with the settings under which it fails the first
 * reads of origin and is the machine's own git after them.
 */

import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
// Imported only to be named: the stand-in every case here is run under.
import "./refusing-git.sh";
import { program } from "./gate-there.ts";

/** The stand-in, as a machine's path holds it. */
const GIT = readFileSync(join(import.meta.dirname, "refusing-git.sh"), "utf8");
/** This machine's own git, which the stand-in becomes. */
const OWN = execFileSync("bash", ["-c", "command -v git"], {
	encoding: "utf8",
}).trim();

/**
 * Puts the stand-in in `bin`, and answers the settings under which it
 * refuses the first `times` reads of origin of each kind. A script that waits
 * between its tries is told no wait under the same settings.
 */
export function refusing(bin: string, times: number): NodeJS.ProcessEnv {
	program(bin, "git", GIT);
	writeFileSync(join(bin, "refused"), "");
	return {
		FAKE_GIT: OWN,
		FAKE_REFUSED: join(bin, "refused"),
		FAKE_REFUSES: String(times),
		HGATE_PAUSE: "0",
		HEAD_LANDS_PAUSE: "0",
	};
}

/** The reads of origin the stand-in in `bin` refused, by the kind of each. */
export function refused(bin: string): string[] {
	return readFileSync(join(bin, "refused"), "utf8").split("\n").filter(Boolean);
}
