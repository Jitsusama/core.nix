/**
 * A carry a session asked of itself from a background command is not
 * refused for that command's own claim. On 18 December 2026 three of
 * six such carries were: `sleep 75; mycelium carry ... --itself ...`
 * held `heavy on background j3`, and the carry it asked for read that
 * as work it would lose. Any other command's claim, a hand's, and a
 * carry its node chose are held as before.
 */

import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { createHeavyCalls } from "../../../extensions/mesh-workflow/leases.ts";
import { orderedHolds } from "../../../extensions/mesh-workflow/peer/ordered-holds.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import {
	type Board,
	createBoard,
	type Lease,
	type LeaseEvent,
} from "../../../lib/mesh/lease.ts";

const SESSION = "01a19111-0000-7000-8000-00000wn4sk01";

const ROOM = "room-a";

const ASKS = `sleep 75; mycelium carry QEST-20261218-KM50BQ --to ${ROOM} --itself --why "leaving a machine that seats no session"`;

const ASKS_CLAIM =
	"heavy on background j3: sleep 75; mycelium carry QEST-20261218-KM50BQ --to room-a --it...";

/** An idle session with nothing typed, no messages waiting and no jobs. */
const ctx = {
	hasUI: false,
	isIdle: () => true,
	hasPendingMessages: () => false,
	sessionManager: { getSessionId: () => SESSION },
} as unknown as ExtensionContext;

const text = (words: string) => [{ type: "text", text: words }];

/** What a bash call answers as it hands its command to the job `jobId`. */
const handedOff = (jobId: string) =>
	text(
		`Running as background command ${jobId}. Its result will arrive as a message of its own when it ends.`,
	);

/**
 * A session's board and its heavy calls as the mesh wires them: each
 * claim a call takes is a lease the session holds, each release takes
 * it off, and the jobs that ask its own carry are kept by call.
 */
function leased(session = SESSION) {
	const board = createBoard(mkdtempSync(join(tmpdir(), "own-ask-")));
	const held = new Map<string, Lease>();
	const asking = new Map<string, string>();
	const heavy = (event: LeaseEvent) => {
		if ("take" in event) {
			held.set(event.take.subject, {
				kind: "heavy",
				subject: event.take.subject,
				since: new Date(Date.now() - 1000).toISOString(),
				until: new Date(Date.now() + 3_600_000).toISOString(),
			});
		} else held.delete(event.release);
		board.hold({ session, leases: [...held.values()] });
	};
	const calls = createHeavyCalls(
		heavy,
		undefined,
		[],
		new Map(),
		undefined,
		asking,
	);
	/** Hands `command` to the background as `jobId`, by the call `call`. */
	const background = (call: string, jobId: string, command: string) => {
		calls.called(call, command);
		calls.answered(call, handedOff(jobId));
	};
	return { board, calls, asking, background };
}

/** What holds the session from a carry `going` so, once its run has ended. */
function holds(
	board: Board,
	asking: ReadonlyMap<string, string>,
	going: { readonly by: string; readonly itself?: true },
): Promise<string | undefined> {
	return orderedHolds(
		{
			ctx,
			events: undefined,
			prompts: 0,
			board,
			session: SESSION,
			going: { to: ROOM, ...going },
			asking: () => asking.values(),
		},
		true,
	);
}

/** The carry as its node stamps one the session asked of itself. */
const ITSELF = { by: "KM50BQ", itself: true } as const;

describe("a carry a session asked of itself from the background", () => {
	it("is not held by the claim of the command that asked it", async () => {
		const { board, asking, background } = leased();
		background("call-1", "j3", ASKS);

		expect(await holds(board, asking, ITSELF)).toBeUndefined();
	});

	it("is not held where its steer is stamped with the session's own address", async () => {
		const { board, asking, background } = leased();
		background("call-1", "j3", ASKS);

		expect(
			await holds(board, asking, { by: sessionAddress(SESSION) }),
		).toBeUndefined();
	});

	it("is not held by a loop that asks until it is taken", async () => {
		const { board, asking, background } = leased();
		background(
			"call-1",
			"j2",
			`for n in 1 2 3; do mycelium carry QEST-20261218-KM50BQ --to ${ROOM} --itself --why packing && break; sleep 60; done`,
		);

		expect(await holds(board, asking, ITSELF)).toBeUndefined();
	});

	it("is still held by any other command the session has out", async () => {
		const { board, asking, background } = leased();
		background("call-1", "j3", ASKS);
		background("call-2", "j4", "./deploy.sh staging");

		expect(await holds(board, asking, ITSELF)).toBe(
			"it holds a lease (heavy on background j4: ./deploy.sh staging)",
		);
	});

	it("is still held by work that ends by asking", async () => {
		const { board, asking, background } = leased();
		background("call-1", "j3", `./deploy.sh staging; ${ASKS}`);

		expect(await holds(board, asking, ITSELF)).toContain(
			"it holds a lease (heavy on background j3: ./deploy.sh staging; sleep 75;",
		);
	});

	it("is still held by a hand's command, though its job is named as the asking is", async () => {
		const { board, asking, background } = leased();
		background("call-1", "j3", ASKS);
		board.hold({
			session: "01a19111-hand",
			handOf: SESSION,
			leases: [
				{
					kind: "heavy",
					subject: "background j3: ./deploy.sh staging",
					since: new Date(Date.now() - 1000).toISOString(),
					until: new Date(Date.now() + 3_600_000).toISOString(),
				},
			],
		});

		expect(await holds(board, asking, ITSELF)).toBe(
			"it holds a lease (heavy on background j3: ./deploy.sh staging)",
		);
	});

	it("holds again by a command begun under the job's id once the asking has ended", async () => {
		const { board, asking, background, calls } = leased();
		background("call-1", "j3", ASKS);
		calls.finished("call-1");
		expect(await holds(board, asking, ITSELF)).toBeUndefined();

		background("call-2", "j3", "./deploy.sh staging");

		expect(await holds(board, asking, ITSELF)).toBe(
			"it holds a lease (heavy on background j3: ./deploy.sh staging)",
		);
	});
});

describe("a carry the session did not ask of itself", () => {
	it("is held by the command that would ask one, when its node chose it", async () => {
		const { board, asking, background } = leased();
		background("call-1", "j3", ASKS);

		expect(await holds(board, asking, { by: "node@home" })).toBe(
			`it holds a lease (${ASKS_CLAIM})`,
		);
	});

	it("is held where nothing says which jobs ask", async () => {
		const { board, background } = leased();
		background("call-1", "j3", ASKS);

		expect(
			await orderedHolds(
				{
					ctx,
					events: undefined,
					prompts: 0,
					board,
					session: SESSION,
					going: { to: ROOM, ...ITSELF },
				},
				true,
			),
		).toBe(`it holds a lease (${ASKS_CLAIM})`);
	});
});

describe("a command taken up after a restart", () => {
	it("is read as the asking by a label that is whole", async () => {
		const { board, asking, calls } = leased();
		calls.takenUp("call-1", "j3", "sleep 9; mycelium carry Q --to m --itself");

		expect(await holds(board, asking, ITSELF)).toBeUndefined();
	});

	it("holds by a label cut short, which could hide anything", async () => {
		const { board, asking, calls } = leased();
		calls.takenUp(
			"call-1",
			"j3",
			"sleep 75; mycelium carry QEST-20261218-KM50BQ --to room-a...",
		);

		expect(await holds(board, asking, ITSELF)).toBe(
			"it holds a lease (heavy on background j3: sleep 75; mycelium carry QEST-20261218-KM50BQ --to room-a...)",
		);
	});
});
