/**
 * A look's sum said again once its file is written again: a plan
 * rewritten after its look was laid opened nowhere on the person's
 * machine, since the look still named the bytes it was laid over
 * (12 December 2026). The clock reads it again where it lies, and the
 * look's record, its session's presence and its want all say the sum
 * the file has now, the look as old as it was.
 */

import { createHash } from "node:crypto";
import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	forgetLookEnder,
	raiseLook,
} from "../../../extensions/mesh-workflow/look-want.ts";
import { sumLooksAgain } from "../../../extensions/mesh-workflow/looks-clock.ts";
import { LOOKS_CHECK_MS } from "../../../extensions/mesh-workflow/peer/looks.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { keepLooksClock } from "../../../extensions/mesh-workflow/peer/start-looks.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	forgetWants,
	LOOK_TEXT_CHARS,
	onWants,
	sessionWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";
import type { LookCopy } from "../../../lib/mesh/looks/copy.ts";
import {
	clearLook,
	keepLookCopy,
	type Look,
	looksIn,
	pointAt,
} from "../../../lib/mesh/looks/looks.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";

const QUEST = "QEST-20261211-AB12CD";
const LAID = "a".repeat(64);
const WRITTEN = "b".repeat(64);
const OWNER = { session: "S1" };

let base = "";
let dir = "";
let quests = "";

beforeEach(() => {
	base = realpathSync(mkdtempSync(join(tmpdir(), "looks-summed-")));
	dir = join(base, "looks");
	quests = join(base, "quests");
	mkdirSync(dir);
	mkdirSync(join(quests, QUEST, "attachments"), { recursive: true });
});

afterEach(() => {
	withSession("S1", () => {
		forgetWants();
		forgetLookEnder();
	});
	vi.useRealTimers();
	rmSync(base, { recursive: true, force: true });
});

/** Where the plan lies in the quest's record, under `sha256`. */
const place = (sha256: string): LookCopy => ({
	quest: QUEST,
	path: "attachments/plan.md",
	sha256,
});

/** A look at the file `name`, laid by `pointer` and kept with `copy`. */
function laid(
	name: string,
	copy: LookCopy | "nowhere" = place(LAID),
	pointer = OWNER,
): Look {
	const look = pointAt(
		dir,
		{
			kind: "file",
			target: join(quests, QUEST, "attachments", name),
			title: `The ${name}`,
			why: "It is written.",
			ask: "Nothing, just to see.",
		},
		pointer,
		new Date(),
	);
	return copy === "nowhere" ? look : (keepLookCopy(dir, look, copy) ?? look);
}

/** What each look in the folder says of where its whole lies. */
const copies = () => looksIn(dir).map((look) => look.copy?.sha256);

describe("the sums of a session's looks, said again", () => {
	it("writes on a look's record the sum its file has now, and tells its want", () => {
		const look = laid("plan.md");
		const told: [Look, LookCopy][] = [];

		const moved = sumLooksAgain(
			dir,
			OWNER,
			looksIn(dir),
			() => place(WRITTEN),
			(one, copy) => told.push([one, copy]),
		);

		expect(moved, "a record written").toBe(true);
		expect(looksIn(dir)).toEqual([{ ...look, copy: place(WRITTEN) }]);
		expect(told).toEqual([[{ ...look, copy: place(WRITTEN) }, place(WRITTEN)]]);
	});

	// Another session of the quest may have written the record first,
	// and a want missed once would say the old sum for good: the want
	// is told what the record says at every tick.
	it("leaves a look whose file reads as it says, and tells its want the sum its record says", () => {
		const look = laid("plan.md");
		const told: [Look, LookCopy][] = [];

		const moved = sumLooksAgain(
			dir,
			OWNER,
			looksIn(dir),
			() => undefined,
			(one, copy) => told.push([one, copy]),
		);

		expect(moved, "a record written").toBe(false);
		expect(copies()).toEqual([LAID]);
		expect(told).toEqual([[look, place(LAID)]]);
	});

	it("reads no file for a look whose record names no place a look can say", () => {
		const look = laid("plan.md");
		const asked: LookCopy[] = [];
		const told: Look[] = [];

		const moved = sumLooksAgain(
			dir,
			OWNER,
			[{ ...look, copy: { ...place(LAID), quest: "../.." } }],
			(copy) => {
				asked.push(copy);
				return place(WRITTEN);
			},
			(one) => told.push(one),
		);

		expect(moved, "a record written").toBe(false);
		expect(asked).toEqual([]);
		expect(told).toEqual([]);
		expect(copies()).toEqual([LAID]);
	});

	it("reads no file of a look another session holds, one that left his list, or one kept nowhere", () => {
		laid("theirs.md", place(LAID), { session: "S2" });
		const gone = laid("gone.md");
		clearLook(dir, gone.id);
		laid("nowhere.md", "nowhere");
		const asked: LookCopy[] = [];

		const moved = sumLooksAgain(
			dir,
			OWNER,
			looksIn(dir),
			(copy) => {
				asked.push(copy);
				return place(WRITTEN);
			},
			() => undefined,
		);

		expect(moved, "a record written").toBe(false);
		expect(asked).toEqual([]);
	});

	it("tells no want of a look that changed since it was listed", () => {
		const look = laid("plan.md");
		const listed = looksIn(dir);
		clearLook(dir, look.id);
		const told: Look[] = [];

		const moved = sumLooksAgain(
			dir,
			OWNER,
			listed,
			() => place(WRITTEN),
			(one) => told.push(one),
		);

		expect(moved, "a record written").toBe(false);
		expect(told).toEqual([]);
		expect(copies()).toEqual([LAID]);
	});

	it("goes on to the next look where one's file can't be read again", () => {
		laid("first.md");
		laid("second.md");
		let asked = 0;

		const moved = sumLooksAgain(
			dir,
			OWNER,
			looksIn(dir),
			() => {
				if (asked++ === 0) throw new Error("unreadable now");
				return place(WRITTEN);
			},
			() => undefined,
		);

		expect(moved, "a record written").toBe(true);
		expect(copies().sort()).toEqual([LAID, WRITTEN]);
	});

	it("still says a written record moved where its want can't be told", () => {
		laid("plan.md");

		const moved = sumLooksAgain(
			dir,
			OWNER,
			looksIn(dir),
			() => place(WRITTEN),
			() => {
				throw new Error("no wants here");
			},
		);

		expect(moved, "a record written").toBe(true);
		expect(copies()).toEqual([WRITTEN]);
	});
});

describe("the clock a start sets, over a look whose file is written again", () => {
	const LONG = `# The plan\n\n${"A line of it.\n".repeat(LOOK_TEXT_CHARS / 10)}`;

	/** The hash a copy of `content` says. */
	const hashOf = (content: string) =>
		createHash("sha256").update(content).digest("hex");

	/** A mesh as far as the clock reads it, and each saying of its looks. */
	function mesh() {
		const told: (readonly Look[])[] = [];
		const peer = {
			session: "S1",
			signature: "SSS111",
			landings: [],
			keepsHome: false,
			setLooks: (looks: readonly Look[]) => told.push(looks),
		} as unknown as Peer;
		const m = {
			pi: {
				events: createEventBus(),
				on: () => undefined,
				sendMessage: () => undefined,
				exec: async () => ({ code: 0, stdout: "", stderr: "", killed: false }),
			},
			paths: { looks: dir, sessions: join(base, "sessions"), quests },
			peer,
			transport: { send: () => undefined },
			seen: new Set<string>(),
			presences: { listed: () => [], all: () => [] },
		} as unknown as MeshState;
		return { m, peer, told };
	}

	it("says the file's new sum on the look, in its presence and on its want, the look as old as it was", async () => {
		vi.useFakeTimers();
		const { m, peer, told } = mesh();
		const clock = keepLooksClock(m, peer);
		// A tick that came while the first word still read would be passed over.
		await clock.first;
		const target = join(quests, QUEST, "attachments", "plan.md");
		writeFileSync(target, LONG);
		const look = laid("plan.md", place(hashOf(LONG)));
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		withSession("S1", () => {
			sessionWants().bind(bus);
			raiseLook(
				look,
				() => undefined,
				sessionWants(),
				() => true,
				{
					root: quests,
					quest: QUEST,
					mayCopy: () => true,
					mayWrite: () => true,
				},
			);
		});
		const first = heard.at(-1);
		if (!(first && "since" in first)) throw new Error("none stands");
		const again = `${LONG}And one line more.\n`;
		writeFileSync(target, again);
		// Written two minutes ago: one written this minute says nothing yet.
		const rested = new Date(Date.now() - 120_000);
		utimesSync(target, rested, rested);

		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
		vi.useRealTimers();

		await clock.kept();
		expect(copies()).toEqual([hashOf(again)]);
		expect(told.at(-1)?.map((one) => one.copy)).toEqual([place(hashOf(again))]);
		expect(heard.at(-1)).toEqual({
			...first,
			ask: {
				...first.ask,
				look: { ...first.ask?.look, copy: place(hashOf(again)) },
			},
		});
		expect(looksIn(dir)[0]?.at, "when the look was laid").toBe(look.at);
	});
});
