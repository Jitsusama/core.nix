import { describe, expect, it } from "vitest";
import {
	HIDDEN_ENTRY,
	hiddenAtHead,
} from "../../../../lib/internal/cache/head-hidden.ts";
import { type FakePi, fakePi } from "../../../support/fake-pi.ts";

/**
 * The declarations a session's requests leave out are the ones its
 * head left out when the session first ran this code, kept in its log,
 * whatever the code a later restart loads would leave out: a name
 * hidden or shown at the head of a running session's request moves
 * every tool after it, and the provider writes the whole request again.
 */

/** A session's context, as far as a start reads its log. */
function logged(entries: readonly unknown[]) {
	return { sessionManager: { getEntries: () => entries } };
}

/** Start a session on `pi` whose log holds `entries`. */
async function start(pi: FakePi, entries: readonly unknown[]): Promise<void> {
	for (const handler of pi.recorded.handlers.get("session_start") ?? [])
		await handler(
			{ type: "session_start", reason: "startup" },
			logged(entries),
		);
}

/** The entry a session that hid `names` for `owner` wrote to its log. */
function pinned(owner: string, names: readonly string[]) {
	return { type: "custom", customType: HIDDEN_ENTRY, data: { owner, names } };
}

describe("the declarations a session's head leaves out", () => {
	it("are the code's own for a session that kept none, and kept", async () => {
		const pi = fakePi();
		const hidden = hiddenAtHead(pi, "hypha", ["quest"]);

		await start(pi, []);

		expect(hidden()).toEqual(["quest"]);
		expect(pi.recorded.entries).toEqual([
			{ customType: HIDDEN_ENTRY, data: { owner: "hypha", names: ["quest"] } },
		]);
	});

	it("stay as the session kept them when the code names others", async () => {
		const pi = fakePi();
		const hidden = hiddenAtHead(pi, "hypha", ["quest", "errand"]);

		await start(pi, [pinned("hypha", ["quest"])]);

		expect(hidden(), "a restart hides no name the head declared").toEqual([
			"quest",
		]);
		expect(pi.recorded.entries, "and writes nothing more").toEqual([]);
	});

	it("stay hidden when the code shows them again", async () => {
		const pi = fakePi();
		const hidden = hiddenAtHead(pi, "hypha", []);

		await start(pi, [pinned("hypha", ["quest"])]);

		expect(hidden(), "a restart shows no name the head left out").toEqual([
			"quest",
		]);
	});

	it("are the last the session kept", async () => {
		const pi = fakePi();
		const hidden = hiddenAtHead(pi, "hypha", []);

		await start(pi, [pinned("hypha", ["quest"]), pinned("hypha", ["errand"])]);

		expect(hidden()).toEqual(["errand"]);
	});

	it("are each owner's own", async () => {
		const pi = fakePi();
		const hidden = hiddenAtHead(pi, "hypha", ["quest"]);

		await start(pi, [pinned("another", ["errand"])]);

		expect(hidden()).toEqual(["quest"]);
		expect(pi.recorded.entries).toHaveLength(1);
	});

	it.each([
		["no names", { owner: "hypha" }],
		["names that are no list", { owner: "hypha", names: "quest" }],
		["a name that is no word", { owner: "hypha", names: ["quest", 4] }],
		["nothing", undefined],
	])("pass by an entry holding %s", async (_what, data) => {
		const pi = fakePi();
		const hidden = hiddenAtHead(pi, "hypha", ["quest"]);

		await start(pi, [{ type: "custom", customType: HIDDEN_ENTRY, data }]);

		expect(hidden()).toEqual(["quest"]);
		expect(pi.recorded.entries).toHaveLength(1);
	});

	it("are the code's own before any session starts, and not kept", () => {
		const pi = fakePi();
		const hidden = hiddenAtHead(pi, "hypha", ["quest"]);

		expect(hidden()).toEqual(["quest"]);
		expect(pi.recorded.entries).toEqual([]);
	});

	it("are read again as another session starts", async () => {
		const pi = fakePi();
		const hidden = hiddenAtHead(pi, "hypha", ["quest"]);

		await start(pi, [pinned("hypha", [])]);
		await start(pi, [pinned("hypha", ["errand"])]);

		expect(hidden()).toEqual(["errand"]);
	});

	it("are no earlier session's for one that kept none", async () => {
		const pi = fakePi();
		const hidden = hiddenAtHead(pi, "hypha", ["quest"]);

		await start(pi, [pinned("hypha", [])]);
		await start(pi, []);

		expect(hidden(), "the code's own, not the session's before it").toEqual([
			"quest",
		]);
		expect(pi.recorded.entries).toEqual([
			{ customType: HIDDEN_ENTRY, data: { owner: "hypha", names: ["quest"] } },
		]);
	});

	it("are the code's own where the log takes no entry, and the start goes on", async () => {
		const pi = fakePi();
		pi.appendEntry = () => {
			throw new Error("the log takes no entry");
		};
		const hidden = hiddenAtHead(pi, "hypha", ["quest"]);

		await start(pi, []);

		expect(hidden()).toEqual(["quest"]);
	});
});
