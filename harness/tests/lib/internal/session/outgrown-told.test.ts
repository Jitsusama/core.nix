/**
 * A session's telling that its work has outgrown one cell, said on the
 * bus: heard with its session, its time and its signs' names, and
 * anything that is no telling not heard at all.
 */

import { EventEmitter } from "node:events";
import { describe, expect, it } from "vitest";
import {
	type OutgrownTold,
	onOutgrownTold,
	sayOutgrownTold,
} from "../../../../lib/internal/session/outgrown-told.ts";

/** A bus as pi's: emit and on, with a disposer. */
function bus() {
	const emitter = new EventEmitter();
	const channels: string[] = [];
	return {
		channels,
		emit: (channel: string, data: unknown) => {
			channels.push(channel);
			emitter.emit(channel, data);
		},
		on: (channel: string, handler: (data: unknown) => void) => {
			emitter.on(channel, handler);
			return () => emitter.off(channel, handler);
		},
	};
}

const told: OutgrownTold = {
	session: "the-session",
	toldAt: "2026-12-16T12:00:00.000Z",
	signs: ["summarizing", "waited-on"],
};

describe("a telling said on the bus", () => {
	it("is heard with its session, when it was told and by which signs", () => {
		const events = bus();
		const heard: OutgrownTold[] = [];
		onOutgrownTold(events, (one) => heard.push(one));

		sayOutgrownTold(events, told);

		expect(heard).toEqual([told]);
	});

	it("is heard no more once its listener is let go", () => {
		const events = bus();
		const heard: OutgrownTold[] = [];
		const letGo = onOutgrownTold(events, (one) => heard.push(one));

		letGo();
		sayOutgrownTold(events, told);

		expect(heard).toEqual([]);
	});

	it.each([
		["names no session", { ...told, session: 7 }],
		["says no time", { session: told.session, signs: told.signs }],
		["says a time that is no word", { ...told, toldAt: 1_797_000_000_000 }],
		["says its signs as a word", { ...told, signs: "summarizing" }],
		["is a word", "outgrown"],
		["is nothing", undefined],
	])("is not heard where what is said %s", (_why, said) => {
		const events = bus();
		const heard: OutgrownTold[] = [];
		onOutgrownTold(events, (one) => heard.push(one));
		sayOutgrownTold(events, told);
		const channel = events.channels[0] ?? "";

		events.emit(channel, said);

		expect(heard, "only the telling said whole").toEqual([told]);
	});

	it("is heard with only the signs that are words", () => {
		const events = bus();
		const heard: OutgrownTold[] = [];
		onOutgrownTold(events, (one) => heard.push(one));
		sayOutgrownTold(events, told);
		const channel = events.channels[0] ?? "";

		events.emit(channel, { ...told, signs: ["summarizing", 3, null] });

		expect(heard[1]?.signs).toEqual(["summarizing"]);
	});

	it("is said to no bus without throwing, and to one that throws", () => {
		expect(() => sayOutgrownTold(undefined, told)).not.toThrow();
		expect(() =>
			sayOutgrownTold(
				{
					emit: () => {
						throw new Error("stale");
					},
				},
				told,
			),
		).not.toThrow();
	});
});
