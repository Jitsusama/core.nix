/**
 * The room a disk has for the keep of a set-aside folder's git work:
 * there while the disk would be under nine tenths full with what a
 * keep is about to write, the place for keeps made; not there from
 * nine tenths, said with how full it is and would be; counted as
 * `df` counts, leaving out the blocks held back for root; and not
 * there on a disk that can't be asked.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	KEPT_UNDER,
	noRoomAt,
} from "../../../../lib/internal/room/lane-aside-disk.ts";
import { folder, lies, removeAll } from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

describe("the room a disk has for the keep of a folder's git work", () => {
	/** A disk of `blocks` blocks of 4096 bytes, `free` of them free and `mine` of those the account's. */
	const disk =
		(blocks: number, free: number, mine = free) =>
		() => ({ blocks, bfree: free, bavail: mine, bsize: 4096 });

	it("is there while the disk is under nine tenths full, the place for keeps made", () => {
		const place = join(folder(made, "room"), ".pi-work", ".lanes-kept");

		expect(KEPT_UNDER).toBe(0.9);
		expect(noRoomAt(place, 0, disk(1000, 101))).toBeUndefined();
		expect(lies(place)).toBe("there");
	});

	it("is not there from nine tenths full, said with how full it is", () => {
		const root = folder(made, "room");

		expect(noRoomAt(root, 0, disk(1000, 100))).toBe(
			`the disk ${root} lies on is 90% full, and a keep is made only under 90%`,
		);
	});

	it("is not there where what a keep would write takes the disk to nine tenths", () => {
		const root = folder(made, "room");

		expect(noRoomAt(root, 199 * 4096, disk(1000, 300))).toBeUndefined();
		expect(noRoomAt(root, 199 * 4096 + 1, disk(1000, 300))).toBe(
			`the disk ${root} lies on is 70% full, 90% with the ${199 * 4096 + 1} bytes a keep would write, and a keep is made only under 90%`,
		);
	});

	it("counts as full the blocks a disk holds back from the account", () => {
		const root = folder(made, "room");

		expect(noRoomAt(root, 0, disk(1000, 150, 100))).toBeUndefined();
		expect(noRoomAt(root, 0, disk(1000, 150, 90))).toContain("is 90% full");
	});

	it("is not there on a disk that can't be asked, or says it holds nothing", () => {
		const root = folder(made, "room");

		expect(
			noRoomAt(root, 0, () => {
				throw new Error("ENOSYS: not implemented");
			}),
		).toContain("couldn't be asked (ENOSYS");
		expect(noRoomAt(root, 0, disk(0, 0))).toContain("is 100% full");
	});
});
