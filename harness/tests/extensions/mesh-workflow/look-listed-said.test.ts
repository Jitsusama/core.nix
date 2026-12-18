/**
 * A look he can answer is known to its session's wants on a machine
 * whose launcher reads the look list, though no want is raised for it
 * there: what judges a run's end must find it, or the line the run
 * ends on is a second row for the one ask.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	countBeside,
	forgetLookEnder,
	listedSaid,
	standAgain,
} from "../../../extensions/mesh-workflow/look-want.ts";
import { LOOKS_CHECK_MS } from "../../../extensions/mesh-workflow/peer/looks.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { keepLooksClock } from "../../../extensions/mesh-workflow/peer/start-looks.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	forgetWants,
	sessionWants,
} from "../../../lib/internal/session/wants.ts";
import {
	clearLook,
	type Look,
	pointAt,
} from "../../../lib/mesh/looks/looks.ts";
import {
	looksAsking,
	looksBeside,
	onLookLeft,
} from "../../../lib/mesh/looks/raised.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import { bound, lookAt } from "./support/looks.ts";
import { fixture, onQuest, startSession } from "./support/mesh.ts";

const PAGE = "https://example.test/switch";
const choices = [
	{ value: "Enforce It", label: "Enforce It" },
	{ value: "Not Yet", label: "Not Yet" },
];

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "look-listed-"));
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
	rmSync(dir, { recursive: true, force: true });
});

describe("a look laid where a launcher reads the list", () => {
	it("is kept as asking on its session's wants, with no want raised, and said as on their list", () => {
		const { wants, heard } = bound();

		const said = listedSaid(lookAt(PAGE, { choices }), wants);

		expect(said).toBe("On the person's look list: The room's page.");
		expect(heard, "the list is its row").toEqual([]);
		expect(looksAsking(wants).map((one) => one.look.target)).toEqual([PAGE]);
	});

	it("is kept as laid by a run, so the line that run ends on is the look's ask", () => {
		const { wants } = bound();
		const before = Date.now();

		listedSaid(lookAt(PAGE, { choices }), wants);

		expect(looksAsking(wants)[0]?.at).toBeGreaterThanOrEqual(before);
	});

	it("is not kept where it asks nothing back", () => {
		const { wants } = bound();

		listedSaid(lookAt(PAGE), wants);

		expect(looksAsking(wants)).toEqual([]);
	});
});

describe("show_person on a machine whose launcher reads the list", () => {
	/** The session's show_person, its looks kept in the fixture's folder. */
	async function shown() {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		onQuest();
		fixture.paths = { ...fixture.paths, looks: join(fixture.root, "looks") };
		forgetWants();
		const { tools } = await startSession();
		return tools.get("show_person");
	}

	it("keeps a look with choices as asking on the session that laid it", async () => {
		const tool = await shown();

		await tool?.execute("call-s", {
			kind: "page",
			target: PAGE,
			title: "The switch",
			happened: "The dry run passed on both machines.",
			matters: "I'd choose Enforce It: nothing else waits on it.",
			act: "Pick One",
			choices: ["Enforce It", "Not Yet"],
			follows: ["It is enforced tonight.", "It waits for your word."],
		});

		expect(looksAsking(sessionWants()).map((one) => one.look.target)).toEqual([
			PAGE,
		]);
		forgetWants();
	});

	// KP0L6A's words of 16 December 2026, letter for letter: the row
	// of a question folded under a look goes, and its choice with it.
	it("tells a session filling `matters` to say which choice it would take", async () => {
		const tool = (await shown()) as
			| {
					parameters?: {
						properties?: Record<string, { description?: string }>;
					};
			  }
			| undefined;

		expect(tool?.parameters?.properties?.matters?.description).toMatch(
			/ Where its choices ask a decision, say here which you would choose and why, within the 200 characters\.$/,
		);
	});
});

describe("a start holding its session's looks again", () => {
	it("keeps them as asking, raising no want, where a launcher reads the list", () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		const { wants, heard, tell } = bound();

		standAgain([lookAt(PAGE, { choices })], tell, wants);

		expect(heard).toEqual([]);
		const [kept] = looksAsking(wants);
		expect(kept?.look.target).toBe(PAGE);
		expect(kept?.at, "no run laid it").toBeUndefined();
	});

	it("raises them as wants where looks cross, as before", () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", join(dir, "worker.sock"));
		const { wants, heard, tell } = bound();

		standAgain([lookAt(PAGE, { choices })], tell, wants);

		expect(heard.map((one) => one.kind)).toEqual(["approval"]);
	});
});

/** A look with two choices, as a session points at it. */
const asked = {
	kind: "page" as const,
	title: "The switch",
	why: "",
	ask: "",
	happened: "The dry run passed.",
	matters: "The switch is ready to enforce.",
	act: "Pick One",
	choices: ["Enforce It", "Not Yet"],
	follows: ["It is enforced tonight.", "It waits."],
};

describe("the looks clock of a session whose launcher reads the list", () => {
	const S1 = "listed-s1";
	const mine = { session: S1 };

	/** The clock of session S1 over `dir`, and what its wants keep and hear. */
	function clocked() {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		const pi = { events: createEventBus(), on: () => 0, sendMessage: () => 0 };
		const peer = { session: S1, setLooks: () => undefined } as unknown as Peer;
		const paths = { looks: dir, sessions: `${dir}/s`, quests: `${dir}/q` };
		const held = {
			pi,
			paths,
			peer,
			presences: { listed: () => [], all: () => [] },
		};
		const m = held as unknown as MeshState;
		const left: (string | undefined)[] = [];
		withSession(S1, () => {
			forgetWants();
			onLookLeft(sessionWants(), (look) => left.push(look?.target));
		});
		const clock = keepLooksClock(m, peer);
		const tick = async () => {
			await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
			vi.useRealTimers();
			await clock.kept();
		};
		const asking = () =>
			withSession(S1, () =>
				looksAsking(sessionWants()).map((one) => one.look.target),
			);
		const ends = () => {
			clearInterval(m.looksClock);
			withSession(S1, () => {
				forgetWants();
				forgetLookEnder();
			});
		};
		return { clock, tick, asking, left, ends };
	}

	it("keeps as asking, at its start, the session's looks that stand", async () => {
		pointAt(dir, { ...asked, target: PAGE }, mine);
		const { clock, asking, left, ends } = clocked();

		await clock.first;

		expect(asking()).toEqual([PAGE]);
		expect(left, "told once its looks stand again").toEqual([undefined]);
		ends();
	});

	it("lets go, at its tick, of a look that left their list unanswered", async () => {
		vi.useFakeTimers();
		const { clock, tick, asking, left, ends } = clocked();
		await clock.first;
		const look = pointAt(dir, { ...asked, target: PAGE }, mine);
		withSession(S1, () => listedSaid(look));
		clearLook(dir, look.id);

		await tick();

		expect(asking()).toEqual([]);
		expect(left.at(-1)).toBe(PAGE);
		ends();
	});

	// Another session of the hypha, or a parked question, points at the
	// same record: another ask, of which nothing told this session.
	it("lets go, at its tick, of a look whose record was pointed at again by another road", async () => {
		vi.useFakeTimers();
		const { clock, tick, asking, left, ends } = clocked();
		await clock.first;
		const look = pointAt(dir, { ...asked, target: PAGE }, mine);
		withSession(S1, () => listedSaid(look));
		const again: Look = pointAt(dir, { ...asked, target: PAGE }, mine);

		await tick();

		expect(again.id, "the same record").toBe(look.id);
		expect(left.at(-1), "the first showing is gone").toBe(PAGE);
		expect(asking(), "the second is kept, laid by no run").toEqual([PAGE]);
		ends();
	});

	it("keeps at a tick the looks a start could not read", async () => {
		vi.useFakeTimers();
		const { clock, tick, asking, ends } = clocked();
		await clock.first;
		pointAt(dir, { ...asked, target: PAGE }, mine);

		await tick();

		expect(asking()).toEqual([PAGE]);
		ends();
	});
});

describe("the looks counted beside a session's own", () => {
	it("are those in the folder that ask, laid by another session of its hypha", () => {
		const { wants } = bound();
		const other = { session: "s2", address: "S2S2S2", quest: "Q1" };
		pointAt(dir, { ...asked, target: PAGE }, other);
		pointAt(dir, { ...asked, target: `${PAGE}/2` }, { ...other, quest: "Q2" });
		pointAt(
			dir,
			{ ...asked, target: `${PAGE}/3` },
			{ session: "s1", address: "S1S1S1", quest: "Q1" },
		);

		countBeside(dir, () => ({ session: "s1", quest: "Q1" }), wants);

		expect(looksBeside(wants)).toBe(1);
	});

	it("are none where nothing counts them", () => {
		expect(looksBeside(bound().wants)).toBe(0);
	});
});
