/**
 * A hypha sealed while a session parked on it sleeps where no wake
 * file reaches: the mesh sends that session its ending's ask, which its
 * node wakes it for, and says whom it asked.
 */

import { describe, expect, it } from "vitest";
import { wakeSealed } from "../../../extensions/mesh-workflow/peer/wake-sealed.ts";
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

/** A presence as a session on a hypha says it, parked unless told. */
function on(
	session: string,
	signature: string,
	more: Partial<Presence> = {},
): Presence {
	return {
		session,
		addresses: [signature],
		quest: SEALED,
		state: "parked",
		...more,
	} as unknown as Presence;
}

const TERN = "01a27d63-0000-7000-8000-0000bbbb0002";
const SKIFF = "01a27d63-0000-7000-8000-0000cccc0003";

const asking = (): SealedParksAsk => ({ ids: [SEALED], how: "concluded" });

describe("a hypha sealed with sessions parked on it", () => {
	it("sends each its ending's ask at the address only it has", () => {
		const { transport, sent } = sending();
		const ask = asking();

		wakeSealed(peer, transport, ask, [on(TERN, "TERN"), on(SKIFF, "SKIFF")]);

		expect(sent.map((one) => [one.from, one.intent, one.to])).toEqual([
			["HARBOR", "pivot", ["@BBBB0002"]],
			["HARBOR", "pivot", ["@CCCC0003"]],
		]);
		expect(sent[0]?.text).toMatch(
			/^This session is being ended \(HARBOR, which concluded its hypha QEST-20261216-KESTRL\)\./,
		);
		expect(ask.asked).toEqual(["TERN", "SKIFF"]);
		expect(ask.refused).toEqual([]);
	});

	it("asks only a session that is parked, on that hypha, and not ended", () => {
		const { transport, sent } = sending();
		const ask = asking();

		wakeSealed(peer, transport, ask, [
			on(TERN, "TERN", { state: "listening" }),
			on(SKIFF, "SKIFF", { quest: OPEN }),
			on("01a27d63-0000-7000-8000-0000dddd0004", "OSPREY", {
				ended: "2026-12-16T13:00:00.000Z",
			}),
			on("01a27d63-0000-7000-8000-0000eeee0005", "KESTREL", {}),
			{ ...on(peer.session, "HARBOR") },
		]);

		expect(sent.map((one) => one.to)).toEqual([["@EEEE0005"]]);
		expect(ask.asked).toEqual(["KESTREL"]);
	});

	it("leaves one its sealer woke by its file, which ends at its looks", () => {
		const { transport, sent } = sending();
		const ask = asking();

		wakeSealed(
			peer,
			transport,
			ask,
			[on(TERN, "TERN"), on(SKIFF, "SKIFF")],
			(session) => session === TERN,
		);

		expect(sent.map((one) => one.to)).toEqual([["@CCCC0003"]]);
		expect(ask.asked).toEqual(["SKIFF"]);
	});

	it("says which it couldn't ask, and still asks the rest", () => {
		const { transport, sent } = sending((to) => to === "@BBBB0002");
		const ask = asking();

		wakeSealed(peer, transport, ask, [on(TERN, "TERN"), on(SKIFF, "SKIFF")]);

		expect(sent.map((one) => one.to)).toEqual([["@CCCC0003"]]);
		expect(ask.asked).toEqual(["SKIFF"]);
		expect(ask.refused).toEqual(["TERN"]);
	});

	it("names the hypha each was on, where a call sealed several", () => {
		const { transport, sent } = sending();
		const ask: SealedParksAsk = { ids: [OPEN, SEALED], how: "retired" };

		wakeSealed(peer, transport, ask, [on(TERN, "TERN", { quest: OPEN })]);

		expect(sent[0]?.text).toContain(
			"(HARBOR, which retired its hypha QEST-20261216-OSPREY)",
		);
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
