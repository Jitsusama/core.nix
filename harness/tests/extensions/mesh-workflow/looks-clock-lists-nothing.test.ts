/**
 * The looks' clock, off a room, reads the seats' word at each tick
 * from the presences its pi already keeps: a plain pi lists the folder
 * once a minute, at its minute's look, and not a second time here.
 */

import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { LOOKS_CHECK_MS } from "../../../extensions/mesh-workflow/peer/looks.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { keepLooksClock } from "../../../extensions/mesh-workflow/peer/start-looks.ts";
import { installHost } from "../../../lib/core/session/index.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { fixture } from "./support/mesh.ts";

let socket: string | undefined;

beforeEach(() => {
	// A machine a person sits at names no worker socket.
	socket = process.env[WORKER_SOCKET_VARIABLE];
	delete process.env[WORKER_SOCKET_VARIABLE];
	vi.useFakeTimers();
});

afterEach(() => {
	vi.useRealTimers();
	if (socket !== undefined) process.env[WORKER_SOCKET_VARIABLE] = socket;
});

/** A session whose clock counts how its presences are asked for. */
function ticking() {
	const asked = { listed: 0, all: 0 };
	const m = {
		pi: {
			events: createEventBus(),
			on: () => undefined,
			sendMessage: () => undefined,
			exec: async () => ({ code: 1, stdout: "", stderr: "", killed: false }),
		},
		paths: {
			looks: join(fixture.root, "looks"),
			sessions: join(fixture.root, "sessions"),
			quests: join(fixture.root, "quests"),
			mesh: fixture.root,
		},
		transport: { send: () => undefined },
		seen: new Set<string>(),
		presences: {
			listed: () => {
				asked.listed += 1;
				return [];
			},
			all: () => {
				asked.all += 1;
				return [];
			},
		},
	} as unknown as MeshState;
	const peer = {
		session: "two",
		signature: "TWO222",
		landings: [],
		keepsHome: false,
		landed: () => undefined,
	} as unknown as Peer;
	const tick = async () => {
		keepLooksClock(m, peer);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);
	};
	return { asked, tick };
}

describe("the looks' clock reading the seats' word", () => {
	it("lists no presence off the thread in a plain pi, and asks what is kept at each tick", async () => {
		const { asked, tick } = ticking();

		await tick();

		expect(asked).toEqual({ listed: 0, all: 2 });
	});

	it("asks a host's mirror off the thread, as it did", async () => {
		const leave = installHost({} as Parameters<typeof installHost>[0]);
		const { asked, tick } = ticking();

		try {
			await tick();
		} finally {
			leave();
		}

		expect(asked).toEqual({ listed: 2, all: 0 });
	});
});
