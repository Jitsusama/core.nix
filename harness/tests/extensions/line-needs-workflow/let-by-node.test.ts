/**
 * Whether a session may keep a carried line typed on its own machine:
 * which machines ask their node at all, how often a node that says
 * nothing yet is asked again, and what each answer comes to.
 */

import { describe, expect, it } from "vitest";
import {
	keptUnasked,
	letByNode,
	MARK_ASKED_EVERY_MS,
	MARK_ASKS,
} from "../../../extensions/line-needs-workflow/let-by-node.ts";
import type { MayLeave } from "../../../lib/mesh/may-leave.ts";

const MESSAGE = "1797501456143-0SPR3Y-1-a98515d7";

/** A node that answers `said` in turn, then its last answer for good. */
function node(...said: MayLeave[]) {
	const asked: string[] = [];
	const waited: number[] = [];
	return {
		asked,
		waited,
		ports: {
			ask: async (message: string) => {
				asked.push(message);
				return said[Math.min(asked.length, said.length) - 1] ?? "unsaid";
			},
			wait: async (ms: number) => {
				waited.push(ms);
			},
		},
	};
}

describe("which machines keep a line typed there with no node asked", () => {
	const none = { settings: { off: false } };
	const listed = { settings: { off: false, realms: ["tern"] } };

	it("is a room whose config lists no realm, where a node judges nothing it holds", () => {
		expect(keptUnasked(none, true), "kept with no node asked").toBe(true);
	});

	it.each([
		["a machine whose config lists realms, room or not", listed, true],
		["a machine whose config lists realms", listed, false],
		["a machine that is no room and lists none", none, false],
		["a room whose config can't be read", { unread: "no JSON" }, true],
	])("is not %s", (_what, settled, room) => {
		expect(keptUnasked(settled, room), "kept with no node asked").toBe(false);
	});
});

describe("a carried line typed on this machine, asked of its node", () => {
	it("may be kept where the node says its message may leave", async () => {
		const { ports, asked, waited } = node("leaves");

		expect(await letByNode(MESSAGE, ports)).toEqual({ kept: true });
		expect(asked).toEqual([MESSAGE]);
		expect(waited).toEqual([]);
	});

	it("is kept by nothing where the node marked its message as staying, and is not asked of again", async () => {
		const { ports, asked } = node("stays");

		expect(await letByNode(MESSAGE, ports)).toEqual({
			kept: false,
			again: false,
			why: "this machine's node marked its message as staying here",
		});
		expect(asked).toEqual([MESSAGE]);
	});

	it("is asked of again where the node has judged nothing yet, and kept once it says it may leave", async () => {
		const { ports, asked, waited } = node("unsaid", "unsaid", "leaves");

		expect(await letByNode(MESSAGE, ports)).toEqual({ kept: true });
		expect(asked).toHaveLength(3);
		expect(waited).toEqual([MARK_ASKED_EVERY_MS, MARK_ASKED_EVERY_MS]);
	});

	it("is kept by nothing where the node never says, and may be asked of when it is next read", async () => {
		const { ports, asked, waited } = node("unsaid");

		expect(await letByNode(MESSAGE, ports)).toEqual({
			kept: false,
			again: true,
			why: "this machine's node said nothing of whether its message may leave",
		});
		expect(asked).toHaveLength(MARK_ASKS);
		expect(waited).toHaveLength(MARK_ASKS - 1);
	});

	it("is kept by nothing, with no node asked, where the mesh names no message it came in", async () => {
		const { ports, asked } = node("leaves");

		expect(await letByNode(undefined, ports)).toEqual({
			kept: false,
			again: false,
			why: "the mesh named no message it came in, so no node could be asked whether it may leave",
		});
		expect(asked).toEqual([]);
	});
});
