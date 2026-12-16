/**
 * A hypha sealed while a session parked on it sleeps where no wake
 * file reaches: the mesh sends that session its ending's ask, as a
 * question its node wakes it for, and says whom it was sent to.
 */

import { describe, expect, it } from "vitest";
import {
	type ParkedHere,
	wakeSealed,
} from "../../../extensions/mesh-workflow/peer/wake-sealed.ts";
import type { SealedParksAsk } from "../../../lib/internal/session/sealed-parks.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import type { Transport } from "../../../lib/mesh/transport.ts";

const SEALED = "QEST-20261216-KESTRL";
const OPEN = "QEST-20261216-OSPREY";

const peer = {
	signature: "HARBOR",
	session: "01a27d63-0000-7000-8000-0000aaaa0001",
	addresses: ["HARBOR"],
} as unknown as Peer;

/** A transport that keeps what it is asked to send, refusing some. */
function sending(refuses: (to: string) => boolean = () => false): {
	transport: Transport;
	sent: { to: string[]; intent: string; text: string; from: string }[];
} {
	const sent: { to: string[]; intent: string; text: string; from: string }[] =
		[];
	const transport = {
		send: (draft: {
			to: string[];
			intent: string;
			text: string;
			from: string;
		}) => {
			if (draft.to.some(refuses)) throw new Error("the folder is full");
			sent.push(draft);
			return { id: `m${sent.length}`, ...draft } as unknown as Message;
		},
	} as unknown as Transport;
	return { transport, sent };
}

/**
 * A presence as a session on another machine says it, parked on the
 * sealed hypha unless told, listing how it signs and the address only
 * it has.
 */
function on(
	session: string,
	signature: string,
	more: Partial<Presence> = {},
): Presence {
	return {
		session,
		addresses: [signature, session.slice(-8).toUpperCase()],
		quest: SEALED,
		state: "parked",
		machine: "osprey",
		...more,
	} as unknown as Presence;
}

const TERN = "01a27d63-0000-7000-8000-0000bbbb0002";
const SKIFF = "01a27d63-0000-7000-8000-0000cccc0003";
const KESTREL = "01a27d63-0000-7000-8000-0000eeee0005";

const far = (session: string, name: string, hypha = SEALED) => ({
	session,
	name,
	hypha,
});

const asking = (): SealedParksAsk => ({ ids: [SEALED], how: "concluded" });

describe("a hypha sealed with sessions parked on it", () => {
	it("sends each its ending's ask as a question at the address only it has", () => {
		const { transport, sent } = sending();
		const ask = asking();

		wakeSealed(peer, transport, ask, [on(TERN, "TERN"), on(SKIFF, "SKIFF")]);

		expect(sent.map((one) => [one.from, one.intent, one.to])).toEqual([
			["HARBOR", "question", ["@BBBB0002"]],
			["HARBOR", "question", ["@CCCC0003"]],
		]);
		expect(ask.asked).toEqual([far(TERN, "TERN"), far(SKIFF, "SKIFF")]);
		expect(ask.refused).toEqual([]);
	});

	it("says who ended it, to disregard it where the hypha reads open, and that no answer is owed", () => {
		const { transport, sent } = sending();

		wakeSealed(peer, transport, asking(), [on(TERN, "TERN")]);

		const text = sent[0]?.text ?? "";
		expect(text).toMatch(
			/^This session is being ended \(HARBOR, which concluded its hypha QEST-20261216-KESTRL; where that hypha reads open again as you read this, disregard this and carry on\)\./,
		);
		expect(text).toContain('necromass: {"learnt": [...], "undone": [...]}');
		expect(text.split("\n").at(-1)).toBe(
			"Put as a question only so that it wakes you: the line is its answer, and nothing more is owed.",
		);
	});

	it("asks only a session that is parked, on that hypha, not ended and not the sealer", () => {
		const { transport, sent } = sending();
		const ask = asking();

		wakeSealed(peer, transport, ask, [
			on(TERN, "TERN", { state: "listening" }),
			on(SKIFF, "SKIFF", { quest: OPEN }),
			on("01a27d63-0000-7000-8000-0000dddd0004", "OSPREY", {
				ended: "2026-12-16T13:00:00.000Z",
			}),
			on(KESTREL, "KESTREL"),
			on(peer.session, "HARBOR"),
		]);

		expect(sent.map((one) => one.to)).toEqual([["@EEEE0005"]]);
		expect(ask.asked).toEqual([far(KESTREL, "KESTREL")]);
	});

	it("asks none whose presence doesn't list the address its id gives, which may be another's", () => {
		const { transport, sent } = sending();
		const ask = asking();

		wakeSealed(peer, transport, ask, [
			on(TERN, "TERN", { addresses: ["TERN"] }),
			on(SKIFF, "SKIFF", { addresses: ["SKIFF", "cccc0003"] }),
		]);

		expect(sent.map((one) => one.to)).toEqual([["@CCCC0003"]]);
		expect(ask.asked).toEqual([far(SKIFF, "SKIFF")]);
	});

	it("asks one of this machine's only where a marker of this boot names no wake file", () => {
		const { transport, sent } = sending();
		const ask = asking();
		const markers: Record<string, ParkedHere> = {
			// Woken by its file already, by the sealer.
			[TERN]: "by-file",
			[SKIFF]: "by-message",
			// KESTREL has none: its park ended with an earlier boot.
		};

		wakeSealed(
			peer,
			transport,
			ask,
			[
				on(TERN, "TERN", { machine: undefined }),
				on(SKIFF, "SKIFF", { machine: undefined }),
				on(KESTREL, "KESTREL", { machine: undefined }),
			],
			(session) => markers[session],
		);

		expect(sent.map((one) => one.to)).toEqual([["@CCCC0003"]]);
		expect(ask.asked).toEqual([far(SKIFF, "SKIFF")]);
	});

	it("says which it couldn't send to, and still sends the rest", () => {
		const { transport, sent } = sending((to) => to === "@BBBB0002");
		const ask = asking();

		wakeSealed(peer, transport, ask, [on(TERN, "TERN"), on(SKIFF, "SKIFF")]);

		expect(sent.map((one) => one.to)).toEqual([["@CCCC0003"]]);
		expect(ask.asked).toEqual([far(SKIFF, "SKIFF")]);
		expect(ask.refused).toEqual([far(TERN, "TERN")]);
	});

	it("names the hypha each was on, where a call sealed several", () => {
		const { transport, sent } = sending();
		const ask: SealedParksAsk = { ids: [OPEN, SEALED], how: "retired" };

		wakeSealed(peer, transport, ask, [on(TERN, "TERN", { quest: OPEN })]);

		expect(sent[0]?.text).toContain(
			"(HARBOR, which retired its hypha QEST-20261216-OSPREY;",
		);
		expect(ask.asked).toEqual([far(TERN, "TERN", OPEN)]);
	});

	it("answers nothing where this session is not on the mesh", () => {
		const { transport, sent } = sending();
		const ask = asking();

		wakeSealed(undefined, transport, ask, [on(TERN, "TERN")]);

		expect(sent).toEqual([]);
		expect(ask.asked).toBeUndefined();
		expect(ask.refused).toBeUndefined();
	});
});
