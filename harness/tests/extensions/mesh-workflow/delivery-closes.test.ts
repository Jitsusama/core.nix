/**
 * A hypha no session is left on concludes by itself once what it
 * merged is on the person's machines, in the machine's turn at such
 * hyphae: no session is kept to conclude it by hand, none is left
 * open for good, and the person is told nothing.
 */

import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { DeliveryPass } from "../../../extensions/mesh-workflow/peer/delivery-closes.ts";
import {
	forgetLeftTurns,
	type Heard,
	type LeftTurn,
	takeLeftQuests,
} from "../../../extensions/mesh-workflow/peer/left-quests.ts";
import { readJourneyFile } from "../../../lib/internal/quest/documents/journey.ts";
import type { BuiltFrom } from "../../../lib/mesh/built-from.ts";
import { keepConcludeAwaits } from "../../../lib/mesh/looks/delivered.ts";
import { LEFT_TURN_MS } from "../../../lib/mesh/looks/left-quests.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import { keepOfCommit } from "../../../lib/mesh/looks/trunk-held.ts";
import { addWaiting } from "../../../lib/mesh/waiting.ts";
import {
	questOnDisk,
	seedDocument,
	seedQuest,
	useQuestsRoot,
} from "../../core/quest/support/quests.ts";
import { keepStanding } from "../../support/kept-changes.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE = 60_000;
const BUILD = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const NEXT_BUILD = "0123456789abcdef0123456789abcdef01234567";
const MERGED_AS = "fedcba9876543210fedcba9876543210fedcba98";
const SPROCKETS = "github.com/acme/sprockets";

/** The session whose clock takes the turn, on a hypha of its own. */
const TAKER = "01b2c350-3a39-75c3-91f3-664723afde2b";
const TAKERS: Heard = { session: TAKER, quest: "QEST-20261210-TAKER1" };
/** A session on the hypha a case is about. */
const ON_IT = "01b2c350-3a39-75c3-91f3-000000000009";

const HYPHA = "QEST-20261215-GONE01";
const PLAN = "PLAN-20261215-PLAN01";
/** The cell that asked for the hypha, by its address. */
const ASKER = "ASK3R1";
const pull = (n: number) => `https://github.com/acme/sprockets/pull/${n}`;

const questState = useQuestsRoot();
let root: string;
let dir: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "delivery-closes-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	dir = ownChangesBeside(join(root, "mesh", "looks"));
	mkdirSync(dir, { recursive: true });
	forgetLeftTurns();
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/**
 * The hypha, asked for by a cell unless `asker` says who, or nobody
 * where it is null, with change `n` merged onto main a minute before
 * noon.
 */
function merged(asker: string | null = ASKER, n = 1): string {
	const made = seedQuest(questState(), "Calm Water", {
		id: HYPHA,
		...(asker === null ? {} : { _extra: { asker } }),
	});
	keepStanding(dir, HYPHA, pull(n), {
		state: "merged",
		readAt: NOON - MINUTE,
		mergedAt: NOON - MINUTE,
		onTrunk: true,
		base: "main",
		commit: MERGED_AS,
		mergeCommit: true,
	});
	return made;
}

/**
 * What the turns of a case asked and said, and the pass they share:
 * the host says the merge was `undone` or not, or gives no answer.
 */
function passing(
	built: readonly BuiltFrom[] | undefined,
	undone: boolean | "no answer" = false,
) {
	const told: { to: string; text: string }[] = [];
	const asked: string[] = [];
	let builds = built;
	const pass: DeliveryPass = {
		questsRoot: questState().questsRoot,
		waiting: join(root, "waiting"),
		trunkHeld: join(root, "trunk-held"),
		built: async () => builds,
		gh: async (args) => {
			asked.push(args.join(" "));
			// What a build holds of trunk, where a case kept none: a point
			// five minutes before noon, older than the merge.
			if (args.some((arg) => arg.includes("/compare/"))) {
				const made = new Date(NOON - 5 * MINUTE).toISOString();
				return JSON.stringify({ status: "behind", made });
			}
			if (undone === "no answer") return undefined;
			return JSON.stringify({
				count: undone ? 2 : 1,
				said: undone
					? // The merge itself, then the commit that says it reverts it.
						["Merge it", `Revert it\n\nThis reverts commit ${MERGED_AS}.`]
					: ["Merge it"],
			});
		},
		tell: (to, text) => told.push({ to, text }),
	};
	const turn = (heard: readonly Heard[] = [TAKERS], at = NOON) =>
		takeLeftQuests({
			pi: {} as LeftTurn["pi"],
			dir,
			history: join(root, "mesh"),
			session: TAKER,
			heard: async () => heard,
			now: at,
			machine: "skiff",
			asking: async () => {},
			delivery: pass,
		});
	return {
		turn,
		told,
		asked,
		builtNow: (next: readonly BuiltFrom[] | undefined) => {
			builds = next;
		},
	};
}

/** Kestrel, built from `commit`, whose build holds the sprockets' trunk as of `made`. */
function kestrel(made: number, commit = BUILD): BuiltFrom[] {
	keepOfCommit(join(root, "trunk-held"), commit, SPROCKETS, made, NOON);
	return [{ machine: "kestrel", commit, since: made }];
}

const status = (made: string) => questOnDisk(made).status;

describe("a hypha no session is left on, whose merge is on their machine", () => {
	it("concludes by itself, saying which build delivered which change", async () => {
		const made = merged();
		const { turn, told } = passing(kestrel(NOON));

		const took = await turn();

		expect(took?.concluded).toEqual([HYPHA]);
		expect(status(made)).toBe("concluded");
		expect(readJourneyFile(made).join("\n")).toContain(
			"Concluded by delivery, on no session's word: sprockets#1 is on kestrel, built from d3049eb44b15. No session was on this hypha and nothing else of it was open; `reopen` opens it again.",
		);
		expect(told, "nobody is told of a hypha that closed").toEqual([]);
	});

	it("stays open while their machine's build is older than the merge, and concludes once a later build holds it", async () => {
		const made = merged();
		const { turn, builtNow } = passing(kestrel(NOON - 5 * MINUTE));

		await turn();
		expect(status(made)).toBe("active");

		builtNow(kestrel(NOON + MINUTE, NEXT_BUILD));
		await turn([TAKERS], NOON + LEFT_TURN_MS);
		expect(status(made)).toBe("concluded");
	});

	it("is held once against the same builds, asking no host again", async () => {
		merged();
		const { turn, asked } = passing([
			{ machine: "kestrel", commit: BUILD, since: NOON },
		]);

		await turn();
		const first = asked.length;
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(first, "the host was asked what the build holds").toBeGreaterThan(0);
		expect(asked.length, "and not again for the same build").toBe(first);
	});

	it("stays open where no node says what their machines are built from", async () => {
		const made = merged();
		const { turn, builtNow } = passing(undefined);

		await turn();
		expect(status(made)).toBe("active");

		builtNow(kestrel(NOON));
		await turn([TAKERS], NOON + LEFT_TURN_MS);
		expect(status(made), "asked again once a node answers").toBe("concluded");
	});

	it("stays open where no machine of theirs is built from its repository", async () => {
		const made = merged();
		const { turn } = passing([
			{ machine: "kestrel", commit: BUILD, since: NOON },
		]);
		keepOfCommit(join(root, "trunk-held"), BUILD, SPROCKETS, "not-held", NOON);

		await turn();

		expect(status(made)).toBe("active");
	});
});

describe("a hypha whose merge was undone on trunk", () => {
	it("never concludes as delivered, and the cell that asked for it is told once", async () => {
		const made = merged();
		const { turn, told, builtNow } = passing(kestrel(NOON), true);

		await turn();
		builtNow(kestrel(NOON + MINUTE, NEXT_BUILD));
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(status(made)).toBe("active");
		expect(told).toEqual([
			{
				to: ASKER,
				text: `The hypha ${HYPHA} (Calm Water), which you asked for, has no session on it, and sprockets#1 was merged and then undone on trunk. What is undone is never read as delivered, so the hypha stays open and nothing concludes it by itself. This is said once.`,
			},
		]);
	});

	it("stays open where the host won't say whether it was undone, and is asked again", async () => {
		const made = merged();
		const { turn, asked } = passing(kestrel(NOON), "no answer");

		await turn();
		const first = asked.length;
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(status(made)).toBe("active");
		expect(asked.length).toBeGreaterThan(first);
	});
});

describe("a delivered hypha that is not delivery's to conclude", () => {
	it("stays open while a session is on it, a parked one too", async () => {
		const made = merged();
		const { turn } = passing(kestrel(NOON));

		await turn([TAKERS, { session: ON_IT, quest: HYPHA, state: "parked" }]);

		expect(status(made)).toBe("active");
	});

	it("stays open while a session its record names is heard, though that session says no hypha", async () => {
		const made = seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			sessions: [{ id: ON_IT }],
			_extra: { asker: ASKER },
		});
		keepStanding(dir, HYPHA, pull(1), {
			state: "merged",
			readAt: NOON - MINUTE,
			mergedAt: NOON - MINUTE,
			onTrunk: true,
			base: "main",
			commit: MERGED_AS,
		});
		const { turn } = passing(kestrel(NOON));

		await turn([TAKERS, { session: ON_IT }]);

		expect(status(made)).toBe("active");
	});

	it("stays open with an item of its plan unchecked, and the cell that asked for it is told once", async () => {
		const made = seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			primaryPlanId: PLAN,
			_extra: { asker: ASKER },
		});
		seedDocument(made, { id: PLAN }, "\n- [x] one\n- [ ] two\n");
		keepStanding(dir, HYPHA, pull(1), {
			state: "merged",
			readAt: NOON - MINUTE,
			mergedAt: NOON - MINUTE,
			onTrunk: true,
			base: "main",
			commit: MERGED_AS,
		});
		const { turn, told, builtNow } = passing(kestrel(NOON));

		await turn();
		builtNow(kestrel(NOON + MINUTE, NEXT_BUILD));
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(status(made)).toBe("active");
		expect(told).toEqual([
			{
				to: ASKER,
				text: `The hypha ${HYPHA} (Calm Water), which you asked for, has no session on it, and what it merged is delivered: sprockets#1 is on kestrel, built from d3049eb44b15. It stays open, since it has 1 thing open beside what it merged, and nothing concludes it by itself. This is said once.`,
			},
		]);
	});

	it("stays open with a change it proposed not yet merged", async () => {
		const made = merged();
		keepStanding(dir, HYPHA, pull(2), { state: "open", readAt: NOON });
		const { turn, asked } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
		expect(asked, "nobody is asked of a hypha with a change open").toEqual([]);
	});

	it("stays open where the person asked for it and no conclude of it was held for delivery", async () => {
		const byPerson = merged("person");
		const { turn } = passing(kestrel(NOON));

		await turn();

		expect(status(byPerson)).toBe("active");
	});

	it("stays open where its record names nobody as asker, which is read as the person", async () => {
		const byNobody = merged(null);
		const { turn } = passing(kestrel(NOON));

		await turn();

		expect(status(byNobody)).toBe("active");
	});

	it("is never concluded by delivery a second time once it was opened again", async () => {
		const made = merged();
		const { turn, builtNow } = passing(kestrel(NOON));
		await turn();
		seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			_extra: { asker: ASKER },
		});

		builtNow(kestrel(NOON + MINUTE, NEXT_BUILD));
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(status(made)).toBe("active");
	});
});

describe("a delivered hypha under another that is delivered too", () => {
	it("concludes first, so the one above it concludes in the same turn and nobody is told", async () => {
		const above = merged();
		const UNDER = "QEST-20261216-UNDER1";
		const under = seedQuest(questState(), "Still Water", {
			id: UNDER,
			parent: HYPHA,
		});
		keepStanding(dir, UNDER, pull(2), {
			state: "merged",
			readAt: NOON - MINUTE,
			mergedAt: NOON - MINUTE,
			onTrunk: true,
			base: "main",
			commit: MERGED_AS,
		});
		const { turn, told } = passing(kestrel(NOON));

		const took = await turn();

		expect(took?.concluded).toEqual([UNDER, HYPHA]);
		expect([status(under), status(above)]).toEqual(["concluded", "concluded"]);
		expect(told).toEqual([]);
	});
});

describe("a hypha the person asked for, whose conclude was held for delivery", () => {
	it("concludes by itself once delivered, and tells them nothing", async () => {
		const made = merged("person");
		keepConcludeAwaits(dir, HYPHA, NOON - MINUTE);
		const { turn, told } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("concluded");
		expect(told).toEqual([]);
	});

	it("stays open with something waiting on them, and tells them nothing", async () => {
		const made = merged("person");
		keepConcludeAwaits(dir, HYPHA, NOON - MINUTE);
		addWaiting(join(root, "waiting"), {
			id: "a",
			title: "Press the button",
			why: "only a hand can",
			minutes: 1,
			window: null,
			quest: HYPHA,
			ready: true,
			doneWhen: { by: "person" },
		});
		const { turn, told } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
		expect(told).toEqual([]);
	});
});
