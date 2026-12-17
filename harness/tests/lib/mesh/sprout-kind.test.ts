/**
 * What a start's kind of work chooses for it: its role named as the
 * model, only where the machine the start lands on says a start there
 * takes one, since a pi from before roles ends at once on such a
 * model.
 */

import { describe, expect, it } from "vitest";
import {
	kindChose,
	kindRefused,
	modelOfKind,
	type StartSaid,
	startsTakeRole,
	tookNoModel,
} from "../../../lib/mesh/sprout-kind.ts";

const NOON = Date.parse("2026-12-17T12:00:00Z");
const MINUTE = 60_000;

/** A time as a presence says one. */
const iso = (at: number) => new Date(at).toISOString();

/** A living session's presence on `machine`, its code loaded at `loaded`. */
function session(
	machine: string | undefined,
	loaded: number,
	more: Partial<NonNullable<StartSaid["code"]>> = {},
	state: StartSaid["state"] = "listening",
): StartSaid {
	return {
		state,
		...(machine === undefined ? {} : { machine }),
		code: { runs: "aaaa", since: iso(loaded), loaded: iso(loaded), ...more },
	};
}

const takes = { takes: ["role"] };

describe("whether a start on a machine takes a role", () => {
	it("goes by the session there whose code was loaded last", () => {
		const newer = [
			session("kestrel", NOON - 90 * MINUTE),
			session("kestrel", NOON - 5 * MINUTE, takes),
		];
		const older = [
			session("kestrel", NOON - 90 * MINUTE, takes),
			session("kestrel", NOON - 5 * MINUTE),
		];

		expect(startsTakeRole(newer, "kestrel", "skiff"), "newest says it").toBe(
			true,
		);
		expect(
			startsTakeRole(older, "kestrel", "skiff"),
			"newest is from before it",
		).toBe(false);
	});

	it("reads a session with no machine named as one on this machine", () => {
		const presences = [
			session(undefined, NOON, takes),
			session("kestrel", NOON),
		];

		expect(startsTakeRole(presences, "skiff", "skiff"), "here").toBe(true);
		expect(startsTakeRole(presences, "kestrel", "skiff"), "elsewhere").toBe(
			false,
		);
	});

	it("says no for a machine none of whose sessions says what it runs", () => {
		const stub: StartSaid = { state: "listening", machine: "osprey" };

		expect(startsTakeRole([stub], "osprey", "skiff"), "a stub alone").toBe(
			false,
		);
		expect(startsTakeRole([], "osprey", "skiff"), "no session").toBe(false);
	});

	// A parked session runs nothing, and one that waits on its install
	// or cannot follow it may run a tree no start there loads.
	it.each([
		["parked", session("kestrel", NOON, takes, "parked")],
		[
			"waiting on its install",
			session("kestrel", NOON, { ...takes, follow: "waiting" }),
		],
		[
			"unable to follow its install",
			session("kestrel", NOON, { ...takes, follow: "cannot" }),
		],
	] as const)("passes over a session %s", (_which, passed) => {
		const before = session("kestrel", NOON - 30 * MINUTE);

		expect(
			startsTakeRole([before, passed], "kestrel", "skiff"),
			"the session that counts is the one before it",
		).toBe(false);
	});

	it("counts a session that follows its install", () => {
		const following = session("kestrel", NOON, {
			...takes,
			follow: "following",
		});

		expect(
			startsTakeRole([following], "kestrel", "skiff"),
			"a following session's word",
		).toBe(true);
	});

	it("reads a session relayed through a link as on the machine it came from", () => {
		const relayed: StartSaid = {
			...session("kestrel", NOON, takes),
			relayedFrom: "tern",
		};

		expect(startsTakeRole([relayed], "tern", "skiff"), "its own").toBe(true);
		expect(startsTakeRole([relayed], "kestrel", "skiff"), "the link").toBe(
			false,
		);
	});
});

describe("what a kind chooses for a start", () => {
	const yes = async () => true;
	const no = async () => false;

	it("names the kind's role as the model where the machine takes one", async () => {
		const chose = await kindChose(
			"study",
			{ machine: "kestrel", here: "skiff" },
			yes,
		);

		expect(chose.model, "the model").toBe("role/build");
		expect(chose.said, "what the answer says").toBe(
			"Its kind, study, went as role/build: it runs on what the table of kestrel names for that kind of work.",
		);
	});

	it("asks of the machine the start lands on, and no other", async () => {
		const asked: string[] = [];
		await kindChose(
			"find",
			{ machine: "kestrel", here: "skiff" },
			async (on) => {
				asked.push(on);
				return true;
			},
		);

		expect(asked, "the machines asked of").toEqual(["kestrel"]);
	});

	it("names no model where the machine says no start there takes one, and says why", async () => {
		const chose = await kindChose(
			"find",
			{ machine: "skiff", here: "skiff" },
			no,
		);

		expect(chose.model, "the model").toBeUndefined();
		expect(chose.said, "what the answer says").toBe(
			"Its kind, find, chose no model: no session on this machine says a start there takes a kind yet, and a pi from before one ends at once on role/find, so it runs on what this machine starts a session on.",
		);
	});

	it("names no model where nothing can say what a machine takes", async () => {
		const chose = await kindChose(
			"find",
			{ machine: "kestrel", here: "skiff" },
			undefined,
		);

		expect(chose.model, "the model").toBeUndefined();
	});

	it("names no model where the node places the start, and says how to have one", async () => {
		let asked = false;
		const chose = await kindChose("watch", { here: "skiff" }, async () => {
			asked = true;
			return true;
		});

		expect(chose.model, "the model").toBeUndefined();
		expect(asked, "whether any machine was asked of").toBe(false);
		expect(chose.said, "what the answer says").toContain(
			"Name a machine to have the kind choose.",
		);
	});

	it("folds each kind as its role", () => {
		expect(modelOfKind("chore"), "a chore").toBe("role/config");
		expect(modelOfKind("lead"), "leading").toBe("role/lead");
	});
});

describe("a start that names no kind of work", () => {
	it("is refused with the kinds there are and the call that works", () => {
		expect(kindRefused(undefined, "mesh_sprout"), "none said").toBe(
			"this call names no kind of work, and the kind chooses what the new session runs on. Call mesh_sprout again as it was, with kind set to one of build, study, find, lead, chore, report, list, watch.",
		);
		expect(kindRefused("config", "mesh_sprout"), "a role's own word").toMatch(
			/^this call names a kind that is none, .* kind set to one of build, /u,
		);
	});

	it("is taken where it names one", () => {
		expect(kindRefused("chore", "mesh_sprout")).toBeUndefined();
	});
});

describe("a mycelium from before a sprout named a model", () => {
	const refusal = "error: unexpected argument '--model' found";

	it("is told by its parser's refusal, which began nothing", () => {
		expect(tookNoModel({ ok: false, reason: refusal }), "its refusal").toBe(
			true,
		);
		expect(
			tookNoModel({ ok: false, reason: "no machine takes it" }),
			"another refusal",
		).toBe(false);
	});

	it("is never read into a start that may have begun", () => {
		expect(
			tookNoModel({ ok: false, reason: refusal, mayLand: true }),
			"a start that may have begun",
		).toBe(false);
	});
});
