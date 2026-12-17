/**
 * An ordered carry that stands, through a whole session: the time it
 * stands until reaches the ordering only through the steer the session
 * takes, its withdrawal only through the same inbox, and the look
 * again only through the turn's end and the looks' clock. With any of
 * those dropped, every part still passes on its own.
 */

import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import { LOOKS_CHECK_MS } from "../../../extensions/mesh-workflow/peer/looks.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { keepLooksClock } from "../../../extensions/mesh-workflow/peer/start-looks.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import { endTurn } from "../../support/turn-end.ts";
import { until } from "../../support/until.ts";
import { fixture } from "./support/mesh.ts";
import {
	refusedFor as refusedOff,
	viewedAndSeated as seated,
	viewedGone,
} from "./support/viewed.ts";

const QUEST = "QEST-20261217-0RD3RS";

/** What the session refuses a node's carry for while a window views it. */
const WINDOW = "a window is open on it";

const refusedFor = () => refusedOff(QUEST);

afterEach(() => {
	vi.useRealTimers();
	viewedGone(QUEST);
});

/**
 * The session a window views, which a test closes, and what puts its
 * node's steers in its inbox.
 */
async function viewedAndSeated() {
	const one = await seated(QUEST);
	const node = `node@${thisMachine()}`;
	const steered = (said: object) =>
		one.steered({ by: node, from: node, ...said });
	/** Its node's order, standing for an hour or spent by a refusal. */
	const ordered = async (stands: boolean) => {
		steered({
			act: "ordered-carry",
			why: "this machine is being emptied",
			...(stands
				? { standsUntil: new Date(Date.now() + 3_600_000).toISOString() }
				: {}),
		});
		await until(
			"its carry to be refused for the window",
			() => refusedFor()?.includes(WINDOW) === true,
			10_000,
		);
	};
	return { ...one, steered, ordered };
}

// Given 30 s, so one that hangs says so soon: a session first looks at
// its inbox three seconds after it starts, as it does for a person.
describe("an ordered carry that stands, of a session a window views", () => {
	it("is taken up again at the first turn end after the window closes", async () => {
		const one = await viewedAndSeated();
		await one.ordered(true);

		one.window.open = false;
		await endTurn(one.fire);

		// Whether its work then goes is the carry's own to say: it is
		// taken up again where the window refuses it no more.
		await until(
			"its order to be taken up again",
			() =>
				one.told.some((text) => text.includes("Carried to")) ||
				refusedFor()?.includes(WINDOW) === false,
			10_000,
		);
	}, 30_000);

	it("is left where it was refused once its order said no time it stands until", async () => {
		const one = await viewedAndSeated();
		await one.ordered(false);
		const said = one.told.length;

		one.window.open = false;
		await endTurn(one.fire);
		await endTurn(one.fire);

		expect(refusedFor()).toContain(WINDOW);
		expect(one.told.slice(said).join("\n")).not.toContain("Carried to");
	}, 30_000);

	it("is let go where its node withdraws it, and no turn end takes it up", async () => {
		const one = await viewedAndSeated();
		await one.ordered(true);

		one.steered({ act: "ordered-carry-withdrawn" });
		await until(
			"its withdrawal to be said",
			() => one.told.some((text) => text.includes("was withdrawn")),
			10_000,
		);
		one.window.open = false;
		await endTurn(one.fire);
		await endTurn(one.fire);

		expect(refusedFor()).toContain(WINDOW);
		expect(one.told.join("\n")).not.toContain("Carried to");
	}, 30_000);
});

describe("the clock over the person's looks", () => {
	it("looks again at an order kept, at each tick", async () => {
		vi.useFakeTimers();
		let looked = 0;
		const m = {
			pi: {
				events: createEventBus(),
				on: () => undefined,
				sendMessage: () => undefined,
				exec: async () => ({ code: 1, stdout: "", stderr: "", killed: false }),
			},
			paths: {
				looks: join(fixture.root, "looks"),
				sessions: join(fixture.root, "sessions"),
				quests: join(fixture.root, "quests"),
				mesh: fixture.root,
			},
			transport: { send: () => undefined },
			seen: new Set<string>(),
			presences: { listed: () => [] },
			ordering: {
				look: async () => {
					looked += 1;
				},
			},
		} as unknown as MeshState;
		const peer = {
			session: "two",
			signature: "TWO222",
			landings: [],
			keepsHome: false,
			landed: () => undefined,
		} as unknown as Peer;

		keepLooksClock(m, peer);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS - 1);
		expect(looked, "not before its tick").toBe(0);
		await vi.advanceTimersByTimeAsync(1);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);

		expect(looked).toBe(2);
	});
});
