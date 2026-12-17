/**
 * A session says in its presence which starter chose its realm, from
 * the word that starter left in its environment, which it takes out of
 * what its own children get; one that only took the realm its shell
 * held says nothing.
 */

import { describe, expect, it } from "vitest";
import { REALM_CHOSEN_MISSHAPEN } from "../../../extensions/mesh-workflow/peer/start-presence.ts";
import { REALM_CHOSEN_VARIABLE } from "../../../lib/mesh/presence-realm.ts";
import { noNode, ownPresence, startSession } from "./support/mesh.ts";

/** The entries a session's log took that say a word was out of shape. */
const misshapenIn = (entries: readonly { type: string; data: unknown }[]) =>
	entries.filter((entry) => entry.type === REALM_CHOSEN_MISSHAPEN);

describe("a session whose starter chose its realm", () => {
	it("says the starter's word, and leaves none for what it starts", async () => {
		const env = { ...noNode(), [REALM_CHOSEN_VARIABLE]: "inoculate" };

		await startSession(env);

		expect(ownPresence()?.realmChosenBy).toBe("inoculate");
		expect(env).not.toHaveProperty(REALM_CHOSEN_VARIABLE);
	});

	it("says the word still after a reload, which finds none in its environment", async () => {
		const env = { ...noNode(), [REALM_CHOSEN_VARIABLE]: "sprout" };
		const { reload } = await startSession(env);

		await reload();

		expect(ownPresence()?.realmChosenBy).toBe("sprout");
	});
});

describe("a session that only took the realm its shell held", () => {
	it("says nothing of who chose it", async () => {
		await startSession(noNode());

		expect(ownPresence()).toBeDefined();
		expect(ownPresence()).not.toHaveProperty("realmChosenBy");
	});

	it("says nothing for a word out of shape, and notes it once in its log", async () => {
		const env = { ...noNode(), [REALM_CHOSEN_VARIABLE]: "The Work Realm" };
		const { entries, reload } = await startSession(env);

		await reload();

		expect(ownPresence()).not.toHaveProperty("realmChosenBy");
		expect(env).not.toHaveProperty(REALM_CHOSEN_VARIABLE);
		expect(misshapenIn(entries)).toEqual([
			{ type: REALM_CHOSEN_MISSHAPEN, data: { said: "The Work Realm" } },
		]);
	});
});
