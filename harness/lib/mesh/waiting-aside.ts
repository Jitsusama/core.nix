/**
 * Items a sweep takes out of a hypha's file on its own machine's
 * record alone, kept whole where nothing reads them as waiting.
 *
 * A sweep that hears an item said from another machine removes its
 * copy (waiting.ts). One that only knows its session's carry named
 * the item can't see it stand where it went, so it moves the copy
 * here first and never deletes it. The files lie in a folder of the
 * harness's own state, not beside the folder of what waits: a fence
 * keeps that state read-only, and an item may carry a check the
 * desktop's daemon runs as the person, so a copy a fenced command
 * could alter, delete or lay a link in place of would be a way out
 * of the fence at the moment a hand put it back.
 */

import { randomUUID } from "node:crypto";
import { linkSync, lstatSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../internal/record.ts";
import { questAddress } from "./address.ts";

/** An item set aside, as its hypha's file held it, and why it went. */
export interface Aside<Item> {
	readonly item: Item;
	readonly why: string;
}

/** What names an item's session in the line said of it. */
interface Owned {
	readonly id: string;
	readonly owner?: { readonly session: string; readonly address?: string };
}

/** How many names are tried for a file set aside in one second, before the items stay where they stand. */
const ASIDE_TRIES = 16;

/**
 * Keeps `taken`, items of `quest` a sweep is about to take out of its
 * file, in a file of their own in `into`, named by the hypha's
 * address and the second: each exactly as it stood, under the header
 * `head` a hypha's file bears, with a line for each saying which it
 * is, whose, and why it went. It is written before the hypha's file
 * is, whole under another name and then given its own, and never over
 * a file that stands, so nothing of the person's ends before what
 * holds it does. Thrown where `into` is no folder of its own, as a
 * link in its place, or the file can't be written.
 */
export function setAside<Item extends Owned>(
	into: string,
	quest: string,
	head: Readonly<Record<string, unknown>>,
	taken: readonly Aside<Item>[],
	now: Date,
): void {
	mkdirSync(into, { recursive: true });
	if (!lstatSync(into).isDirectory()) {
		throw new Error(`${into} is no folder of its own`);
	}
	const second = now.toISOString().replace(/[-:]|\.\d+/g, "");
	const text = JSON.stringify(
		{
			...head,
			quest,
			items: taken.map((one) => one.item),
			why: taken.map(
				({ item, why }) =>
					`${quest}:${item.id}, of session ${item.owner?.session ?? "none"} (${item.owner?.address ?? "no address"}): ${why}.`,
			),
		},
		null,
		2,
	);
	const whole = join(into, `.${questAddress(quest)}-${randomUUID()}`);
	writeFileSync(whole, text);
	try {
		for (let nth = 1; ; nth += 1) {
			const name = `${questAddress(quest)}-${second}${nth === 1 ? "" : `-${nth}`}.json`;
			try {
				// A link is refused where the name stands, as a rename is not.
				linkSync(whole, join(into, name));
				return;
			} catch (error) {
				const taken = isRecord(error) && error.code === "EEXIST";
				if (!taken || nth >= ASIDE_TRIES) throw error;
			}
		}
	} finally {
		rmSync(whole, { force: true });
	}
}
