/**
 * A session's footer said on the bus: heard whole each time with its
 * session, each part held to its words and its rank, and anything
 * that is no footer not heard at all.
 */

import { EventEmitter } from "node:events";
import { describe, expect, it } from "vitest";
import {
	type FooterSaid,
	onFooter,
	onFooterLaid,
	SESSION_FOOTER,
	SESSION_FOOTER_LAID,
	sayFooter,
	sayFooterLaid,
} from "../../../../lib/internal/session/footer.ts";

/** A bus as pi's: emit and on, with a disposer. */
function bus() {
	const emitter = new EventEmitter();
	return {
		emit: (channel: string, data: unknown) => emitter.emit(channel, data),
		on: (channel: string, handler: (data: unknown) => void) => {
			emitter.on(channel, handler);
			return () => emitter.off(channel, handler);
		},
	};
}

const session = "the-session";

/** What a hearer heard of one drawn footer said with these parts on its left. */
function heardOf(left: readonly unknown[]): FooterSaid[] {
	const events = bus();
	const heard: FooterSaid[] = [];
	onFooter(events, (said) => heard.push(said));
	events.emit(SESSION_FOOTER, {
		session,
		footer: { drawn: true, left, right: [] },
	});
	return heard;
}

describe("a footer said on the bus", () => {
	it("is heard whole with its session, each side's parts in order", () => {
		const events = bus();
		const heard: FooterSaid[] = [];
		onFooter(events, (said) => heard.push(said));

		sayFooter(events, session, {
			drawn: true,
			left: [
				{ text: "~/work", rank: 0 },
				{ text: "opus", rank: 110 },
			],
			right: [{ text: "main", rank: 80 }],
		});
		sayFooter(events, "another", { drawn: false, left: [], right: [] });

		expect(heard).toEqual([
			{
				session,
				footer: {
					drawn: true,
					left: [
						{ text: "~/work", rank: 0 },
						{ text: "opus", rank: 110 },
					],
					right: [{ text: "main", rank: 80 }],
				},
			},
			{ session: "another", footer: { drawn: false, left: [], right: [] } },
		]);
	});

	it("leaves out a part that is no part, and what a part says beside its words and rank", () => {
		const events = bus();
		const heard: FooterSaid[] = [];
		onFooter(events, (said) => heard.push(said));

		events.emit(SESSION_FOOTER, {
			session,
			footer: {
				drawn: true,
				left: [
					"~/work",
					{ text: "opus" },
					{ text: 7, rank: 1 },
					{ text: "high", rank: 160, role: "accent" },
				],
				right: [null, { rank: 3 }],
			},
		});

		expect(heard).toEqual([
			{
				session,
				footer: { drawn: true, left: [{ text: "high", rank: 160 }], right: [] },
			},
		]);
	});

	it("hears the tone a part says, and takes one it doesn't know for none", () => {
		const events = bus();
		const heard: FooterSaid[] = [];
		onFooter(events, (said) => heard.push(said));

		events.emit(SESSION_FOOTER, {
			session,
			footer: {
				drawn: true,
				left: [{ text: "rebase 2/3", rank: 60, tone: "alert" }],
				right: [
					{ text: "182k", rank: 10, tone: "warning" },
					{ text: "main", rank: 80, tone: "loud" },
					{ text: "$1.23", rank: 240, tone: null },
				],
			},
		});

		expect(heard[0]?.footer).toEqual({
			drawn: true,
			left: [{ text: "rebase 2/3", rank: 60, tone: "alert" }],
			right: [
				{ text: "182k", rank: 10, tone: "warning" },
				{ text: "main", rank: 80 },
				{ text: "$1.23", rank: 240 },
			],
		});
	});

	it("hears that its person set a part by hand, only where the part says so", () => {
		const heard = heardOf([
			{ text: "opus", rank: 110, byHand: true },
			{ text: "high", rank: 160, byHand: "yes" },
			{ text: "~/work", rank: 0, byHand: false },
		]);

		expect(heard[0]?.footer.left).toEqual([
			{ text: "opus", rank: 110, byHand: true },
			{ text: "high", rank: 160 },
			{ text: "~/work", rank: 0 },
		]);
	});

	it("hears nothing that is no footer, or names no session", () => {
		const events = bus();
		const heard: FooterSaid[] = [];
		onFooter(events, (said) => heard.push(said));
		const footer = { drawn: true, left: [], right: [] };

		events.emit(SESSION_FOOTER, "~/work  opus");
		events.emit(SESSION_FOOTER, { footer });
		events.emit(SESSION_FOOTER, { session: 7, footer });
		events.emit(SESSION_FOOTER, { session, footer: "~/work" });
		events.emit(SESSION_FOOTER, { session, footer: { left: [], right: [] } });
		events.emit(SESSION_FOOTER, {
			session,
			footer: { drawn: "yes", left: [], right: [] },
		});
		events.emit(SESSION_FOOTER, { session, footer: { drawn: true, left: [] } });
		events.emit(SESSION_FOOTER, {
			session,
			footer: { drawn: true, left: "~/work", right: [] },
		});

		expect(heard).toEqual([]);
	});

	it("hears no more once its listener is taken away, and says nothing with no bus", () => {
		const events = bus();
		const heard: FooterSaid[] = [];
		const stop = onFooter(events, (said) => heard.push(said));
		const footer = { drawn: true, left: [], right: [] };

		sayFooter(events, session, footer);
		stop();
		sayFooter(events, session, footer);
		sayFooter(undefined, session, footer);

		expect(heard).toEqual([{ session, footer }]);
	});
});

describe("a footer its presence took, said on the bus", () => {
	it("is heard with its session and whether it says pi draws the line", () => {
		const events = bus();
		const heard: unknown[] = [];
		onFooterLaid(events, (laid) => heard.push(laid));

		sayFooterLaid(events, session, false);
		sayFooterLaid(events, "another", true);

		expect(heard).toEqual([
			{ session, drawn: false },
			{ session: "another", drawn: true },
		]);
	});

	it("hears nothing that names no session or doesn't say who draws", () => {
		const events = bus();
		const heard: unknown[] = [];
		onFooterLaid(events, (laid) => heard.push(laid));

		events.emit(SESSION_FOOTER_LAID, "laid");
		events.emit(SESSION_FOOTER_LAID, { drawn: false });
		events.emit(SESSION_FOOTER_LAID, { session: 7, drawn: false });
		events.emit(SESSION_FOOTER_LAID, { session });
		events.emit(SESSION_FOOTER_LAID, { session, drawn: "no" });

		expect(heard).toEqual([]);
	});

	it("hears no more once its listener is taken away, and says nothing with no bus", () => {
		const events = bus();
		const heard: unknown[] = [];
		const stop = onFooterLaid(events, (laid) => heard.push(laid));

		sayFooterLaid(events, session, true);
		stop();
		sayFooterLaid(events, session, false);
		sayFooterLaid(undefined, session, false);

		expect(heard).toEqual([{ session, drawn: true }]);
	});
});
