/**
 * That a session's realm was chosen, and by what, as its presence says
 * it: the word of the starter that named the realm for this run, the
 * same through a reload, read afresh by each new run, and nothing where
 * the session only took the realm its environment already held.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import { presenceFrom } from "../../../../lib/mesh/presence.ts";
import {
	REALM_CHOSEN_VARIABLE,
	realmChosenSaid,
	realmHandedOn,
	takeRealmChosen,
} from "../../../../lib/mesh/presence-realm.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { presence, session, surroundingsAt } from "./support/presences.ts";

const root = scratchFolder("mesh-realm-chosen-");

/** An environment as a session holds its own, which a take changes. */
const environment = (values: Record<string, string>) => {
	const held = new Map(Object.entries(values));
	return {
		get: (name: string) => held.get(name),
		delete: (name: string) => {
			held.delete(name);
		},
		holds: (name: string) => held.has(name),
	};
};

describe("that its realm was chosen, as this session's peer says it", () => {
	const here = () => ({
		...surroundingsAt(root()),
		owner: { pid: 4100, startedAt: 1000 },
	});
	const said = (at: ReturnType<typeof here>) =>
		at.presences.of(session)?.realmChosenBy;
	/** The presence file as a node reads it, not read back through presence. */
	const kept = (): Record<string, unknown> =>
		JSON.parse(
			readFileSync(join(root(), "presence", `${session}.json`), "utf8"),
		);

	it("says the starter that chose it", () => {
		const at = { ...here(), realmChosenBy: "inoculate" };

		localPeer(at);

		expect(said(at)).toBe("inoculate");
		expect(kept().realmChosenBy).toBe("inoculate");
	});

	it("says nothing where it only took the realm its environment held", () => {
		const at = here();

		localPeer(at);

		expect(said(at)).toBeUndefined();
		expect(kept()).not.toHaveProperty("realmChosenBy");
	});

	it("says the same at every later write", () => {
		const at = { ...here(), realmChosenBy: "sprout" };
		const peer = localPeer(at);

		peer.setBusy(true);
		expect(said(at), "busy").toBe("sprout");

		peer.setBusy(false);
		expect(said(at), "at rest").toBe("sprout");
	});

	it("keeps what it said through a reload, whose environment no longer holds the word", () => {
		const at = here();
		localPeer({ ...at, realmChosenBy: "inoculate" });

		// A reload makes its peer anew in the process that ran it, after
		// the start took the word out of its environment.
		localPeer(at);

		expect(said(at)).toBe("inoculate");
	});

	it("keeps it through a log rolled over in its own process", () => {
		const at = here();
		localPeer({ ...at, session: "s-rolled", realmChosenBy: "carry" });

		localPeer({ ...at, previous: "s-rolled" });

		expect(said(at)).toBe("carry");
	});

	it.each([
		["another process", { pid: 5200, startedAt: 2000 }],
		["a later process given its pid", { pid: 4100, startedAt: 9_000_000 }],
	])("says what its new start chose once %s takes it up", (_, owner) => {
		const at = here();
		localPeer({ ...at, realmChosenBy: "inoculate" });

		localPeer({ ...at, owner, realmChosenBy: "reopen" });
		expect(said(at), "chosen anew").toBe("reopen");

		localPeer({ ...at, owner: { pid: 6300, startedAt: 3000 } });
		expect(said(at), "begun again by hand").toBeUndefined();
	});

	it("says nothing once it starts again after a park with no word of its own", () => {
		const at = here();
		localPeer({ ...at, realmChosenBy: "inoculate" }).park();
		expect(said(at), "parked").toBe("inoculate");

		// A host wakes its conversation in the process that parked it.
		localPeer(at);

		expect(said(at)).toBeUndefined();
	});

	it("says nothing once a session that ended is taken up again in its process", () => {
		const at = here();
		localPeer({ ...at, realmChosenBy: "inoculate" }).end();

		// A plain pi switched away from it and now back: the starter chose
		// the realm for the session it started, once.
		localPeer(at);

		expect(said(at)).toBeUndefined();
	});

	it("reads each start afresh where the machine names no process", () => {
		const { owner: _, ...at } = here();
		localPeer({ ...at, realmChosenBy: "inoculate" });

		localPeer(at);

		expect(at.presences.of(session)?.realmChosenBy).toBeUndefined();
	});
});

describe("that a realm was chosen, as a presence read from disk says it", () => {
	it("is kept as it was said", () => {
		const read = presenceFrom(presence({ realmChosenBy: "launcher" }));

		expect(read?.realmChosenBy).toBe("launcher");
	});

	it.each([
		["empty", ""],
		["a realm's name with a capital", "Work"],
		["two words", "the launcher"],
		["longer than a word may be", `a${"b".repeat(32)}`],
		["a count", 1],
		["a yes", true],
	])("is left out where it is %s", (_, value) => {
		expect(realmChosenSaid({ realmChosenBy: value })).toEqual({});
	});
});

describe("the word a starter left in a session's environment", () => {
	it("is taken once, and out of what the session hands its children", () => {
		const env = environment({ [REALM_CHOSEN_VARIABLE]: "inoculate" });

		expect(takeRealmChosen(env)).toBe("inoculate");
		expect(env.holds(REALM_CHOSEN_VARIABLE), "left for a child").toBe(false);
		expect(takeRealmChosen(env), "taken again").toBeUndefined();
	});

	it("is nothing where no starter left one", () => {
		expect(takeRealmChosen(environment({}))).toBeUndefined();
	});

	it("reads a word out of shape as none, says it once and passes none on", () => {
		const env = environment({ [REALM_CHOSEN_VARIABLE]: "Work realm" });
		const misshapen: string[] = [];
		const told = (word: string) => misshapen.push(word);

		expect(takeRealmChosen(env, told)).toBeUndefined();
		expect(takeRealmChosen(env, told)).toBeUndefined();

		expect(misshapen).toEqual(["Work realm"]);
		expect(env.holds(REALM_CHOSEN_VARIABLE), "left for a child").toBe(false);
	});
});

describe("what a starter hands the session it starts", () => {
	it("is its own word, where its own session's realm was chosen", () => {
		expect(realmHandedOn("inoculate", { realmChosenBy: "launcher" })).toEqual({
			[REALM_CHOSEN_VARIABLE]: "inoculate",
		});
	});

	it.each([
		["its own session only took its realm", {}],
		["its own session has no presence", undefined],
	])("is nothing where %s", (_, own) => {
		expect(realmHandedOn("inoculate", own)).toEqual({});
	});
});
