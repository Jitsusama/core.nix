/**
 * This process's Chrome profile: where it lives, the owner record
 * written into it, and the startup sweep of profiles whose owner
 * has died.
 *
 * Kept apart from the launch because the profile is how one process
 * tells its own Chrome from another's and from an orphan, and that
 * record's shape and liveness rules change on their own.
 */

import * as crypto from "node:crypto";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { removeTree } from "../../../internal/files/remove-tree.ts";
import { processGlobal } from "../../../internal/process/process-global.ts";
import { findProcsByProfile, verifyBrowser } from "../procs.ts";
import { sealedFolder } from "../sealed.ts";
import { killPidGroup, type OwnerRecord, reapOrphans } from "./reaping.ts";

/**
 * Where the profiles lay until 16 December 2026, in the temporary
 * folder, and where they still lie for a pi whose state can't be
 * written. A fenced command reads that folder, so no cookie of the
 * person's is set into a profile there (`../cookies/inject.ts`).
 */
const FORMER_ROOT = path.join(os.tmpdir(), "pi-web-chrome");

/**
 * Parent dir for per-launch Chrome profiles: a folder of the one the
 * fence hides (`../sealed.ts`), since pi sets the person's cookies
 * into the profile at each address, or the former one where that
 * can't be made. Each launch gets its own subdir; a startup sweep
 * removes the ones left behind by a prior run that a SIGKILL or crash
 * could not clean, which is the orphan the clean-exit teardown never
 * reclaims.
 */
export function profileRoot(): string {
	return sealedFolder("chrome") ?? FORMER_ROOT;
}

/**
 * This process's own profile directory, resolved once and shared
 * across extension module instances. The name carries a random
 * generation nonce alongside the pid, so a reused pid can never
 * collide with a previous run's directory and the reaper can treat
 * a live pid as its owner without a fragile start-time probe.
 */
export function ownProfileDir(): string {
	return processGlobal("pi:web-chrome-profile", () =>
		path.join(
			profileRoot(),
			`${process.pid}-${crypto.randomBytes(6).toString("hex")}`,
		),
	);
}

/** The ownership record path inside a profile dir. */
function ownerFile(profileDir: string): string {
	return path.join(profileDir, "owner.json");
}

/** Read a profile's ownership record, or undefined if absent or unreadable. */
function readOwnerRecord(profileDir: string): OwnerRecord | undefined {
	try {
		const raw = fs.readFileSync(ownerFile(profileDir), "utf8");
		const rec = JSON.parse(raw);
		if (typeof rec?.ownerPid === "number") return rec;
	} catch {
		// No record, or malformed; the caller treats this as no record.
	}
	return undefined;
}

/** True when a pid names a live process (EPERM still means it exists). */
export function isPidAlive(pid: number): boolean {
	try {
		process.kill(pid, 0);
		return true;
	} catch (err) {
		return (err as NodeJS.ErrnoException).code === "EPERM";
	}
}

/** Record who owns this profile and which Chrome pid it launched. */
export function writeOwnerRecord(
	profileDir: string,
	browserPid?: number,
): void {
	const record: OwnerRecord = {
		ownerPid: process.pid,
		browserPid,
	};
	try {
		fs.writeFileSync(ownerFile(profileDir), JSON.stringify(record));
	} catch {
		// A missing record only downgrades a future reap to bare-pid
		// liveness, so a write failure is not worth failing the launch.
	}
}

/**
 * Reap Chrome trees and profile dirs left behind by a prior run.
 * A dir is reaped only when its owning process is provably dead, so a
 * live sibling process keeps its browser; the recorded Chrome pid is
 * killed only after an exact re-verify. The former folder is swept
 * too, so a profile an earlier pi left in the temporary folder, the
 * person's cookies in it, goes at the next launch.
 */
export function reapOrphanProfiles(): void {
	for (const root of new Set([profileRoot(), FORMER_ROOT])) {
		reapOrphans({
			root,
			listEntries: () => {
				try {
					return fs.readdirSync(root);
				} catch {
					// No profile root yet; nothing to reap.
					return [];
				}
			},
			readOwner: readOwnerRecord,
			isPidAlive,
			verifyBrowser,
			findProcsByProfile,
			killPid: (pid) => killPidGroup(pid),
			removeDir: (dir) => removeTree(dir),
		});
	}
}
