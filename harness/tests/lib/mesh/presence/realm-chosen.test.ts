/**
 * That a session's realm was chosen, and by what, as its presence says
 * it: the word of the starter that named the realm for it, the same
 * through a reload and through every way back into the same session on
 * its machine, another once a later start says its own, and nothing
 * where the session only took the realm its environment already held.
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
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
		expect(said(at), "begun again by hand").toBe("reopen");
	});

	it.each([
		// A host wakes its conversation in the process that parked it.
		["the process that parked it", { pid: 4100, startedAt: 1000 }],
		// A plain pi's park ends its process, and its holder starts another.
		["another process", { pid: 5200, startedAt: 2000 }],
	])("keeps it through a park and a wake in %s", (_, owner) => {
		const at = here();
		localPeer({ ...at, realmChosenBy: "launcher" }).park();
		expect(said(at), "parked").toBe("launcher");

		localPeer({ ...at, owner });
		expect(said(at), "woken").toBe("launcher");

		localPeer({ ...at, owner }).park();
		localPeer({ ...at, owner: { pid: 6300, startedAt: 3000 } });
		expect(said(at), "parked and woken again").toBe("launcher");
	});

	it.each([
		["another process", { pid: 5200, startedAt: 2000 }],
		["a later process given its pid", { pid: 4100, startedAt: 9_000_000 }],
	])("keeps it once %s starts it again in place with no word", (_, owner) => {
		const at = here();
		localPeer({ ...at, realmChosenBy: "launcher" });

		// Its process killed or left, and the same session begun again: a
		// restart in place, a reopen by hand, a newer harness taken.
		localPeer({ ...at, owner });

		expect(said(at)).toBe("launcher");
	});

	it("keeps it once a session that ended is taken up again with no word", () => {
		const at = here();
		localPeer({ ...at, realmChosenBy: "launcher" }).end();

		// A plain pi switched away from it and now back.
		localPeer(at);

		expect(said(at)).toBe("launcher");
	});

	it("says the new start's word once a session that ended is begun anew with one", () => {
		const at = here();
		localPeer({ ...at, realmChosenBy: "launcher" }).end();

		localPeer({
			...at,
			owner: { pid: 5200, startedAt: 2000 },
			realmChosenBy: "reopen",
		});

		expect(said(at)).toBe("reopen");
	});

	it("keeps it where the machine names no process", () => {
		const { owner: _, ...at } = here();
		localPeer({ ...at, realmChosenBy: "inoculate" });

		localPeer(at);

		expect(at.presences.of(session)?.realmChosenBy).toBe("inoculate");
	});

	it("hands another session's start nothing", () => {
		const at = here();
		localPeer({ ...at, realmChosenBy: "launcher" });
		const other = "02b26a4b-3366-7574-8a1a-b0b735c136ff";

		// A spawn, a sprout or a launcher's window starts a session of
		// its own, beside one whose presence says the word.
		localPeer({ ...at, session: other, owner: { pid: 5200, startedAt: 2000 } });

		expect(at.presences.of(other)?.realmChosenBy).toBeUndefined();
		expect(said(at), "the one beside it").toBe("launcher");
	});

	it("hands on nothing from the session its log rolled over from, once another process holds it", () => {
		const at = here();
		localPeer({ ...at, session: "s-rolled", realmChosenBy: "launcher" });

		localPeer({
			...at,
			owner: { pid: 5200, startedAt: 2000 },
			previous: "s-rolled",
		});

		expect(said(at)).toBeUndefined();
	});

	it("hands on nothing from a presence its node wrote of it on another machine", () => {
		const at = here();
		// Carried away, the session's presence here is the node's word of
		// what it says there, and a carry back starts it with none.
		at.presences.publish(
			presence({ session, machine: "kestrel", realmChosenBy: "launcher" }),
		);

		localPeer(at);

		expect(said(at)).toBeUndefined();
	});

	it.each([
		["a realm's name with a capital", "Work"],
		["two words", "the launcher"],
		["a count", 1],
	])(
		"hands on nothing from its own presence where the word there is %s",
		(_, word) => {
			const at = here();
			mkdirSync(join(root(), "presence"), { recursive: true });
			writeFileSync(
				join(root(), "presence", `${session}.json`),
				JSON.stringify({ ...presence({ session }), realmChosenBy: word }),
			);

			localPeer({ ...at, owner: { pid: 5200, startedAt: 2000 } });

			expect(said(at)).toBeUndefined();
			expect(kept()).not.toHaveProperty("realmChosenBy");
		},
	);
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
