/**
 * A pi that keeps what its sessions were asked while it starts
 * again, for the cases of a kept ask and of the word a review went
 * on: each case's home is a folder of its own on a machine that
 * keeps asks (Linux), and the pi in it can start again, holding
 * nothing its process held. The worker socket of the machine the
 * suite runs on is emptied, so no case reaches that machine's node; a
 * case that names one names a path nothing listens at.
 */

import {
	mkdtempSync,
	readdirSync,
	readFileSync,
	realpathSync,
	rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, vi } from "vitest";
import { stateDir } from "../../../lib/internal/paths.ts";
import { type session, WINDOW } from "./asked-review.ts";

/** Asks are kept on Linux alone: a Mac's fence is another. */
export const KEEPS = process.platform === "linux";

let home = "";
let folder = "";

/** Where the pi of the case that runs keeps what its sessions were asked. */
export const keptFolder = () => folder;

/** Give each case of the file that calls this a home that keeps asks. */
export function keepsAsks(): void {
	beforeEach(() => {
		home = realpathSync(mkdtempSync(join(tmpdir(), "kept-asks-")));
		vi.stubEnv("HOME", home);
		vi.stubEnv("XDG_STATE_HOME", join(home, ".local", "state"));
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "");
		folder = join(stateDir("review"), "asked");
	});
	afterEach(() => rmSync(home, { recursive: true, force: true }));
}

export type Stub = ReturnType<typeof session>["stub"];

/** pi starts, or the session becomes another, for `reason`. */
export const begins = (stub: Stub, reason = "startup", ctx: object = WINDOW) =>
	stub.lifecycle.get("session_start")?.({ type: "session_start", reason }, ctx);

/** The process ends: what it held of any session is gone. */
export const ends = () => {
	for (const kept of ["pi:review-shown-and-typed", "pi:review-asked:2"]) {
		delete (globalThis as Record<symbol, unknown>)[Symbol.for(kept)];
	}
};

/** pi starts again: the process holds nothing, and the session begins. */
export const startsAgain = async (stub: Stub, ctx: object = WINDOW) => {
	ends();
	await begins(stub, "startup", ctx);
};

/** Where the one record the folder holds lies, if it holds one. */
export const recordAt = () => {
	const [name] = readdirSync(folder).filter((file) => file.endsWith(".json"));
	return name === undefined ? undefined : join(folder, name);
};

/** The one record the folder holds, as it lies. */
export const record = () => {
	const at = recordAt();
	return at === undefined ? undefined : readFileSync(at, "utf8");
};
