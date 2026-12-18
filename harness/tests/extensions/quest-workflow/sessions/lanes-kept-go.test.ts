/**
 * What outlasts a folder set aside, as a machine reads itself for
 * it: a real keep, made before its notes named its hypha, is named
 * in the Journey of the hypha its folder was named for and taken a
 * day later by a pass under the room's lock; the row of who asked a
 * folder back goes with the folder; and nothing of it by a pass
 * that stands down.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keptHere } from "../../../../extensions/quest-workflow/sessions/lanes-kept-go.ts";
import { passAlone } from "../../../../extensions/quest-workflow/sessions/lanes-swept.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import { WENT_NOTE } from "../../../../lib/internal/room/lane-aside.ts";
import { KEPT_FOR_MS } from "../../../../lib/internal/room/lane-aside-keep.ts";
import { NAMED_FOR_MS } from "../../../../lib/internal/room/lane-aside-keep-goes.ts";
import { folderBytes } from "../../../../lib/internal/room/lane-aside-sums.ts";
import { workKept } from "../../../../lib/internal/room/lane-aside-work.ts";
import { askedBackAt } from "../../../../lib/internal/room/lane-asked-back.ts";
import type { LanesPassAsk } from "../../../../lib/internal/room/lanes-pass.ts";
import {
	commit,
	folder,
	lies,
	removeAll,
} from "../../../lib/internal/carry/support/machines.ts";
import {
	asideIn,
	keepOf,
	NAME,
	NOTE,
	NOW,
} from "../../../lib/internal/room/support/aside.ts";
import { writeHypha } from "../support/listed-hypha.ts";

const made: string[] = [];
beforeEach(() => clearDiscoveryCache());
afterEach(() => {
	clearDiscoveryCache();
	removeAll(made);
});

const HYPHA = "QEST-20261101-ABC123";
const ASKER = "01a25d87-c885-7bb6-b577-9c3e92a86aed";

/**
 * A room whose sweep kept a folder's git work before a keep's notes
 * named its hypha, the folder gone at NOW, a row left of a session
 * that once asked it back, and the hypha the folder was named for.
 */
async function roomKept() {
	const aside = await asideIn(made);
	const head = await commit(aside.clone, "work.txt", "only here\n");
	const trees = join(folder(made, "room"), "trees");
	const work = join(trees, ".pi-work");
	const places = [join(work, ".lanes-aside"), join(work, ".lanes-ended")];
	const kept = join(work, ".lanes-kept");
	for (const place of places) mkdirSync(place, { recursive: true });
	const keep = keepOf(
		await workKept({ ...aside.asking, kept }, aside.at, NOTE),
	);
	writeFileSync(
		join(keep.at, WENT_NOTE),
		`${JSON.stringify({ folder: aside.at, went: new Date(NOW).toISOString() })}\n`,
	);
	rmSync(aside.at, { recursive: true });
	const quests = folder(made, "quests");
	writeHypha(quests, HYPHA, [], []);
	const state = folder(made, "state");
	const backAt = join(state, "sweep-lanes-back.json");
	writeFileSync(backAt, JSON.stringify({ [join(trees, NAME)]: [ASKER] }));
	/** The Journey of the folder's hypha, every entry this machine wrote. */
	const journey = () => {
		const at = join(quests, HYPHA, "attachments", "journey");
		return lies(at) === "gone"
			? ""
			: readdirSync(at)
					.filter((file) => file.endsWith(".md"))
					.map((file) => readFileSync(join(at, file), "utf8"))
					.join("\n");
	};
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
				kept: keptHere(trees, places, kept, {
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
	return { keep, head, kept, trees, backAt, journey, passAt };
}

describe("a keep past its thirty days, at a machine's own sweep", () => {
	it("is named at one pass, in the Journey of the hypha its folder was named for, and taken by a pass a day later, which says what it held", async () => {
		const at = await roomKept();
		const due = NOW + KEPT_FOR_MS;

		const [early] = await at.passAt(due - 1);
		const [named] = await at.passAt(due);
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
		expect(within).toContain("1 named before, not yet a day ago; 0 taken now");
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
		expect(lies(at.keep.at)).toBe("gone");
		expect(lies(join(at.kept, NAME))).toBe("gone");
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
