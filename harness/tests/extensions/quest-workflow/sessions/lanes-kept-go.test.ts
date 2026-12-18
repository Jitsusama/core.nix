/**
 * What outlasts a folder set aside, as a machine reads itself for
 * it: a real keep, made before its notes named its hypha, is named
 * in the Journey of the hypha its folder was named for and taken a
 * day later by a pass under the room's lock, never while a folder
 * of its name lies in either place a pass moves one to, nor where
 * the machine's records of hyphae can't be read; the row of who
 * asked a folder back goes with the folder; and nothing of it by a
 * pass that stands down.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keptHere } from "../../../../extensions/quest-workflow/sessions/lanes-kept-go.ts";
import { passAlone } from "../../../../extensions/quest-workflow/sessions/lanes-swept.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import { WENT_NOTE } from "../../../../lib/internal/room/lane-aside.ts";
import { KEPT_FOR_MS } from "../../../../lib/internal/room/lane-aside-keep.ts";
import {
	GOES_NOTE,
	NAMED_FOR_MS,
	SEEN_EACH_MS,
} from "../../../../lib/internal/room/lane-aside-keep-goes.ts";
import { folderBytes } from "../../../../lib/internal/room/lane-aside-sums.ts";
import { workKept } from "../../../../lib/internal/room/lane-aside-work.ts";
import { askedBackAt } from "../../../../lib/internal/room/lane-asked-back.ts";
import type { LanesPassAsk } from "../../../../lib/internal/room/lanes-pass.ts";
import {
	commit,
	folder,
	lies,
} from "../../../lib/internal/carry/support/machines.ts";
import {
	asides,
	keepOf,
	NAME,
	NOTE,
	NOW,
} from "../../../lib/internal/room/support/aside.ts";
import { journeyOf } from "../_helpers.ts";
import { writeHypha } from "../support/listed-hypha.ts";

const { made, aside } = asides();
beforeEach(() => clearDiscoveryCache());
afterEach(() => clearDiscoveryCache());

const HYPHA = "QEST-20261101-ABC123";
const ASKER = "01a25d87-c885-7bb6-b577-9c3e92a86aed";

/**
 * A room whose sweep kept a folder's git work before a keep's notes
 * named its hypha, the folder gone at NOW, a row left of a session
 * that once asked it back, and the hypha the folder was named for.
 */
async function roomKept() {
	const set = await aside();
	const head = await commit(set.clone, "work.txt", "only here\n");
	const trees = join(folder(made, "room"), "trees");
	const work = join(trees, ".pi-work");
	const places = [join(work, ".lanes-aside"), join(work, ".lanes-ended")];
	const kept = join(work, ".lanes-kept");
	for (const place of places) mkdirSync(place, { recursive: true });
	const keep = keepOf(await workKept({ ...set.asking, kept }, set.at, NOTE));
	writeFileSync(
		join(keep.at, WENT_NOTE),
		`${JSON.stringify({ folder: set.at, went: new Date(NOW).toISOString() })}\n`,
	);
	rmSync(set.at, { recursive: true });
	const quests = folder(made, "quests");
	// Other hyphae's records, one before the folder's own by name and by
	// making and one after: a line of this keep is none of theirs.
	const others = ["QEST-20261001-ZZZ999", "QEST-20261201-YYY888"];
	writeHypha(quests, others[0] ?? "", [], []);
	writeHypha(quests, HYPHA, [], []);
	writeHypha(quests, others[1] ?? "", [], []);
	const state = folder(made, "state");
	const backAt = join(state, "sweep-lanes-back.json");
	writeFileSync(backAt, JSON.stringify({ [join(trees, NAME)]: [ASKER] }));
	/** The Journey of the folder's hypha, every entry this machine wrote. */
	const journey = () => journeyOf(join(quests, HYPHA));
	/** The Journeys of the other hyphae: what a keep's lines never reach. */
	const strayed = () => others.map((id) => journeyOf(join(quests, id)));
	/** A pass at `now` under the room's lock, and its lines. */
	const passAt = (now: number, standsDown?: string) => {
		const ask: LanesPassAsk = {
			trees,
			listAt: join(state, "sweep-lanes.txt"),
			toldAt: join(state, "sweep-lanes-told.json"),
			machine: "kestrel",
			sessions: async () => new Map(),
			node: async () => new Map(),
			busy: async () => new Set<string>(),
			standsIn: async () => undefined,
			measured: async () => ({ bytes: 0, more: false }),
			take: async () => ({ kind: "stays", why: "never asked", said: false }),
			asides: {
				place: places[0] ?? "",
				goes: async () => ({ went: false, came: "kept aside: never asked" }),
				kept: keptHere(trees, work, {
					questsRoot: async () => quests,
					backAt,
					now: () => now,
				}),
			},
			say: async () => undefined,
			standsDown: async () => standsDown,
		};
		return passAlone(work, places[1] ?? "", ask);
	};
	/** The machine runs on through the day after `named`: a pass each hour, the last an hour short of the day. */
	const aDay = async (named: number) => {
		for (let hour = 1; hour < 24; hour += 1) {
			await passAt(named + hour * SEEN_EACH_MS);
		}
	};
	const lie = { kept, trees, places, quests, backAt };
	return { keep, head, ...lie, journey, strayed, passAt, aDay };
}

describe("a keep past its thirty days, at a machine's own sweep", () => {
	it("is named at one pass, in the Journey of the hypha its folder was named for, and taken by a pass a day later, which says what it held", async () => {
		const at = await roomKept();
		const due = NOW + KEPT_FOR_MS;

		const [early] = await at.passAt(due - 1);
		const [named] = await at.passAt(due);
		await at.aDay(due);
		const [within] = await at.passAt(due + NAMED_FOR_MS - 1);
		const said = at.journey();
		const bytes = folderBytes(at.keep.at);
		const [took] = await at.passAt(due + NAMED_FOR_MS);

		expect(early).toContain(
			`1 keeps of their git work stood in ${at.kept} (0 past the 30 days they are kept for named now`,
		);
		expect(named).toContain(
			`(1 past the 30 days they are kept for named now, which a pass a day or more after this one takes: ${at.keep.at}, `,
		);
		expect(within).toContain(
			"1 named before, not yet a day and 24 hourly passes ago; 0 taken now",
		);
		expect(said).toContain(
			`The git work kept at ${at.keep.at}, of the folder ${NOTE.stood} on kestrel, which a spawn made for session ${NOTE.session}, is past the 30 days it is kept for`,
		);
		expect(said).not.toContain("is taken whole now");
		expect(took).toContain("1 taken now, holding ");
		expect(took).toContain(`${at.keep.at}, ${bytes} bytes, counted from `);
		expect(took).toContain(`${at.head} refs/heads/main, ${at.head} HEAD`);
		expect(at.journey()).toContain("is taken whole now, ");
		expect(at.journey()).toContain(
			`It held its repositories' heads by their commits: ${at.head} refs/heads/main, ${at.head} HEAD. Nothing of it is kept.`,
		);
		expect(at.strayed()).toEqual(["", ""]);
		expect(lies(at.keep.at)).toBe("gone");
		expect(lies(join(at.kept, NAME))).toBe("gone");
	});

	it.each([
		["set aside", [".pi-work/.lanes-aside"]],
		// A pass puts such a folder back unless something lies under its name.
		["moved before its capture", [".pi-work/.lanes-ended", "."]],
	])(
		"is not taken, though named a day ago, while a folder of its name lies %s, and the row of who asked that folder back stays",
		async (_where, lying) => {
			const at = await roomKept();
			const due = NOW + KEPT_FOR_MS;
			await at.passAt(due);
			await at.aDay(due);
			for (const place of lying) mkdirSync(join(at.trees, place, NAME));
			writeFileSync(
				at.backAt,
				JSON.stringify({ [join(at.trees, NAME)]: [ASKER] }),
			);

			const stands = (await at.passAt(due + NAMED_FOR_MS)).at(-1);
			const later = (await at.passAt(due + 3 * NAMED_FOR_MS)).at(-1);

			for (const line of [stands, later]) {
				expect(line).toContain(
					"(0 past the 30 days they are kept for named now",
				);
				expect(line).toContain("; 0 taken now, holding 0 bytes; ");
				expect(line).toContain(
					"0 rows dropped of who asked back a folder that lies nowhere now,",
				);
			}
			expect(at.journey()).not.toContain("is taken whole now");
			expect(lies(join(at.keep.at, "repository-1.bundle"))).toBe("there");
			expect(lies(join(at.keep.at, GOES_NOTE))).toBe("gone");
			expect(askedBackAt(at.backAt)).toEqual(
				new Map([[join(at.trees, NAME), [ASKER]]]),
			);
		},
	);

	it("is neither named nor taken where this machine's records of hyphae can't be read, since whether it keeps the keep's hypha can't be told", async () => {
		const at = await roomKept();
		rmSync(at.quests, { recursive: true });
		writeFileSync(at.quests, "no folder of records\n");

		const [line] = await at.passAt(NOW + 2 * KEPT_FOR_MS);

		expect(line).toContain("(0 past the 30 days they are kept for named now");
		expect(line).toContain(
			`1 past them that stay: ${at.keep.at}, since whether this machine keeps its hypha's record can't be told (`,
		);
		expect(lies(join(at.keep.at, GOES_NOTE))).toBe("gone");
	});

	it("drops the row of who asked back a folder that lies nowhere, at the same pass, and keeps it while the folder stands in the trees", async () => {
		const at = await roomKept();
		mkdirSync(join(at.trees, NAME), { recursive: true });

		const [stands] = await at.passAt(NOW);
		rmSync(join(at.trees, NAME), { recursive: true });
		const [gone] = await at.passAt(NOW);

		expect(stands).toContain(
			"0 rows dropped of who asked back a folder that lies nowhere now,",
		);
		expect(gone).toContain(
			`1 rows dropped of who asked back a folder that lies nowhere now: ${join(at.trees, NAME)},`,
		);
		expect(askedBackAt(at.backAt)).toEqual(new Map());
	});

	it("is neither named nor taken, and no row dropped, by a pass that stands down", async () => {
		const at = await roomKept();

		const [line] = await at.passAt(
			NOW + 2 * KEPT_FOR_MS,
			"the person is on a call",
		);

		expect(line).not.toContain("keeps of their git work");
		expect(at.journey()).toBe("");
		expect(lies(at.keep.at)).toBe("there");
		expect(askedBackAt(at.backAt)).toEqual(
			new Map([[join(at.trees, NAME), [ASKER]]]),
		);
	});
});
