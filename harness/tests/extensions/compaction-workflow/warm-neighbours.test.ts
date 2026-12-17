/**
 * A live session warms the carries of parked neighbours no host runs:
 * the ones due, of its own budget and parked, each sent by one session
 * however many look, and nothing written for one that woke meanwhile.
 */

import {
	existsSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	statSync,
	utimesSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type NeighbourLook,
	type NeighbourSent,
	sweepClaims,
	warmNeighbours,
} from "../../../extensions/compaction-workflow/warm-neighbours.ts";
import { MAX_IDLE_WARMS } from "../../../lib/internal/cache/cache-warming.ts";
import {
	readWarmingCarry,
	takePendingWarms,
	type WarmingCarry,
	writeWarmingCarryOff,
} from "../../../lib/internal/cache/warming-carry.ts";

const TERN = "01a27d63-0000-7000-8000-00000000tern";
const OSPREY = "01a27d63-0000-7000-8000-000000osprey";
const SKIFF = "01a27d63-0000-7000-8000-0000000skiff";
const MIN = 60_000;
const NOW = Date.parse("2026-12-17T12:00:00.000Z");
const hourly = { type: "ephemeral", ttl: "1h" };

let root: string;
let carries: string;
let pending: string;
let claims: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "warm-neighbours-"));
	carries = join(root, "warming");
	pending = join(root, "warming-pending");
	claims = join(root, "warming-claims");
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

/** A parked session's carry, its entry refreshed `ago` before NOW. */
async function parkedCarry(
	sessionId: string,
	ago: number,
	fields: Partial<WarmingCarry> = {},
): Promise<WarmingCarry> {
	const carry: WarmingCarry = {
		sessionId,
		payload: {
			system: [{ type: "text", text: "You are pi.", cache_control: hourly }],
			messages: [{ role: "user", content: "go" }],
		},
		headers: {},
		provider: "anthropic",
		modelId: "claude-opus-5-5",
		at: NOW - ago - MIN,
		refreshedAt: NOW - ago,
		warms: 0,
		drawsOn: null,
		...fields,
	};
	await writeWarmingCarryOff(carries, carry);
	return carry;
}

/** A warm's reply: the prompt read from cache, `cacheWrite` written. */
const reply = (cacheWrite = 0): NeighbourSent => ({
	ok: true,
	message: {
		provider: "anthropic",
		model: "claude-opus-5-5",
		usage: { cacheWrite },
	},
});

/** TERN's look at NOW, every other session parked, what it sent kept. */
function looker(more: Partial<NeighbourLook> = {}) {
	const sent: string[] = [];
	const look: NeighbourLook = {
		session: TERN,
		drawsOn: null,
		carries,
		pending,
		claims,
		parked: () => true,
		send: async (carry) => {
			sent.push(carry.sessionId);
			return reply();
		},
		enabled: async () => true,
		callOn: async () => false,
		now: () => NOW,
		...more,
	};
	return { look, sent };
}

describe("a live session warming its parked neighbours", () => {
	it("sends a due carry's warm, keeps it for that session's log and writes the carry on", async () => {
		await parkedCarry(OSPREY, 55 * MIN);
		const { look, sent } = looker();

		expect(await warmNeighbours(look), "warms sent").toBe(1);

		expect(sent).toEqual([OSPREY]);
		const after = readWarmingCarry(carries, OSPREY);
		expect(after?.warms, "its warms").toBe(1);
		expect(after?.refreshedAt, "refreshed as it was sent").toBe(NOW);
		const file = join(carries, `${OSPREY}.json.gz`);
		expect(statSync(file).mtimeMs, "the file's time").toBe(NOW);
		expect(takePendingWarms(pending, OSPREY)).toEqual([
			expect.objectContaining({
				warm: 1,
				parked: true,
				byNeighbour: TERN,
				sentAt: NOW,
			}),
		]);
	});

	it("gives a carry that says its budget the time its entry was refreshed", async () => {
		const carry = await parkedCarry(OSPREY, 20 * MIN);
		const file = join(carries, `${OSPREY}.json.gz`);
		expect(statSync(file).mtimeMs).toBe(carry.refreshedAt);
	});

	it("leaves a carry not yet due, and one so late its entry has lapsed", async () => {
		await parkedCarry(OSPREY, 50 * MIN);
		await parkedCarry(SKIFF, 58 * MIN);
		const { look, sent } = looker();

		expect(await warmNeighbours(look)).toBe(0);
		expect(sent).toEqual([]);
		expect(existsSync(claims), "nothing claimed").toBe(false);
	});

	it("leaves its own carry, one a host warms on and one of another budget", async () => {
		await parkedCarry(TERN, 55 * MIN);
		await parkedCarry(OSPREY, 55 * MIN, { drawsOn: undefined });
		await parkedCarry(SKIFF, 55 * MIN, { drawsOn: "harbour" });
		// A host's carry bears the time it was written, here made due.
		const due = new Date(NOW - 55 * MIN);
		utimesSync(join(carries, `${OSPREY}.json.gz`), due, due);
		const { look, sent } = looker();

		expect(await warmNeighbours(look)).toBe(0);
		expect(sent).toEqual([]);
		expect(readWarmingCarry(carries, SKIFF)?.warms, "left as it was").toBe(0);
	});

	it("sends the carry of another budget from a session drawing on it", async () => {
		await parkedCarry(SKIFF, 55 * MIN, { drawsOn: "harbour" });
		const others = looker();
		const same = looker({ session: OSPREY, drawsOn: "harbour" });

		expect(await warmNeighbours(others.look), "the default's").toBe(0);
		expect(await warmNeighbours(same.look), "the same budget's").toBe(1);
		expect(same.sent).toEqual([SKIFF]);
	});

	it("leaves a session that isn't parked, as one its person quit", async () => {
		await parkedCarry(OSPREY, 55 * MIN);
		const { look, sent } = looker({ parked: () => false });

		expect(await warmNeighbours(look)).toBe(0);
		expect(sent).toEqual([]);
	});

	it("leaves a carry whose warms are done, and sends nothing switched off or on a call", async () => {
		await parkedCarry(OSPREY, 55 * MIN, { warms: MAX_IDLE_WARMS });
		const done = looker();
		expect(await warmNeighbours(done.look), "warms done").toBe(0);
		expect(done.sent).toEqual([]);

		await parkedCarry(SKIFF, 55 * MIN);
		const off = looker({ enabled: async () => false });
		expect(await warmNeighbours(off.look), "switched off").toBe(0);
		const onCall = looker({ callOn: async () => true });
		expect(await warmNeighbours(onCall.look), "a call on").toBe(0);
		expect([...off.sent, ...onCall.sent]).toEqual([]);
		expect(await warmNeighbours(looker().look), "the call over").toBe(1);
	});

	it("has one session send a warm however many look", async () => {
		await parkedCarry(SKIFF, 55 * MIN);
		const first = looker();
		const second = looker({ session: OSPREY });

		const went = await Promise.all([
			warmNeighbours(first.look),
			warmNeighbours(second.look),
		]);

		expect(went[0] + went[1], "warms sent by the two").toBe(1);
		expect([...first.sent, ...second.sent]).toEqual([SKIFF]);
	});

	it("gives a warm that failed on the way to the next look, of any session", async () => {
		await parkedCarry(SKIFF, 55 * MIN);
		const failing = looker({
			send: async () => ({ ok: false, reason: "overloaded", again: true }),
		});
		expect(await warmNeighbours(failing.look), "the failed one").toBe(0);

		const next = looker({ session: OSPREY });
		expect(await warmNeighbours(next.look), "the next look").toBe(1);
		expect(next.sent).toEqual([SKIFF]);
	});

	it("reads a carry that can't be warmed once, whoever looks after", async () => {
		await parkedCarry(SKIFF, 55 * MIN);
		const cannot = looker({
			send: async () => ({ ok: false, reason: "no model", again: false }),
		});
		expect(await warmNeighbours(cannot.look)).toBe(0);

		const next = looker({ session: OSPREY });
		expect(await warmNeighbours(next.look), "the next look").toBe(0);
		expect(next.sent, "not tried again").toEqual([]);
	});

	it("writes no carry for a session that woke while its warm was out", async () => {
		await parkedCarry(OSPREY, 55 * MIN);
		const file = join(carries, `${OSPREY}.json.gz`);
		const { look } = looker({
			send: async () => {
				// Its start takes the carry.
				rmSync(file);
				return reply();
			},
		});

		expect(await warmNeighbours(look), "the warm went").toBe(1);
		expect(existsSync(file), "no carry put back").toBe(false);
		expect(takePendingWarms(pending, OSPREY), "its cost kept").toHaveLength(1);
	});

	it("ends a carry's warming where the warm wrote the prompt again, and sends no more that look", async () => {
		await parkedCarry(OSPREY, 55 * MIN);
		await parkedCarry(SKIFF, 55 * MIN);
		let missed = 0;
		const { look, sent } = looker({
			send: async (carry) => {
				sent.push(carry.sessionId);
				return reply(150_000);
			},
			missed: () => {
				missed += 1;
			},
		});

		expect(await warmNeighbours(look), "warms sent").toBe(1);

		expect(sent, "the other left unsent").toHaveLength(1);
		expect(missed, "told it found no entry").toBe(1);
		const [first] = sent;
		expect(readWarmingCarry(carries, first ?? "")?.warms).toBe(MAX_IDLE_WARMS);
	});

	it("falls due again 54 minutes after a neighbour's warm", async () => {
		await parkedCarry(OSPREY, 55 * MIN);
		await warmNeighbours(looker().look);

		const soon = looker({ now: () => NOW + 30 * MIN });
		expect(await warmNeighbours(soon.look), "half an hour on").toBe(0);
		const later = looker({ session: SKIFF, now: () => NOW + 55 * MIN });
		expect(await warmNeighbours(later.look), "55 minutes on").toBe(1);
		expect(readWarmingCarry(carries, OSPREY)?.warms).toBe(2);
	});
});

describe("the claims on neighbours' warms", () => {
	it("are swept once nobody's carry could answer to them", async () => {
		await parkedCarry(OSPREY, 55 * MIN);
		await warmNeighbours(looker().look);
		expect(readdirSync(claims), "the claim made").toHaveLength(1);

		await sweepClaims(claims, Date.now() + 60 * MIN);
		expect(readdirSync(claims), "an hour on").toHaveLength(1);
		await sweepClaims(claims, Date.now() + 121 * MIN);
		expect(readdirSync(claims), "past two hours").toHaveLength(0);
	});
});
