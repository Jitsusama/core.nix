/**
 * A session's to-dos in its presence: said at once when they change,
 * read back by whoever reads presences, and said still by a session
 * that ended, since what waits on the person still waits.
 */
import { mkdtempSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import { createPresences } from "../../../../lib/mesh/presence.ts";
import type { WaitingItem } from "../../../../lib/mesh/waiting.ts";
import { session, surroundingsAt } from "./support/presences.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-to-dos-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** An item this session raised, as its quest's file keeps it. */
function item(over: Partial<WaitingItem> = {}): WaitingItem {
	return {
		id: "eero-login",
		title: "Log in to eero",
		why: "Only he has the account",
		minutes: 2,
		window: null,
		quest: "QEST-20261025-QCXZEB",
		ready: true,
		doneWhen: { by: "person" },
		owner: { session, address: "QCXZEB" },
		said: 1,
		...over,
	};
}

describe("a session's to-dos in its presence", () => {
	it("are said at once, read back by another reader, and gone once none waits", () => {
		const peer = localPeer(surroundingsAt(root));
		// Read as another process would, from the file.
		const read = () => createPresences(join(root, "presence")).of(session);
		expect(read()).not.toHaveProperty("toDos");

		peer.setToDos([item(), item({ id: "router-look", ready: false })]);
		const said = read()?.toDos;
		peer.setToDos([item({ said: 2 })]);
		const again = read()?.toDos;
		peer.setToDos([]);

		expect(said?.map((one) => [one.id, one.ready, one.said, one.done])).toEqual(
			[
				["eero-login", true, 1, "person"],
				["router-look", false, 1, "person"],
			],
		);
		expect(again?.map((one) => [one.id, one.said])).toEqual([
			["eero-login", 2],
		]);
		expect(read()).not.toHaveProperty("toDos");
	});

	it("are written once where the same are said again, as a clock does each minute", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setToDos([item()]);
		const file = join(root, "presence", `${session}.json`);
		const before = statSync(file, { bigint: true }).mtimeNs;

		peer.setToDos([item()]);
		peer.setToDos([item()]);

		expect(statSync(file, { bigint: true }).mtimeNs).toBe(before);
	});

	it("are said still by a session that ended, with what it last said", () => {
		const at = surroundingsAt(root);
		const peer = localPeer(at);
		peer.setToDos([item()]);

		peer.end();

		const ended = at.presences.of(session);
		expect(ended?.ended, "it ended for good").toBeTypeOf("string");
		expect(ended?.toDos?.map((one) => one.id)).toEqual(["eero-login"]);
	});

	it("ring no bell: a to-do said so is no want, and the session reads as it did", () => {
		const at = surroundingsAt(root);
		const peer = localPeer(at);
		const before = at.presences.of(session)?.state;

		peer.setToDos([item()]);

		expect(at.presences.of(session)).not.toHaveProperty("wants");
		expect(at.presences.of(session)?.state).toBe(before);
	});
});
