/**
 * What a conversation kept on disk goes with it when its host closes
 * it for good.
 *
 * A plain pi removes its session's stored results and page bundles as
 * it quits. A hosted conversation's quit removes nothing, since a host
 * stop quits every conversation it will resume, so until 16 December
 * one closed for good left both folders standing until some session's
 * start on the machine reaped them (`ownership.ts`), and where no
 * roster could be read, for good. The host knows the one moment that
 * tells a close from a stop: a close asked of it has committed and
 * its hold is dropped. It asks this then, in two steps.
 *
 * First the folder is moved aside, into a folder of the root's own
 * ({@link CLOSED}), under a name no conversation's folder takes. A
 * rename is whole or not at all and takes no time to speak of, so
 * the host does it before it answers the close: a conversation opened
 * again under the same id finds no folder and makes its own, and
 * nothing is ever removed from under one. It moves only where every
 * roster on the machine reads and none holds the conversation, as the
 * reaping of a dead owner asks: a second process that holds the id
 * keeps it.
 *
 * Then what was moved aside is removed, off the thread a host's
 * conversations share, and nothing waits on that: a removal the
 * process's end cuts short leaves its folder in {@link CLOSED}, where
 * the next close, or the next session's start, takes it. Nothing in
 * there is any conversation's any more, so all of it goes.
 *
 * The folder is named by the conversation's id alone, as its makers
 * name it (`../../result/location.ts`, `../../web/envelope/sink.ts`),
 * so nothing here reads an ownership record: the host that held the
 * conversation is the one saying it is over. What that costs is the
 * cost of a plain pi's quit: a conversation taken up again from its
 * log names handles and paths that went, and the tool is run again.
 */

import { randomBytes } from "node:crypto";
import { lstat, mkdir, readdir, rename } from "node:fs/promises";
import { join } from "node:path";
import {
	removalReason,
	removeTreeOff,
} from "../../../internal/files/remove-tree.ts";

/**
 * The folder, in a root, that closed conversations' folders are moved
 * into to be removed. Named with a dot, which no reader of the root
 * takes for a session's: it holds no ownership record, no stored
 * result and no capture of its own.
 */
export const CLOSED = ".closed";

/** A folder that stands all the same, and why. */
export interface LeftStanding {
	readonly dir: string;
	readonly why: string;
}

/** What a close for good moved aside, and what it left. */
export interface ArtifactsAside {
	/** Each folder moved, by where it now lies. */
	readonly aside: readonly string[];
	readonly left: readonly LeftStanding[];
}

/** What a removal of everything moved aside took, and what it left. */
export interface ClosedTaken {
	/** Each folder removed, by where it lay. */
	readonly took: readonly string[];
	readonly left: readonly LeftStanding[];
}

/** Whether a conversation is held on this machine, as the rosters read. */
export type HeldRead = "held" | "unheld" | "unknown";

/** What a thrown thing says. */
function messageOf(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/** Whether a thrown thing says nothing stands at the path asked for. */
function nothingThere(error: unknown): boolean {
	return error instanceof Error && "code" in error && error.code === "ENOENT";
}

/**
 * Move the folder named for `sessionId` out of each of `roots`, into
 * that root's {@link CLOSED}, where `held` reads the conversation as
 * held by nothing. A root with no such folder is passed over, and
 * nothing is made there. One that is a link, or no folder, is left
 * and said: nothing a conversation wrote stands so. Where the
 * conversation reads as held, or the reading isn't whole, every
 * folder is left and said. Rejects only for an id that names no
 * single folder, before anything is touched.
 */
export async function setAsideArtifactsOf(
	sessionId: string,
	roots: readonly string[],
	held: (sessionId: string) => Promise<HeldRead>,
): Promise<ArtifactsAside> {
	const name = encodeURIComponent(sessionId);
	if (name === "" || name === "." || name === "..")
		throw new Error(`${JSON.stringify(sessionId)} is no conversation's id`);
	const aside: string[] = [];
	const left: LeftStanding[] = [];
	const standing: string[] = [];
	for (const root of roots) {
		const dir = join(root, name);
		try {
			if ((await lstat(dir)).isDirectory()) standing.push(root);
			else left.push({ dir, why: "it is no folder of its own" });
		} catch (error) {
			// Nothing there: the conversation kept none in this root.
			if (!nothingThere(error)) left.push({ dir, why: messageOf(error) });
		}
	}
	if (standing.length === 0) return { aside, left };
	let read: HeldRead;
	try {
		read = await held(sessionId);
	} catch {
		// A reading that failed proves no close.
		read = "unknown";
	}
	if (read !== "unheld") {
		const why =
			read === "held"
				? "a hold on this machine still has the conversation"
				: "which holds have the conversation couldn't be read whole";
		for (const root of standing) left.push({ dir: join(root, name), why });
		return { aside, left };
	}
	for (const root of standing) {
		const dir = join(root, name);
		// A comma is escaped in every id's name, so this one is no id's,
		// and its last part keeps two closes of one id apart.
		const to = join(root, CLOSED, `${name},${randomBytes(4).toString("hex")}`);
		try {
			await mkdir(join(root, CLOSED), { mode: 0o700 });
		} catch (error) {
			if (
				!(error instanceof Error && "code" in error && error.code === "EEXIST")
			) {
				left.push({ dir, why: messageOf(error) });
				continue;
			}
		}
		try {
			// Through no link: a rename into a link would move the folder
			// to wherever it leads.
			if (!(await lstat(join(root, CLOSED))).isDirectory())
				throw new Error(`${join(root, CLOSED)} is no folder of its own`);
			await rename(dir, to);
			aside.push(to);
		} catch (error) {
			left.push({ dir, why: messageOf(error) });
		}
	}
	return { aside, left };
}

/**
 * Remove everything in each root's {@link CLOSED}, off the thread a
 * host's conversations share: what a close just moved there, and what
 * an earlier removal left when its process ended. A root with no such
 * folder, or one that is a link, is passed over. Never rejects: one
 * that won't go is said in `left`, in pi's words and none of rm's,
 * which name what a page or a tool chose to call its files.
 */
export async function takeClosedArtifacts(
	roots: readonly string[],
): Promise<ClosedTaken> {
	const took: string[] = [];
	const left: LeftStanding[] = [];
	for (const root of roots) {
		const closed = join(root, CLOSED);
		let names: string[];
		try {
			if (!(await lstat(closed)).isDirectory()) continue;
			names = await readdir(closed);
		} catch {
			// No close ever moved a folder here.
			continue;
		}
		for (const name of names) {
			const dir = join(closed, name);
			try {
				await removeTreeOff(dir);
				took.push(dir);
			} catch (error) {
				left.push({ dir, why: removalReason(error) ?? "it wouldn't go" });
			}
		}
	}
	return { took, left };
}
