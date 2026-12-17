/**
 * What the machine's drives have written, as a shedding's cap is held
 * against it: every drive that is a device of its own, by the kernel's
 * count of sectors, and nothing where the machine says none.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	drivesNamed,
	drivesWrote,
} from "../../../extensions/spend-workflow/drives.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";

const scratch = scratchFolder("drives-wrote-");
let root: string;

beforeEach(() => {
	root = scratch();
});

/** A drive under `root` that has written `sectors`, a device of its own or not. */
function drive(name: string, sectors: number, own = true): void {
	mkdirSync(join(root, name));
	if (own) mkdirSync(join(root, name, "device"));
	writeFileSync(
		join(root, name, "stat"),
		`   91 0 7300 12 55 3 ${sectors} 40 0 60 52 0 0 0 0 0 0\n`,
	);
}

describe("what the machine's drives have written", () => {
	it("sums the sectors every drive of its own wrote, in bytes", () => {
		drive("nvme0n1", 4000);
		drive("sda", 1000);

		expect(drivesWrote(root)).toBe(5000 * 512);
	});

	it("counts no loop or mapping, whose writes its drive already counts", () => {
		drive("nvme0n1", 4000);
		drive("dm-0", 3900, false);
		drive("loop0", 77, false);

		expect(drivesWrote(root)).toBe(4000 * 512);
	});

	it("counts the drives that say, where one doesn't", () => {
		drive("nvme0n1", 4000);
		mkdirSync(join(root, "sdb", "device"), { recursive: true });

		expect(drivesWrote(root)).toBe(4000 * 512);
	});

	it("names the drives it counts, in order, and no loop or mapping", () => {
		drive("sda", 1000);
		drive("nvme0n1", 4000);
		drive("dm-0", 3900, false);

		expect(drivesNamed(root)).toEqual(["nvme0n1", "sda"]);
		expect(drivesNamed(join(root, "none-such"))).toEqual([]);
	});

	it("is nothing where the machine lists no drive of its own", () => {
		drive("loop0", 77, false);

		expect(drivesWrote(root)).toBeUndefined();
		expect(drivesWrote(join(root, "none-such"))).toBeUndefined();
	});
});
