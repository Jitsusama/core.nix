/**
 * An extension living through a freeze: what it writes at a shutdown
 * is written before the node is asked, what it takes up at a start is
 * taken up at the thaw, and neither can throw into pi's bus.
 */

import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	acrossFreeze,
	type Freezing,
	isFreezing,
	isThawed,
	SESSION_FREEZING,
	SESSION_THAWED,
	type Thawed,
} from "../../../../lib/internal/session/freeze.ts";

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";
const ctx = { cwd: "/work" } as unknown as ExtensionContext;

const freezing = (): Freezing => ({ session: SESSION, ctx, before: [] });
const thawed = (): Thawed => ({
	session: SESSION,
	ctx,
	frozenMs: 4_000,
	after: [],
});

/** A pi with a bus of its own, and how its session's runtime ends. */
function runtime() {
	const bus = createEventBus();
	const ends: (() => void)[] = [];
	const pi = {
		events: bus,
		on: (_name: "session_shutdown", handler: () => void) => {
			ends.push(handler);
		},
	};
	const shutsDown = () => {
		for (const end of ends) void end();
	};
	return { bus, pi, shutsDown };
}

describe("an extension across a freeze", () => {
	it("runs its end as the freeze is said, and hands the freeze what it waits on", async () => {
		const { bus, pi } = runtime();
		const ended: unknown[] = [];
		acrossFreeze(pi, {
			end: async (given) => {
				await Promise.resolve();
				ended.push(given);
			},
		});
		const said = freezing();

		bus.emit(SESSION_FREEZING, said);

		expect(said.before).toHaveLength(1);
		await Promise.all(said.before);
		expect(ended).toEqual([ctx]);
	});

	it("runs each end in the order the extensions joined, begun before the bus returns", () => {
		const { bus, pi } = runtime();
		const order: string[] = [];
		acrossFreeze(pi, { end: () => order.push("first") });
		acrossFreeze(pi, { end: () => order.push("second") });

		bus.emit(SESSION_FREEZING, freezing());

		expect(order).toEqual(["first", "second"]);
	});

	it("hands an end that throws to the freeze, never to the bus", async () => {
		const { bus, pi } = runtime();
		acrossFreeze(pi, {
			end: () => {
				throw new Error("the disk is full");
			},
		});
		const said = freezing();

		expect(() => bus.emit(SESSION_FREEZING, said)).not.toThrow();

		await expect(Promise.all(said.before)).rejects.toThrow("the disk is full");
	});

	it("runs its start as the thaw is said, told how long it stood frozen", async () => {
		const { bus, pi } = runtime();
		const started: unknown[] = [];
		acrossFreeze(pi, {
			start: (given, thaw) => started.push([given, thaw.frozenMs]),
		});
		const said = thawed();

		bus.emit(SESSION_THAWED, said);
		await Promise.all(said.after);

		expect(started).toEqual([[ctx, 4_000]]);
	});

	it("runs nothing of a part it wasn't given, and nothing once it stops hearing", () => {
		const { bus, pi } = runtime();
		let ran = 0;
		acrossFreeze(pi, { end: () => ran++ });
		const stop = acrossFreeze(pi, { start: () => ran++ });
		const thaw = thawed();

		bus.emit(SESSION_THAWED, thaw);
		stop();
		bus.emit(SESSION_THAWED, thaw);

		expect(ran).toBe(1);
		expect(thaw.after).toHaveLength(1);
	});

	it("hears no freeze once its session's runtime has ended, as a reload ends it", () => {
		const { bus, pi, shutsDown } = runtime();
		let ran = 0;
		acrossFreeze(pi, { end: () => ran++, start: () => ran++ });

		shutsDown();
		const said = freezing();
		bus.emit(SESSION_FREEZING, said);
		bus.emit(SESSION_THAWED, thawed());

		expect(ran).toBe(0);
		expect(said.before).toEqual([]);
	});

	it("joins nothing on a pi with no bus", () => {
		const stop = acrossFreeze({ on: () => undefined }, { end: () => 1 });

		expect(stop).not.toThrow();
	});

	it("takes only what a freeze and a thaw carry", () => {
		const { bus, pi } = runtime();
		let ran = 0;
		acrossFreeze(pi, { end: () => ran++, start: () => ran++ });

		bus.emit(SESSION_FREEZING, { session: SESSION });
		bus.emit(SESSION_THAWED, { session: SESSION, ctx, after: [] });

		expect(ran).toBe(0);
		expect(isFreezing(freezing()), "a whole freezing reads as one").toBe(true);
		expect(isThawed(thawed()), "a whole thaw reads as one").toBe(true);
		expect(isThawed(freezing()), "a freezing is no thaw").toBe(false);
	});
});
