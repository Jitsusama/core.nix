/**
 * How often the environment is listed for its credentials as one
 * presence is read: once for the record, however many of its fields
 * are scrubbed. Every session reads every presence each minute, and a
 * listing for each field of each record was most of what an idle one
 * cost where the environment is large. Its credential is made as the
 * case runs, so the repository holds none.
 */
import { randomBytes } from "node:crypto";
import { afterEach, describe, expect, it } from "vitest";
import { scrubbedMark } from "../../../../lib/internal/secrets/secrets.ts";
import { presenceFrom } from "../../../../lib/mesh/presence.ts";
import { session } from "./support/presences.ts";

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
