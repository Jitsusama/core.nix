/**
 * The layout a machine reads for its cloud machines: what its home
 * folder's own config tells, else the one the package held before a
 * config could, read once for each home folder, with the package's own
 * folders under the root.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
	roomAccepted,
	roomBefore,
	roomCheckouts,
	roomLayout,
	roomMark,
	roomReading,
	roomStore,
	roomTrees,
	roomWork,
} from "../../../../lib/internal/room/layout.ts";
import {
	holdRoomLayoutForTests,
	releaseRoomLayoutForTests,
	roomLayoutHeld,
} from "../../../../lib/internal/room/layout-held.ts";
import { ROOM_BEFORE } from "../../../../lib/internal/room/layout-told-before.ts";
import { ownConfigPath } from "../../../../lib/internal/workplace/own-config.ts";

describe("the layout a machine reads for its cloud machines", () => {
	let scratch: string;

	// These cases are about the layout held before itself, so what the
	// suite's setup holds in its place is let go of for them.
	const suites = roomLayoutHeld();

	beforeAll(() => {
		scratch = mkdtempSync(join(tmpdir(), "room-layout-"));
		releaseRoomLayoutForTests();
	});

	afterAll(() => {
		rmSync(scratch, { recursive: true, force: true });
		if (suites !== undefined) holdRoomLayoutForTests(suites.layout);
	});

	/** A home folder named `name` whose own config holds `text`, when given. */
	const homeWith = (name: string, text?: string): string => {
		const home = join(scratch, name);
		mkdirSync(home);
		if (text !== undefined) {
			const config = ownConfigPath(home);
			mkdirSync(dirname(config), { recursive: true });
			writeFileSync(config, text);
		}
		return home;
	};

	/** A config's text whose `workplace` section tells `room`. */
	const telling = (room: unknown): string =>
		JSON.stringify({ version: 1, sections: { workplace: { room } } });

	it("is what the home folder's own config tells", () => {
		const home = homeWith(
			"told",
			telling({ root: "/atoll", store: "reef.git", repositories: ["holm"] }),
		);
		expect(roomLayout(home)).toEqual({
			root: "/atoll",
			store: "reef.git",
			repositories: [["holm"]],
		});
	});

	it("is the one held before a config could tell where the config tells none", () => {
		expect(roomLayout(homeWith("silent")), "no config").toBe(ROOM_BEFORE);
		expect(
			roomLayout(
				homeWith("other", JSON.stringify({ version: 1, sections: {} })),
			),
			"a config of other things",
		).toBe(ROOM_BEFORE);
	});

	// What a machine did before a config could tell: a machine laid out
	// as the package held is still read as a cloud one, and the reading
	// keeps how the config failed, for what reports the key.
	it("is the one held before where what the config tells can't be read, and says how", () => {
		expect(
			roomReading(homeWith("out-of-shape", telling({ root: "atoll" }))),
			"out of shape",
		).toEqual({ layout: ROOM_BEFORE, unread: "shape" });
		expect(roomReading(homeWith("not-json", "{")), "not JSON").toEqual({
			layout: ROOM_BEFORE,
			unread: "config",
		});
	});

	// The suite's setup holds a layout of its own, so a case that says
	// no layout is the same on a machine whose config tells one, and on
	// a cloud machine, whichever home folder it asks of.
	it("is the layout a suite holds: for its own home folder whatever its config tells, and for any whose config tells none", () => {
		const own = homeWith(
			"held",
			telling({ root: "/strait", store: "reef.git" }),
		);
		const suite = { root: "/holm", store: "reef.git", repositories: [] };
		const home = process.env.HOME;
		process.env.HOME = own;
		try {
			holdRoomLayoutForTests(suite);
			expect(roomReading(own), "the suite's own").toEqual({ layout: suite });
			expect(roomLayout(homeWith("held-silent")), "one told none").toBe(suite);
			expect(
				roomLayout(
					homeWith(
						"held-telling",
						telling({ root: "/atoll", store: "reef.git" }),
					),
				).root,
				"one that tells its own",
			).toBe("/atoll");
			expect(roomBefore()).toBe(suite);
		} finally {
			process.env.HOME = home;
			releaseRoomLayoutForTests();
		}
		expect(roomLayout(own).root, "held no longer").toBe("/strait");
		expect(roomBefore()).toBe(ROOM_BEFORE);
	});

	it("says nothing went unread where the config tells one, or tells none", () => {
		expect(
			roomReading(
				homeWith("read", telling({ root: "/holm", store: "reef.git" })),
			).unread,
		).toBeUndefined();
		expect(roomReading(homeWith("quiet")).unread).toBeUndefined();
	});

	it("is read once for a home folder, whatever its config says after", () => {
		const home = homeWith(
			"once",
			telling({ root: "/atoll", store: "reef.git" }),
		);
		const first = roomLayout(home);
		writeFileSync(
			ownConfigPath(home),
			telling({ root: "/strait", store: "reef.git" }),
		);
		expect(roomLayout(home)).toBe(first);
		expect(first.root).toBe("/atoll");
	});

	it("lays the package's own folders under the root, and the store beside them", () => {
		const layout = {
			root: "/atoll",
			store: "reef.git",
			repositories: [["home", "basin", "git"]],
		};
		expect({
			checkouts: roomCheckouts(layout),
			trees: roomTrees(layout),
			store: roomStore(layout),
			mark: roomMark(layout),
			work: roomWork(layout),
			accepted: roomAccepted(layout),
		}).toEqual({
			checkouts: "/atoll/src",
			trees: "/atoll/trees",
			store: "/atoll/reef.git",
			mark: "/atoll/reef.git/objects",
			work: "/atoll/trees/.pi-work",
			accepted: [["src"], ["trees"], ["home", "basin", "git"]],
		});
	});
});
