/**
 * How often the environment is listed for its credentials as one
 * presence is read: once for the record, however many of its fields
 * are scrubbed. Every session reads every presence each minute, and a
 * listing for each field of each record was most of what an idle one
 * cost where the environment is large. Its credential is made as the
 * case runs, so the repository holds none.
 */
import { randomBytes } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { scrubbedMark } from "../../../../lib/internal/secrets/secrets.ts";
import {
	createPresences,
	type Presence,
	presenceFileName,
	presenceFrom,
} from "../../../../lib/mesh/presence.ts";
import { presence, rootEachTest, session } from "./support/presences.ts";

const fresh = () => `z9${randomBytes(19).toString("hex")}`;
const real = process.env;

afterEach(() => {
	process.env = real;
});

/** Stands an environment in for the process's, and says how often it was listed. */
function listingsOf(held: Record<string, string>): () => number {
	let listings = 0;
	process.env = new Proxy(
		{ ...real, ...held },
		{
			ownKeys(target) {
				listings += 1;
				return Reflect.ownKeys(target);
			},
		},
	);
	return () => listings;
}

describe("a presence read from outside", () => {
	it("lists the environment once for every field it scrubs", () => {
		const token = fresh();
		const listings = listingsOf({ KESTREL_TOKEN: token });
		const at = "2026-12-16T13:00:00.000Z";

		const read = presenceFrom({
			session,
			addresses: ["K3STRL"],
			groups: [],
			code: { runs: "aaaa", since: at, why: "its links moved" },
			strip: {
				landed: { text: "the fence fix", at },
				now: { text: `signing in with ${token}`, at },
				waitingOn: { text: "the gate", at },
			},
		});

		expect(read?.strip?.now?.text).toBe(
			`signing in with ${scrubbedMark("KESTREL_TOKEN")}`,
		);
		expect(read?.code?.why).toBe("its links moved");
		expect(listings()).toBe(1);
	});
});

describe("a folder of presences listed", () => {
	const root = rootEachTest("presence-listed-once-");
	const at = "2026-12-18T11:00:00.000Z";
	/** Lays a peer's presence as its file, doing `text` now. */
	const lay = (peer: string, text: string): void =>
		writeFileSync(
			join(root(), presenceFileName(peer)),
			JSON.stringify(presence({ session: peer, strip: { now: { text, at } } })),
		);
	const doing = (one: Presence) => one.strip?.now?.text;

	it("lists the environment once a listing, however many presences are laid anew", async () => {
		const token = fresh();
		const presences = createPresences(root());
		for (const peer of ["s-1", "s-2", "s-3"]) lay(peer, "the gate");
		const listings = listingsOf({ KESTREL_TOKEN: token });

		const first = await presences.listed();
		const offThread = listings();
		for (const peer of ["s-1", "s-2", "s-3"]) lay(peer, `sends ${token}`);
		const anew = presences.all();

		expect(first.map(doing)).toEqual(new Array(3).fill("the gate"));
		expect(anew.map(doing)).toEqual(
			new Array(3).fill(`sends ${scrubbedMark("KESTREL_TOKEN")}`),
		);
		expect(offThread, "listings for three read off the thread").toBe(1);
		expect(listings() - offThread, "and for three read on it").toBe(1);
	});
});
