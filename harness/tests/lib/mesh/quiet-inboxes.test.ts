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
import { quietInboxes } from "../../../lib/mesh/quiet-inboxes.ts";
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

/** The inboxes under the root, counting each listing, read and ask of a marker. */
function counted() {
	const count = { listings: 0, reads: 0, parkedAsks: 0 };
	const inboxes = quietInboxes(root, {
		list: (inbox) => {
			count.listings += 1;
			return readdir(inbox).catch(() => undefined);
		},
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

	it("finds a steer that came within the same second as the look before it", async () => {
		// Neither folder is settled: its time is this second's, so it
		// vouches for nothing and each look reads.
		mkdirSync(inboxOf(root, "85PKB2"));
		const { count, look } = counted();
		await look();
		const first = count.listings;

		steer("85PKB2", { act: "close" });
		// As a clock too coarse to tell the two changes apart would leave it.
		expect(await look()).toEqual(["s-parked"]);
		expect(first, "the unsettled inbox was listed").toBe(1);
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
