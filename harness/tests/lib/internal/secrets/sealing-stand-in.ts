/**
 * A stand-in for the sealing the passwords daemon does on the person's
 * own machine, for the cases here: RFC 9180's sending side, base mode,
 * one seal, in the suite `hpke.ts` opens. The daemon takes it whole
 * from a library; this is only as much of it as a case needs.
 */

import {
	createCipheriv,
	createPublicKey,
	diffieHellman,
	generateKeyPairSync,
} from "node:crypto";
import { hpkeKeys } from "../../../../lib/internal/secrets/hpke.ts";
import {
	type Shown,
	shownAs,
} from "../../../../lib/internal/secrets/sealed.ts";

/** `value` sealed to `sealedTo` for what a row showed, as `sealed` says it. */
export function sealedAsTheDaemonWould(
	sealedTo: string,
	value: string,
	shown: Shown,
): string {
	const theirs = createPublicKey({
		key: { kty: "OKP", crv: "X25519", x: sealedTo },
		format: "jwk",
	});
	const { publicKey, privateKey } = generateKeyPairSync("x25519");
	const enc = Buffer.from(
		String(publicKey.export({ format: "jwk" }).x),
		"base64url",
	);
	const { key, nonce } = hpkeKeys(
		diffieHellman({ privateKey, publicKey: theirs }),
		enc,
		Buffer.from(sealedTo, "base64url"),
		shownAs(shown),
	);
	const cipher = createCipheriv("chacha20-poly1305", key, nonce, {
		authTagLength: 16,
	});
	return Buffer.concat([
		enc,
		cipher.update(Buffer.from(value, "utf8")),
		cipher.final(),
		cipher.getAuthTag(),
	]).toString("base64url");
}
