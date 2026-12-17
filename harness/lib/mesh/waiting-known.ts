/**
 * Every item a waiting folder keeps, or nothing known.
 *
 * A session saying which of its own to-dos it still holds
 * (presence-to-dos.ts) must tell a folder it could not read apart
 * from one that holds none: a key left out of its list reads as a
 * to-do settled. So this reads every quest's file (waiting.ts) whole
 * or answers nothing at all.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../internal/record.ts";
import { itemsOf, type WaitingItem } from "./waiting.ts";

/**
 * Every item `folder` keeps, whichever quest's file holds it, or
 * nothing known where the folder or one of its files can't be read
 * or parsed. Only no folder, or a file gone since it was listed, as
 * one left with no items goes, means nothing waits there. Those
 * beginning with a dot are a writer's own, and passed over.
 */
export function everyItemKnown(folder: string): WaitingItem[] | undefined {
	const gone = (error: unknown) => isRecord(error) && error.code === "ENOENT";
	try {
		return readdirSync(folder)
			.filter((name) => name.endsWith(".json") && !name.startsWith("."))
			.flatMap((name) => {
				try {
					return itemsOf(readFileSync(join(folder, name), "utf8"));
				} catch (error) {
					if (gone(error)) return [];
					throw error;
				}
			});
	} catch (error) {
		return gone(error) ? [] : undefined;
	}
}
