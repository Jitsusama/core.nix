/**
 * Steer inboxes read only where one may hold a steer: a look over
 * inboxes that stand as they stood reads nothing, and a steer that
 * comes after such a look is found by the next.
 */

import {
	mkdirSync,
	mkdtempSync,
	renameSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { readdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { wakeSteered } from "../../../lib/mesh/parked.ts";
import {
	hiddenSaid,
	LOOKS_VOUCHED,
	quietInboxes,
} from "../../../lib/mesh/quiet-inboxes.ts";
import { inboxOf, waitingSteers } from "../../../lib/mesh/steer.ts";
import { parked } from "./support/parked.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quiet-inboxes-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** Sets a folder's time ten seconds back, as one nothing wrote to lately has. */
function settle(folder: string): void {
	const then = new Date(Date.now() - 10_000);
	utimesSync(folder, then, then);
}

/** Writes a steer into an address's inbox as a writer does: renamed in. */
function steer(address: string, body: object): void {
	const inbox = inboxOf(root, address);
	mkdirSync(inbox, { recursive: true });
	writeFileSync(join(inbox, "1-a.json.tmp"), JSON.stringify(body));
	renameSync(join(inbox, "1-a.json.tmp"), join(inbox, "1-a.json"));
}

/**
 * The inboxes under the root, counting each listing, read and ask of a
 * marker; `listed` runs as each listing ends, and `now` is its clock.
 */
function counted(listed: () => void = () => undefined, now?: () => number) {
	const count = { listings: 0, reads: 0, parkedAsks: 0 };
	const inboxes = quietInboxes(root, {
		list: async (inbox) => {
			count.listings += 1;
			const names = await readdir(inbox).catch(() => undefined);
			listed();
			return names;
		},
		...(now ? { now } : {}),
		read: (inbox) => {
			count.reads += 1;
			return waitingSteers(inbox);
		},
	});
	const look = () => {
		const asked: string[] = [];
		return wakeSteered(
			[parked],
			root,
			() => {
				count.parkedAsks += 1;
				return true;
			},
			(session) => asked.push(session),
			inboxes,
		);
	};
	return { count, look };
}

describe("a look at the steer inboxes of parked peers", () => {
	it("reads nothing where no inbox was made and the root stands as it stood", async () => {
		settle(root);
		const { count, look } = counted();
		expect(await look(), "the first look").toEqual([]);
		const first = { ...count };

		expect(await look(), "the second look").toEqual([]);
		expect(await look(), "the third look").toEqual([]);

		expect(first.parkedAsks, "the first look asks of its marker").toBe(1);
		expect(count, "the looks after it").toEqual(first);
	});

	it("reads nothing where each inbox stands empty as it stood", async () => {
		for (const address of parked.addresses) {
			mkdirSync(inboxOf(root, address));
			settle(inboxOf(root, address));
		}
		settle(root);
		const { count, look } = counted();
		await look();
		const first = { ...count };

		expect(await look(), "the second look").toEqual([]);

		expect(first.listings, "the first look lists each").toBe(2);
		expect(count, "the second look").toEqual(first);
	});

	it("finds at the next look a steer that came to an inbox never made before", async () => {
		settle(root);
		const { look } = counted();
		await look();
		await look();

		steer("8859FF67", { act: "close" });

		expect(await look()).toEqual(["s-parked"]);
	});

	it("finds at the next look a steer that came to an inbox that stood empty", async () => {
		for (const address of parked.addresses) {
			mkdirSync(inboxOf(root, address));
			settle(inboxOf(root, address));
		}
		settle(root);
		const { look } = counted();
		await look();
		await look();

		steer("85PKB2", { act: "close" });

		expect(await look()).toEqual(["s-parked"]);
	});

	it("finds a steer whose folder has settled again by the next look", async () => {
		for (const address of parked.addresses) {
			mkdirSync(inboxOf(root, address));
			settle(inboxOf(root, address));
		}
		settle(root);
		const { look } = counted();
		await look();
		await look();

		steer("85PKB2", { act: "close" });
		// A minute on its folder is a second old again: only its stamp,
		// other than the one remembered, says a name came.
		settle(inboxOf(root, "85PKB2"));

		expect(await look()).toEqual(["s-parked"]);
	});

	it("lists again an inbox whose folder changed within the second before the look", async () => {
		// Its time is this second's, and a coarse clock could give a
		// later change the same: it vouches for nothing.
		mkdirSync(inboxOf(root, "85PKB2"));
		const { count, look } = counted();
		await look();
		const first = count.listings;

		await look();

		expect(first, "the first look lists it").toBe(1);
		expect(count.listings, "and so does the second").toBe(2);
	});

	it("judges a folder by the time it was seen at, not by when its listing ended", async () => {
		// The folder is this second's as it is seen; its listing is slow,
		// and five seconds have passed by the time it ends.
		mkdirSync(inboxOf(root, "85PKB2"));
		let time = Date.now();
		const { count, look } = counted(
			() => {
				time += 5000;
			},
			() => time,
		);
		await look();

		await look();

		expect(count.listings, "listed at both looks").toBe(2);
	});

	it("lists an inbox again after thirty looks, though its folder stands as it stood", async () => {
		for (const address of parked.addresses) {
			mkdirSync(inboxOf(root, address));
			settle(inboxOf(root, address));
		}
		settle(root);
		const { count, look } = counted();
		for (let looks = 0; looks < LOOKS_VOUCHED; looks += 1) await look();
		const vouched = count.listings;

		await look();

		expect(vouched, "one listing each answers for thirty looks").toBe(2);
		expect(count.listings, "then each is listed again").toBe(4);
	});

	it("reads an inbox that holds a steer at each look, since what wakes goes by more than the folder", async () => {
		// A stop wakes nobody, and stays where it is.
		steer("85PKB2", { act: "stop" });
		settle(inboxOf(root, "85PKB2"));
		settle(root);
		const { count, look } = counted();

		expect(await look()).toEqual([]);
		expect(await look()).toEqual([]);

		expect(count.reads, "read at both looks").toBe(2);
	});

	it("says so once where a spent listing finds a steer its folder's time had hidden", async () => {
		const inbox = inboxOf(root, "85PKB2");
		mkdirSync(inbox);
		settle(inbox);
		settle(root);
		// A disk that does not move a folder's time with a name: the
		// folder stands as it stood, and its listing names a steer.
		let names: string[] = [];
		const said: string[] = [];
		const inboxes = quietInboxes(root, {
			list: async () => names,
			read: async () => [],
			say: (line) => said.push(line),
		});
		const look = () =>
			wakeSteered(
				[parked],
				root,
				() => true,
				() => undefined,
				inboxes,
			);
		await look();
		names = ["1-a.json"];
		for (let looks = 1; looks < LOOKS_VOUCHED; looks += 1) await look();
		const before = [...said];

		await look();
		await look();

		expect(before, "nothing is said while the listing answers").toEqual([]);
		expect(said, "said at the find, and not again").toEqual([
			hiddenSaid(inbox, undefined),
		]);
		expect(said[0]).toContain(`steer inbox ${inbox} held a steer`);
	});

	it("says nothing of a steer whose folder's time showed it", async () => {
		for (const address of parked.addresses) {
			mkdirSync(inboxOf(root, address));
			settle(inboxOf(root, address));
		}
		settle(root);
		const said: string[] = [];
		const inboxes = quietInboxes(root, { say: (line) => said.push(line) });
		const look = () =>
			wakeSteered(
				[parked],
				root,
				() => true,
				() => undefined,
				inboxes,
			);
		for (let looks = 0; looks < LOOKS_VOUCHED; looks += 1) await look();

		steer("85PKB2", { act: "close" });

		expect(await look()).toEqual(["s-parked"]);
		expect(said).toEqual([]);
	});

	it("finds a steer in an inbox made again after it was taken away", async () => {
		mkdirSync(inboxOf(root, "85PKB2"));
		settle(inboxOf(root, "85PKB2"));
		settle(root);
		const { look } = counted();
		await look();
		rmSync(inboxOf(root, "85PKB2"), { recursive: true });
		settle(root);
		await look();

		steer("85PKB2", { act: "close" });

		expect(await look()).toEqual(["s-parked"]);
	});
});
