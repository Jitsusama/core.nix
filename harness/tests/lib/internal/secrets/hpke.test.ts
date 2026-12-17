/**
 * The opening side of RFC 9180's HPKE, held to the RFC's own vector for
 * the suite a sealed secret crosses in: what a library that does the
 * whole construction seals, this opens.
 */

import { createPrivateKey, createPublicKey, diffieHellman } from "node:crypto";
import { describe, expect, it } from "vitest";
import { hpkeKeys, hpkeOpen } from "../../../../lib/internal/secrets/hpke.ts";

const hex = (text: string): Buffer => Buffer.from(text, "hex");

// RFC 9180, A.2.1: DHKEM(X25519, HKDF-SHA256), HKDF-SHA256,
// ChaCha20Poly1305, base mode.
const VECTOR = {
	info: hex("4f6465206f6e2061204772656369616e2055726e"),
	pkRm: hex("4310ee97d88cc1f088a5576c77ab0cf5c3ac797f3d95139c6c84b5429c59662a"),
	skRm: hex("8057991eef8f1f1af18f4a9491d16a1ce333f695d4db8e38da75975c4478e0fb"),
	enc: hex("1afa08d3dec047a643885163f1180476fa7ddb54c6a8029ea33f95796bf2ac4a"),
	key: hex("ad2744de8e17f4ebba575b3f5f5a8fa1f69c2a07f6e7500bc60ca6e3e3ec1c91"),
	baseNonce: hex("5c4d98150661b848853b547f"),
	pt: hex("4265617574792069732074727574682c20747275746820626561757479"),
	aad: hex("436f756e742d30"),
	ct: hex(
		"1c5250d8034ec2b784ba2cfd69dbdb8af406cfe3ff938e131f0def8c8b60b4db21993c62ce81883d2dd1b51a28",
	),
};

/** The vector's receiving key, as node holds one. */
function receiver() {
	return createPrivateKey({
		key: {
			kty: "OKP",
			crv: "X25519",
			d: VECTOR.skRm.toString("base64url"),
			x: VECTOR.pkRm.toString("base64url"),
		},
		format: "jwk",
	});
}

describe("HPKE's opening side", () => {
	it("opens the RFC's own first encryption", () => {
		const opened = hpkeOpen(
			receiver(),
			Buffer.concat([VECTOR.enc, VECTOR.ct]),
			VECTOR.info,
			VECTOR.aad,
		);

		expect(opened?.toString("hex")).toBe(VECTOR.pt.toString("hex"));
	});

	it("comes to the RFC's key and nonce from the two keys' shared point", () => {
		const sender = createPublicKey({
			key: { kty: "OKP", crv: "X25519", x: VECTOR.enc.toString("base64url") },
			format: "jwk",
		});
		const dh = diffieHellman({ privateKey: receiver(), publicKey: sender });

		const { key, nonce } = hpkeKeys(dh, VECTOR.enc, VECTOR.pkRm, VECTOR.info);

		expect(key.toString("hex")).toBe(VECTOR.key.toString("hex"));
		expect(nonce.toString("hex")).toBe(VECTOR.baseNonce.toString("hex"));
	});

	it.each<[string, { info?: Buffer; aad?: Buffer }]>([
		["another info", { info: Buffer.from("another") }],
		["another aad", { aad: Buffer.from("Count-1") }],
	])("opens nothing under %s", (_what, over) => {
		const opened = hpkeOpen(
			receiver(),
			Buffer.concat([VECTOR.enc, VECTOR.ct]),
			over.info ?? VECTOR.info,
			over.aad ?? VECTOR.aad,
		);

		expect(opened).toBeUndefined();
	});

	it("opens nothing of a text changed by one bit, or too short to be one", () => {
		const changed = Buffer.concat([VECTOR.enc, VECTOR.ct]);
		changed[40] = (changed[40] ?? 0) ^ 1;

		expect(
			hpkeOpen(receiver(), changed, VECTOR.info, VECTOR.aad),
		).toBeUndefined();
		expect(
			hpkeOpen(receiver(), VECTOR.enc, VECTOR.info, VECTOR.aad),
		).toBeUndefined();
	});
});
