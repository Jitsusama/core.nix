/**
 * A look he can answer is known to its session's wants on a machine
 * whose launcher reads the look list, though no want is raised for it
 * there: what judges a run's end must find it, or the line the run
 * ends on is a second row for the one ask.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	countBeside,
	listedSaid,
	standAgain,
} from "../../../extensions/mesh-workflow/look-want.ts";
import {
	forgetWants,
	sessionWants,
} from "../../../lib/internal/session/wants.ts";
import { pointAt } from "../../../lib/mesh/looks/looks.ts";
import { looksAsking, looksBeside } from "../../../lib/mesh/looks/raised.ts";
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

describe("the looks counted beside a session's own", () => {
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
