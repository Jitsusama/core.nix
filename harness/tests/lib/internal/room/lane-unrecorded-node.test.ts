/**
 * What the node says of the sessions that may be the own of a folder
 * no record speaks for: asked of each session a record names for it
 * or with a folder under it, and of each whose id ends as the
 * folder's name does, that it lists or this machine keeps a log of.
 * One that runs, is parked or was carried speaks for the folder, as
 * does one it lists as anything but ended, whatever it says of how
 * that one stands, and one it says nothing of that a handover here
 * marks as carried away; a node, or a handover, that wasn't read is
 * thrown.
 */

import { describe, expect, it } from "vitest";
import type { Standing } from "../../../../lib/core/work/node-stands.ts";
import {
	type NamedHere,
	type NodeAsked,
	nodeSpeaksFor,
} from "../../../../lib/internal/room/lane-unrecorded-node.ts";

const FOLDER = "/room/trees/aaaaaa-1205082752-3b885b54";
/** A session whose id ends as FOLDER's name does, one a record names under it, and one beside. */
const ITS_OWN = "01a24551-25de-7528-af05-ab003b885b54";
const UNDER = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
const OTHER = "01a24551-25de-7528-af05-ab00eba482f1";

/** What a handover says of a session it marks as carried away. */
const LEFT = "a handover on this machine says it was carried from here";

/** The sessions this machine names: no handover marks any unless `more` says. */
const named = (
	below: readonly string[] = [],
	logged: readonly string[] = [],
	more: Partial<NamedHere> = {},
): NamedHere => ({ own: [], below, logged, left: () => undefined, ...more });

/**
 * A node that lists `known`, each as living unless `ended` names
 * it, and says each stands as `stands` has it, with what it was
 * asked of.
 */
function node(
	known: readonly string[] | string,
	stands: Readonly<Record<string, Standing>> | string = {},
	ended: readonly string[] = [],
) {
	const asked: (readonly string[])[] = [];
	const ask: NodeAsked = {
		knows: async () =>
			typeof known === "string"
				? known
				: known.map((id) => ({ id, ended: ended.includes(id) })),
		says: async (ids) => {
			asked.push(ids);
			return typeof stands === "string"
				? stands
				: new Map(Object.entries(stands));
		},
	};
	return { ask, asked };
}

describe("the node, asked of a folder no record speaks for", () => {
	it.each([
		["runs", "runs"],
		["parked", "is parked"],
		["carried", "was carried to another machine"],
	] as const)(
		"speaks for it where a session it knows by the folder's name %s",
		async (stands, how) => {
			const { ask, asked } = node([OTHER, ITS_OWN], { [ITS_OWN]: stands });

			expect(await nodeSpeaksFor(FOLDER, named(), ask)).toBe(
				`the node says session ${ITS_OWN}, whose id ends as its name does, ${how}`,
			);
			expect(asked).toEqual([[ITS_OWN]]);
		},
	);

	it("speaks for it where a session it lists no longer, that this machine keeps a log of by the folder's name, was carried", async () => {
		const { ask, asked } = node([OTHER], { [ITS_OWN]: "carried" });

		expect(await nodeSpeaksFor(FOLDER, named([], [OTHER, ITS_OWN]), ask)).toBe(
			`the node says session ${ITS_OWN}, whose id ends as its name does, was carried to another machine`,
		);
		expect(asked).toEqual([[ITS_OWN]]);
	});

	it("speaks for it where it lists a session by the folder's name as living and says nothing of how it stands, as of one on another machine", async () => {
		const { ask } = node([ITS_OWN], { [ITS_OWN]: "unknown" });

		expect(await nodeSpeaksFor(FOLDER, named(), ask)).toBe(
			`the node lists session ${ITS_OWN}, whose id ends as its name does, as one that hasn't ended`,
		);
	});

	it("speaks for it where it lists as living a session a record names with a folder under it, known by no such name", async () => {
		const { ask } = node([UNDER], { [UNDER]: "unknown" });

		expect(await nodeSpeaksFor(FOLDER, named([UNDER]), ask)).toBe(
			`the node lists session ${UNDER}, which a record names with a folder under it, as one that hasn't ended`,
		);
	});

	it("speaks for it where it lists a session as living and says it ended, as where one realm's node says so of a session another's lists", async () => {
		const { ask } = node([ITS_OWN], { [ITS_OWN]: "ended" });

		expect(await nodeSpeaksFor(FOLDER, named(), ask)).toBe(
			`the node lists session ${ITS_OWN}, whose id ends as its name does, as one that hasn't ended`,
		);
	});

	it("speaks for it where a session a record names for the folder itself is parked, known by no such name", async () => {
		const { ask, asked } = node([], { [OTHER]: "parked" });

		expect(
			await nodeSpeaksFor(FOLDER, named([], [], { own: [OTHER] }), ask),
		).toBe(
			`the node says session ${OTHER}, which a record names for it, is parked`,
		);
		expect(asked).toEqual([[OTHER]]);
	});

	it("speaks for it where a session a record names with a folder under it is parked, though it is known by no such name", async () => {
		const { ask, asked } = node([OTHER], { [UNDER]: "parked" });

		expect(await nodeSpeaksFor(FOLDER, named([UNDER]), ask)).toBe(
			`the node says session ${UNDER}, which a record names with a folder under it, is parked`,
		);
		expect(asked).toEqual([[UNDER]]);
	});

	it("speaks for it where it says nothing of a session this machine keeps a log of, that a handover here marks as carried away", async () => {
		const { ask } = node([OTHER], { [ITS_OWN]: "unknown" });
		const here = named([], [ITS_OWN], {
			left: (id) => (id === ITS_OWN ? LEFT : undefined),
		});

		expect(await nodeSpeaksFor(FOLDER, here, ask)).toBe(
			`the node says nothing of session ${ITS_OWN}, whose id ends as its name does, and ${LEFT}`,
		);
	});

	it("asks no handover of a session it says ended", async () => {
		const { ask } = node([ITS_OWN], { [ITS_OWN]: "ended" }, [ITS_OWN]);
		const here = named([], [], {
			left: () => {
				throw new Error("asked");
			},
		});

		expect(await nodeSpeaksFor(FOLDER, here, ask)).toBeUndefined();
	});

	it("speaks for none where it says each of them ended, one it lists as ended among them", async () => {
		const { ask, asked } = node(
			[ITS_OWN],
			{ [ITS_OWN]: "ended", [UNDER]: "ended" },
			[ITS_OWN],
		);

		expect(await nodeSpeaksFor(FOLDER, named([UNDER]), ask)).toBeUndefined();
		expect(asked).toEqual([[ITS_OWN, UNDER]]);
	});

	it("speaks for none where it says nothing of sessions it doesn't list and no handover marks: one a record names under the folder, and one this machine keeps a log of", async () => {
		const { ask, asked } = node([OTHER], {
			[ITS_OWN]: "unknown",
			[UNDER]: "unknown",
		});

		expect(
			await nodeSpeaksFor(FOLDER, named([UNDER], [ITS_OWN]), ask),
		).toBeUndefined();
		expect(asked).toEqual([[ITS_OWN, UNDER]]);
	});

	it("speaks for none, and is asked how none stands, where no session it lists or this machine logs ends as the folder's name does and no record names one for it or under it", async () => {
		const { ask, asked } = node([OTHER, UNDER]);

		expect(
			await nodeSpeaksFor(FOLDER, named([], [OTHER]), ask),
		).toBeUndefined();
		expect(asked).toEqual([]);
	});

	it("throws why where it didn't say which sessions it knows", async () => {
		const { ask, asked } = node("no node's socket stands on this machine");

		await expect(nodeSpeaksFor(FOLDER, named([UNDER]), ask)).rejects.toThrow(
			"no node's socket stands on this machine",
		);
		expect(asked).toEqual([]);
	});

	it("throws why where it didn't say how they stand", async () => {
		const { ask } = node([ITS_OWN], "the node at /run/x.sock didn't say");

		await expect(nodeSpeaksFor(FOLDER, named(), ask)).rejects.toThrow(
			"the node at /run/x.sock didn't say",
		);
	});

	it("throws where its answer leaves out a session asked of", async () => {
		const { ask } = node([ITS_OWN], {});

		await expect(nodeSpeaksFor(FOLDER, named(), ask)).rejects.toThrow(
			`the node didn't say how session ${ITS_OWN} stands`,
		);
	});

	it("throws where a handover couldn't be read of a session it says nothing of", async () => {
		const { ask } = node([], { [ITS_OWN]: "unknown" });
		const here = named([], [ITS_OWN], {
			left: () => {
				throw new Error("the done file couldn't be read");
			},
		});

		await expect(nodeSpeaksFor(FOLDER, here, ask)).rejects.toThrow(
			"the done file couldn't be read",
		);
	});
});
