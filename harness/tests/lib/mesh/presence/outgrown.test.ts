/**
 * A session's last telling that its work has outgrown one cell, in its
 * presence: said at once, read back by whoever reads presences, kept
 * through a start and once the session ends, since a cell it started
 * may make its hypha after either.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import {
	createPresences,
	presenceFileName,
} from "../../../../lib/mesh/presence.ts";
import { presence, session, surroundingsAt } from "./support/presences.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-outgrown-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const NOON = "2026-12-16T12:00:00.000Z";
const LATER = "2026-12-16T15:30:00.000Z";

/** The session's presence as another process reads it, from its file. */
const read = () => createPresences(join(root, "presence")).of(session);

describe("a session's last telling in its presence", () => {
	it("is said at once and read back by another reader, each time it is told", () => {
		const peer = localPeer(surroundingsAt(root));
		expect(read()).not.toHaveProperty("outgrown");

		peer.setOutgrown(NOON, ["summarizing"]);
		const first = read()?.outgrown;
		peer.setOutgrown(LATER, ["summarizing", "waited-on"]);

		expect(first).toEqual({ toldAt: NOON, signs: ["summarizing"] });
		expect(read()?.outgrown).toEqual({
			toldAt: LATER,
			signs: ["summarizing", "waited-on"],
		});
	});

	it("leaves what stood where a telling is out of shape", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setOutgrown(NOON, ["summarizing"]);

		peer.setOutgrown("noon", ["summarizing"]);
		peer.setOutgrown(LATER, ["tired"]);
		peer.setOutgrown(LATER, []);

		expect(read()?.outgrown).toEqual({ toldAt: NOON, signs: ["summarizing"] });
	});

	// A session is told again only once it has compacted since or gained
	// a sign, so a peer made again is told nothing anew.
	it("is carried by a peer made again, as a start or a reload makes one", () => {
		const at = surroundingsAt(root);
		localPeer(at).setOutgrown(NOON, ["delegating"]);

		localPeer(at);

		expect(read()?.outgrown).toEqual({ toldAt: NOON, signs: ["delegating"] });
	});

	it("is carried by the peer of the session its log rolled over into", () => {
		const at = surroundingsAt(root);
		localPeer({ ...at, session: "the-session-before" }).setOutgrown(NOON, [
			"summarizing",
		]);

		localPeer({ ...at, previous: "the-session-before" });

		expect(read()?.outgrown).toEqual({ toldAt: NOON, signs: ["summarizing"] });
	});

	// A cell it started may make its hypha after it ends.
	it("is still said once the session ends", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setOutgrown(NOON, ["summarizing"]);

		peer.end();

		expect(read(), "its presence is still read").toHaveProperty("ended");
		expect(read()?.outgrown).toEqual({ toldAt: NOON, signs: ["summarizing"] });
	});

	it("stays through whatever else the presence says", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setOutgrown(NOON, ["waited-on"]);

		peer.setBusy(true);
		peer.setPaused(true);

		expect(read()).toMatchObject({
			state: "paused",
			outgrown: { toldAt: NOON, signs: ["waited-on"] },
		});
	});

	// A presence crosses a link whole and any process can write one.
	it("is read from another peer's file only in its own shape", () => {
		mkdirSync(join(root, "presence"), { recursive: true });
		const write = (id: string, outgrown: unknown) =>
			writeFileSync(
				join(root, "presence", presenceFileName(id)),
				JSON.stringify({ ...presence({ session: id }), outgrown }),
			);
		write("told", { toldAt: NOON, signs: ["summarizing"], more: "words" });
		write("torn", { toldAt: "soon", signs: ["summarizing"] });
		const of = (id: string) => createPresences(join(root, "presence")).of(id);

		expect(of("told")?.outgrown).toEqual({
			toldAt: NOON,
			signs: ["summarizing"],
		});
		expect(of("torn"), "still a presence").toMatchObject({ session: "torn" });
		expect(of("torn")).not.toHaveProperty("outgrown");
	});
});
