/**
 * The mesh hears a sealer's ask on pi's bus and answers it from its own
 * presences and this machine's markers: the join between the call that
 * seals and the send, which each side's own cases stand a fake in for.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { onBus } from "../../../extensions/mesh-workflow/peer/bus.ts";
import type { Handing } from "../../../extensions/mesh-workflow/peer/handing.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { writeParked } from "../../../lib/internal/session/park.ts";
import { askSealedParks } from "../../../lib/internal/session/sealed-parks.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";

const SEALED = "QEST-20261216-KESTRL";
const TERN = "01a27d63-0000-7000-8000-0000bbbb0002";
const SKIFF = "01a27d63-0000-7000-8000-0000cccc0003";
const OSPREY = "01a27d63-0000-7000-8000-0000dddd0004";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "wake-sealed-wiring-"));
	// This machine's markers, which a case keeps its own.
	vi.stubEnv("XDG_STATE_HOME", join(dir, "state"));
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(dir, { recursive: true, force: true });
});

const peer = {
	session: "01a27d63-0000-7000-8000-0000aaaa0001",
	signature: "HARBOR",
} as unknown as Peer;

/** A session of this machine's parked on the sealed hypha, as it says. */
const parkedHere = (session: string, signature: string): Presence =>
	({
		session,
		addresses: [signature, session.slice(-8).toUpperCase()],
		quest: SEALED,
		state: "parked",
	}) as unknown as Presence;

/** Its marker, naming the file that wakes it or none. */
function mark(session: string, wake: string): void {
	writeParked({
		session,
		sessionFile: `/logs/${session}.jsonl`,
		cwd: "/src",
		addresses: [session.slice(-8).toUpperCase()],
		quest: SEALED,
		parkedAt: "2026-12-16T13:40:00.000Z",
		pid: 4242,
		wake,
	});
}

/** A mesh as far as the ask reads it, and what it sent. */
function mesh(everyone: Presence[]) {
	const sent: { to: string[]; intent: string }[] = [];
	const m = {
		pi: {
			events: createEventBus(),
			on: () => undefined,
			sendMessage: () => undefined,
		},
		paths: { mesh: dir },
		peer,
		transport: {
			send: (draft: { to: string[]; intent: string }) => {
				sent.push(draft);
				return { id: `m${sent.length}`, ...draft };
			},
		},
		seen: new Set<string>(),
		presences: { all: () => everyone, listed: () => [] },
	} as unknown as MeshState;
	return { m, sent };
}

describe("a sealer's ask on the bus", () => {
	it("is answered by the mesh for one a marker says only a message wakes, and no other", () => {
		mark(TERN, join(dir, "tern.wake"));
		mark(SKIFF, "");
		const { m, sent } = mesh([
			parkedHere(TERN, "TERN"),
			parkedHere(SKIFF, "SKIFF"),
			// No marker: its park ended with an earlier boot.
			parkedHere(OSPREY, "OSPREY"),
		]);
		onBus(m, {} as Handing);

		const said = askSealedParks(m.pi.events, [SEALED], "concluded");

		expect(sent.map((one) => [one.intent, one.to])).toEqual([
			["question", ["@CCCC0003"]],
		]);
		expect(said).toEqual({
			asked: [{ session: SKIFF, name: "SKIFF", hypha: SEALED }],
			refused: [],
		});
		expect([...m.seen], "its own ask is not heard as a peer's").toEqual(["m1"]);
	});
});
