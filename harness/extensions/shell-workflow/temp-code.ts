/**
 * A session starts the pass that keeps the compiled code pis share in
 * the temporary folder bounded (lib/internal/fence/temp-code-aging.ts).
 *
 * Nothing else is sure to run on every machine that grows such a
 * cache: a cloud machine has no timer of the harness's, and a cache
 * there took 4.0 GB in three days. So a session whose run ends where a
 * pass is due starts one, apart from itself, and the pass holds the
 * folder so that one runs on the machine at a time. At a run's end
 * and never at a start, in a process of its own and never on the
 * session's thread, since the pass asks the disk of every file.
 *
 * A session looks at the stamp no more often than every ten minutes,
 * one small read, and having started a pass it starts no other for an
 * hour, so a program that can't run costs a start an hour and no
 * more. What a pass prints, a line for each cache, is kept in this
 * package's state (`temp-code/passes.log`), emptied once it is past
 * 64 KiB.
 */

import { spawn } from "node:child_process";
import {
	closeSync,
	mkdirSync,
	openSync,
	statSync,
	truncateSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { tempJitiCaches } from "../../lib/internal/fence/fence-temp-caches.ts";
import {
	AGE_TEMP_EVERY_MS,
	tempCodePassDue,
} from "../../lib/internal/fence/temp-code-aging.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { CALL_VARIABLE } from "../../lib/internal/shell/reap.ts";

/** How long after a look that started nothing a session looks again. */
export const LOOKS_EVERY_MS = 10 * 60 * 1000;

/** How long the log of what passes printed grows before it is emptied. */
export const PASS_LOG_MOST_BYTES = 64 * 1024;

/** The script that runs a pass, as this package ships it. */
const SCRIPT = fileURLToPath(
	new URL("../../scripts/age-temp-code.ts", import.meta.url),
);

/** Where what the passes this account's sessions started printed is kept. */
function passLog(): string {
	return join(stateDir("temp-code"), "passes.log");
}

/**
 * Start a pass apart from this session, and leave it: `script` run by
 * this very node, what it prints added to `log`, which is emptied
 * first where it is past {@link PASS_LOG_MOST_BYTES}.
 */
export function startPass(
	log: string = passLog(),
	script: string = SCRIPT,
): void {
	mkdirSync(dirname(log), { recursive: true });
	if (
		(statSync(log, { throwIfNoEntry: false })?.size ?? 0) > PASS_LOG_MOST_BYTES
	) {
		truncateSync(log);
	}
	const out = openSync(log, "a");
	try {
		const pass = spawn(
			process.execPath,
			["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", script],
			{ detached: true, stdio: ["ignore", out, out] },
		);
		// A pass that can't start leaves no stamp, and the next look
		// an hour on starts another.
		pass.on("error", () => undefined);
		pass.unref();
	} finally {
		closeSync(out);
	}
}

/** What the start of a pass is made of, so a case can stand in for each. */
export interface AgesTempCode {
	readonly env?: NodeJS.ProcessEnv;
	readonly now?: () => number;
	/** The caches looked at; this machine's unless given. */
	readonly folders?: readonly string[];
	readonly start?: () => void;
}

/**
 * Have this session start a pass over the compiled code pis share as
 * a run of its own ends, where one is due. Never a pi that a
 * session's command started: it ends with its command, and its pass
 * with it.
 */
export function agesTempCode(pi: ExtensionAPI, made: AgesTempCode = {}): void {
	const env = made.env ?? process.env;
	if (env[CALL_VARIABLE]) return;
	const now = made.now ?? Date.now;
	const start = made.start ?? startPass;
	let looksAfter = 0;
	pi.on("agent_end", async () => {
		try {
			const at = now();
			if (at < looksAfter) return;
			// Set before the stamp is read, so runs that end together
			// make one look.
			looksAfter = at + LOOKS_EVERY_MS;
			const due = await Promise.all(
				(made.folders ?? tempJitiCaches()).map((folder) =>
					tempCodePassDue(folder, at),
				),
			);
			if (!due.includes(true)) return;
			looksAfter = at + AGE_TEMP_EVERY_MS;
			start();
		} catch {
			// A pass is never worth a run's end: a later one looks again.
		}
	});
}
