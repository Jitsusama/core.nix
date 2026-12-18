/**
 * How the looks clock says that a carry's records couldn't be read
 * (extensions/mesh-workflow/peer/looks-unread.ts): once a day for each
 * place and code, on the session's screen where it has one, and on standard
 * error in a host or where no screen took it.
 */

import { mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import { LOOKS_CHECK_MS } from "../../../extensions/mesh-workflow/peer/looks.ts";
import {
	type Screen,
	tellUnread,
} from "../../../extensions/mesh-workflow/peer/looks-unread.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { keepLooksClock } from "../../../extensions/mesh-workflow/peer/start-looks.ts";
import { type Host, installHost } from "../../../lib/core/session/host.ts";
import { RecordUnread } from "../../../lib/internal/carry/unread.ts";
import { unreadSayer } from "../../../lib/internal/carry/unread-said.ts";
import { looksIn, pointAt } from "../../../lib/mesh/looks/looks.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { presence } from "../../lib/mesh/presence/support/presences.ts";

// The machine's census as far as the clock's case needs it: a
// presence that says it ended is gone, and no process is asked.
vi.mock("../../../lib/mesh/liveness.ts", async (importOriginal) => {
	const real =
		await importOriginal<typeof import("../../../lib/mesh/liveness.ts")>();
	return {
		...real,
		census: async (listed: readonly Presence[]) => ({
			present: listed.filter((one) => one.ended === undefined),
			gone: listed.filter((one) => one.ended !== undefined),
			resuming: [],
		}),
	};
});

/** What a screen that takes a notice was given. */
function screen(): { readonly given: string[]; readonly it: Screen } {
	const given: string[] = [];
	return {
		given,
		it: {
			hasUI: true,
			ui: {
				notify: (text) => {
					given.push(text);
				},
			},
		},
	};
}

/** What was written on standard error while `during` ran. */
function written(during: () => void): string[] {
	const lines: string[] = [];
	const spy = vi
		.spyOn(process.stderr, "write")
		.mockImplementation((text) => lines.push(String(text)) > 0);
	try {
		during();
	} finally {
		spy.mockRestore();
	}
	return lines;
}

/** A handover that can't be searched, as the asking throws it. */
const SHUT = new RecordUnread("/scratch/QEST-1/handover", "EACCES");

/** What is said of {@link SHUT}. */
const LINE =
	"A carry's record at /scratch/QEST-1/handover can't be read (EACCES), so a question of a session that ended here stays on the list meanwhile.";

let unhost: (() => void) | undefined;
let dir: string | undefined;
afterEach(() => {
	unhost?.();
	unhost = undefined;
	vi.useRealTimers();
	vi.unstubAllEnvs();
	if (dir !== undefined) rmSync(dir, { recursive: true, force: true });
	dir = undefined;
});

describe("the looks clock, told a carry's records couldn't be read", () => {
	it("says where and how on the session's screen, and nowhere else", () => {
		const shown = screen();

		const lines = written(() => tellUnread([SHUT], shown.it, unreadSayer()));

		expect(shown.given).toEqual([LINE]);
		expect(lines).toEqual([]);
	});

	it("says it once, however often the same place fails", () => {
		const shown = screen();
		const said = unreadSayer();

		tellUnread([SHUT], shown.it, said);
		tellUnread([new RecordUnread(SHUT.path, SHUT.code)], shown.it, said);

		expect(shown.given).toEqual([LINE]);
	});

	// A turn that asked of several sessions gives what each failed
	// with at once: a line for each that hasn't been said.
	it("says a line for each of a turn's failures that is still unsaid", () => {
		const shown = screen();
		const said = unreadSayer();
		tellUnread([SHUT], shown.it, said);
		const other = new RecordUnread("/scratch/QEST-2/handover", "EIO");
		const word = new RecordUnread("/scratch/QEST-3/word", "EIO");

		tellUnread([other, SHUT, word], shown.it, said);

		expect(shown.given).toEqual([
			LINE,
			"A carry's record at /scratch/QEST-2/handover can't be read (EIO), so a question of a session that ended here stays on the list meanwhile.",
			"A carry's record at /scratch/QEST-3/word can't be read (EIO), so a question of a session that ended here stays on the list meanwhile.",
		]);
	});

	it("says nothing of a turn that failed with nothing", () => {
		const shown = screen();

		const lines = written(() => tellUnread([], shown.it, unreadSayer()));

		expect(shown.given).toEqual([]);
		expect(lines).toEqual([]);
	});

	// With no sayer given, the memory is the module's own, which
	// every session's clock that loaded it shares. The place is the
	// case's alone, since that memory outlives the case.
	it("says it to the first session that meets it, and to no other", () => {
		const first = screen();
		const second = screen();
		const place = "/scratch/QEST-shared-memory/handover";

		tellUnread([new RecordUnread(place, "EACCES")], first.it);
		tellUnread([new RecordUnread(place, "EACCES")], second.it);

		expect(first.given).toHaveLength(1);
		expect(second.given).toEqual([]);
	});

	it("says it on standard error where the session has no screen", () => {
		const lines = written(() => tellUnread([SHUT], undefined, unreadSayer()));

		expect(lines).toEqual([`looks: ${LINE}\n`]);
	});

	it("says it on standard error where the screen is gone", () => {
		const gone: Screen = {
			get hasUI(): boolean {
				throw new Error("stale");
			},
			ui: { notify: () => {} },
		};

		const lines = written(() => tellUnread([SHUT], gone, unreadSayer()));

		expect(lines).toEqual([`looks: ${LINE}\n`]);
	});

	it("says it in a host's journal too, whose screen is one window's", () => {
		unhost = installHost({} as Host);
		const shown = screen();

		const lines = written(() => tellUnread([SHUT], shown.it, unreadSayer()));

		expect(shown.given).toEqual([LINE]);
		expect(lines).toEqual([`looks: ${LINE}\n`]);
	});

	// The whole wire, from a session's start to its screen: the root of
	// every quest's scratch is a link to itself, which no user follows,
	// and a session with a look ended here.
	it("is told by the clock a session starts, at its tick", async () => {
		dir = mkdtempSync(join(tmpdir(), "looks-unread-"));
		const looks = join(dir, "looks");
		const root = join(dir, "workspaces");
		mkdirSync(looks);
		mkdirSync(join(dir, "sessions"));
		symlinkSync(root, root);
		vi.stubEnv("PI_QUEST_WORKSPACES", root);
		vi.stubEnv("PI_CODING_AGENT_SESSION_DIR", join(dir, "logs"));
		vi.stubEnv("XDG_STATE_HOME", join(dir, "state"));
		pointAt(
			looks,
			{
				kind: "file",
				target: "/notes.md",
				title: "Notes",
				why: "The plan changed overnight.",
				ask: "Keep it or drop it.",
				choices: ["Keep It", "Drop It"],
			},
			{ session: "S2" },
		);
		const ended = presence({
			session: "S2",
			ended: new Date(Date.now() - 60_000).toISOString(),
		});
		const shown = screen();
		const peer = {
			session: "S1",
			signature: "ONE111",
			landings: [],
			keepsHome: false,
			landed: () => undefined,
		} as unknown as Peer;
		const m = {
			pi: {
				events: createEventBus(),
				on: () => undefined,
				sendMessage: () => undefined,
				exec: async () => ({ code: 1, stdout: "", stderr: "", killed: false }),
			},
			paths: {
				looks,
				sessions: join(dir, "sessions"),
				quests: join(dir, "quests"),
			},
			peer,
			ctx: shown.it,
			transport: { send: () => undefined },
			seen: new Set<string>(),
			presences: { listed: async () => [ended], all: () => [] },
		} as unknown as MeshState;
		// Only the clock's own timer is made up: what a tick reads off
		// its thread comes in real time.
		vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });

		const clock = keepLooksClock(m, peer);

		// A tick that comes while the start still lists the looks is
		// passed over, and each tick reads a real disk, which a loaded
		// machine takes as long over as it likes: so the start's listing
		// is waited on, then the tick's keeping, and no time is.
		try {
			await clock.first;
			await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
			await clock.kept();
		} finally {
			clearInterval(m.looksClock);
		}
		expect(shown.given).toEqual([
			`A carry's record at ${root} can't be read (ELOOP), so a question of a session that ended here stays on the list meanwhile.`,
		]);
		expect(looksIn(looks).map((look) => look.state)).toEqual(["waiting"]);
	});

	it("throws nothing where standard error is closed", () => {
		const spy = vi.spyOn(process.stderr, "write").mockImplementation(() => {
			throw new Error("EPIPE");
		});
		try {
			expect(() => tellUnread([SHUT], undefined, unreadSayer())).not.toThrow();
		} finally {
			spy.mockRestore();
		}
	});
});
