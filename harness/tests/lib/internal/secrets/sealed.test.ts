/**
 * A value sealed on the person's own machine opens on the machine that
 * asked, once, and only for the command the row showed.
 */

import { createPrivateKey } from "node:crypto";
import { describe, expect, it } from "vitest";
import { hpkeOpen } from "../../../../lib/internal/secrets/hpke.ts";
import {
	oneUseKey,
	type Shown,
	shownAs,
} from "../../../../lib/internal/secrets/sealed.ts";
import { sealedAsTheDaemonWould } from "./sealing-stand-in.ts";

const SHOWN: Shown = {
	item: "op://Work/Registry/token",
	given: "NPM_TOKEN",
	tree: "/home/worker/trees/a-package",
	argv: ["npm", "publish"],
};

const VALUE = "npm_s3cret value/+\nwith a second line";

describe("a key made for one ask", () => {
	it("is said as 43 characters a body carries unchanged", () => {
		expect(oneUseKey().sealedTo).toMatch(/^[A-Za-z0-9_-]{43}$/);
	});

	it("is a new one each time", () => {
		expect(oneUseKey().sealedTo).not.toBe(oneUseKey().sealedTo);
	});

	it("opens what was sealed to it for what the row showed", () => {
		const key = oneUseKey();
		const sealed = sealedAsTheDaemonWould(key.sealedTo, VALUE, SHOWN);

		expect(key.open(sealed, SHOWN)?.toString("utf8")).toBe(VALUE);
	});

	it("opens once, and nothing after", () => {
		const key = oneUseKey();
		const sealed = sealedAsTheDaemonWould(key.sealedTo, VALUE, SHOWN);
		key.open(sealed, SHOWN);

		expect(key.open(sealed, SHOWN)).toBeUndefined();
	});

	it.each<[string, Partial<Shown>]>([
		["another command", { argv: ["npm", "publish", "--tag", "next"] }],
		["its words joined another way", { argv: ["npm publish"] }],
		["another folder", { tree: "/home/worker/trees/another" }],
		["another variable", { given: "NODE_AUTH_TOKEN" }],
		["another item", { item: "op://Work/Registry/other" }],
	])("opens nothing for %s than the row showed", (_what, over) => {
		const key = oneUseKey();
		const sealed = sealedAsTheDaemonWould(key.sealedTo, VALUE, SHOWN);

		expect(key.open(sealed, { ...SHOWN, ...over })).toBeUndefined();
	});

	it("opens nothing sealed to another key", () => {
		const sealed = sealedAsTheDaemonWould(oneUseKey().sealedTo, VALUE, SHOWN);

		expect(oneUseKey().open(sealed, SHOWN)).toBeUndefined();
	});

	it.each([
		["nothing", ""],
		["words that are no sealing", "the person said yes"],
		["a text too short to hold a key", "AAAA"],
	])("opens nothing of %s", (_what, sealed) => {
		expect(oneUseKey().open(sealed, SHOWN)).toBeUndefined();
	});
});

describe("a value the passwords daemon's own code sealed", () => {
	// Sealed once by the daemon (modules/passwords), to RFC 9180 A.2.1's
	// receiving key, and kept here as it came: the two ends are written
	// apart, in two languages, and this is where they are held together.
	const DAEMONS = {
		skRm: "8057991eef8f1f1af18f4a9491d16a1ce333f695d4db8e38da75975c4478e0fb",
		sealedTo: "QxDul9iMwfCIpVdsd6sM9cOseX89lROcbIS1QpxZZio",
		shown: {
			item: "op://Private/Release Test/password",
			given: "NPM_TOKEN",
			tree: "/home/worker/trees/a-package",
			argv: ["npm", "publish", "--tag next"],
		},
		sealed:
			"MMF7lDCgzMOttcdPeLwuI2njb4942RTw34oEe79FWVA6KsPr2Ws8I__anHba8kT7M3E2tkOFdWgMfhp2MAguW7z-",
		value: "tr0ub4dor & v\u00e4lue",
	};

	it("opens to the value, under what its row showed", () => {
		const mine = createPrivateKey({
			key: {
				kty: "OKP",
				crv: "X25519",
				d: Buffer.from(DAEMONS.skRm, "hex").toString("base64url"),
				x: DAEMONS.sealedTo,
			},
			format: "jwk",
		});

		const opened = hpkeOpen(
			mine,
			Buffer.from(DAEMONS.sealed, "base64url"),
			shownAs(DAEMONS.shown),
			Buffer.alloc(0),
		);

		expect(opened?.toString("utf8")).toBe(DAEMONS.value);
	});
});

describe("what the row showed, as a sealing is bound to it", () => {
	it("says each part by its length, so no two commands read alike", () => {
		const said = shownAs({
			item: "i",
			given: "G",
			tree: "/t",
			argv: ["a", "bc"],
		});

		expect(said.toString("latin1")).toBe(
			"secret-ask sealed v1" +
				"\0\0\0\u0001i" +
				"\0\0\0\u0001G" +
				"\0\0\0\u0002/t" +
				"\0\0\0\u0001a" +
				"\0\0\0\u0002bc",
		);
	});

	it("counts a part's bytes, not its characters", () => {
		const said = shownAs({
			item: "\u00e9",
			given: "G",
			tree: "/t",
			argv: ["a"],
		});

		expect(said.subarray(20, 26).toString("hex")).toBe("00000002c3a9");
	});
});
