/**
 * The opening side of HPKE (RFC 9180), base mode, for one suite:
 * DHKEM(X25519, HKDF-SHA256), HKDF-SHA256 and ChaCha20Poly1305, and
 * one message a key.
 *
 * A released value crosses from the person's own machine sealed this
 * way (sealed.ts). What seals it takes the whole construction from a
 * library; node holds only its parts (the curve, HMAC and the cipher),
 * so the receiving side is written here to the RFC, section by
 * section, and held to the RFC's own vector for the suite (A.2.1).
 * Only what opening one message needs is here: no other mode, no
 * exported secret, no second message under a key.
 */

import {
	createDecipheriv,
	createHmac,
	createPublicKey,
	diffieHellman,
	type KeyObject,
} from "node:crypto";

/** The bytes of a suite's shared point, its keys and its hash. */
const POINT_BYTES = 32;
/** The cipher's key, nonce and tag, in bytes. */
const KEY_BYTES = 32;
const NONCE_BYTES = 12;
const TAG_BYTES = 16;

/** The RFC's ids for the suite: its KEM, its KDF and its AEAD. */
const KEM_ID = 0x0020;
const KDF_ID = 0x0001;
const AEAD_ID = 0x0003;

/** A number as `bytes` bytes, the largest first (the RFC's I2OSP). */
function wide(value: number, bytes: number): Buffer {
	const said = Buffer.alloc(bytes);
	said.writeUIntBE(value, 0, bytes);
	return said;
}

const VERSION = Buffer.from("HPKE-v1");
const KEM_SUITE = Buffer.concat([Buffer.from("KEM"), wide(KEM_ID, 2)]);
const HPKE_SUITE = Buffer.concat([
	Buffer.from("HPKE"),
	wide(KEM_ID, 2),
	wide(KDF_ID, 2),
	wide(AEAD_ID, 2),
]);
const NOTHING = Buffer.alloc(0);

/** HKDF-SHA256's extract (RFC 5869, 2.2). */
function extract(salt: Buffer, ikm: Buffer): Buffer {
	return createHmac("sha256", salt).update(ikm).digest();
}

/** HKDF-SHA256's expand (RFC 5869, 2.3), for at most one hash of output. */
function expand(prk: Buffer, info: Buffer, bytes: number): Buffer {
	return createHmac("sha256", prk)
		.update(info)
		.update(Buffer.from([1]))
		.digest()
		.subarray(0, bytes);
}

/** The RFC's LabeledExtract (section 4). */
function labeledExtract(
	suite: Buffer,
	salt: Buffer,
	label: string,
	ikm: Buffer,
): Buffer {
	return extract(
		salt,
		Buffer.concat([VERSION, suite, Buffer.from(label), ikm]),
	);
}

/** The RFC's LabeledExpand (section 4). */
function labeledExpand(
	suite: Buffer,
	prk: Buffer,
	label: string,
	info: Buffer,
	bytes: number,
): Buffer {
	return expand(
		prk,
		Buffer.concat([wide(bytes, 2), VERSION, suite, Buffer.from(label), info]),
		bytes,
	);
}

/**
 * The cipher's key and nonce for one message, from the shared point
 * `dh` of the sender's one-use key `enc` and the receiver's key
 * `receiver`, both as their 32 raw bytes, under `info`: the KEM's
 * ExtractAndExpand (section 4.1) and the base mode's key schedule
 * (section 5.1). The same for the side that seals and the side that
 * opens.
 */
export function hpkeKeys(
	dh: Buffer,
	enc: Buffer,
	receiver: Buffer,
	info: Buffer,
): { readonly key: Buffer; readonly nonce: Buffer } {
	const shared = labeledExpand(
		KEM_SUITE,
		labeledExtract(KEM_SUITE, NOTHING, "eae_prk", dh),
		"shared_secret",
		Buffer.concat([enc, receiver]),
		POINT_BYTES,
	);
	// Base mode: no pre-shared key, so its id and the key are empty.
	const context = Buffer.concat([
		Buffer.from([0]),
		labeledExtract(HPKE_SUITE, NOTHING, "psk_id_hash", NOTHING),
		labeledExtract(HPKE_SUITE, NOTHING, "info_hash", info),
	]);
	const secret = labeledExtract(HPKE_SUITE, shared, "secret", NOTHING);
	return {
		key: labeledExpand(HPKE_SUITE, secret, "key", context, KEY_BYTES),
		nonce: labeledExpand(
			HPKE_SUITE,
			secret,
			"base_nonce",
			context,
			NONCE_BYTES,
		),
	};
}

/** A key's public half as its 32 raw bytes, which a private key's JWK says too. */
function rawOf(key: KeyObject): Buffer {
	return Buffer.from(String(key.export({ format: "jwk" }).x), "base64url");
}

/**
 * What `sealed` holds, opened with the X25519 private key `mine`, or
 * nothing when it doesn't open: `sealed` is the sender's one-use key,
 * 32 bytes, then the ciphertext and its tag, sealed to `mine`'s public
 * half under `info` and `aad`. Anything else opens nothing: a text too
 * short, one changed by a bit, another key, another `info` or `aad`.
 */
export function hpkeOpen(
	mine: KeyObject,
	sealed: Buffer,
	info: Buffer,
	aad: Buffer,
): Buffer | undefined {
	if (sealed.length < POINT_BYTES + TAG_BYTES) return undefined;
	const enc = sealed.subarray(0, POINT_BYTES);
	const text = sealed.subarray(POINT_BYTES, sealed.length - TAG_BYTES);
	const tag = sealed.subarray(sealed.length - TAG_BYTES);
	try {
		const sender = createPublicKey({
			key: { kty: "OKP", crv: "X25519", x: enc.toString("base64url") },
			format: "jwk",
		});
		const { key, nonce } = hpkeKeys(
			diffieHellman({ privateKey: mine, publicKey: sender }),
			enc,
			rawOf(mine),
			info,
		);
		const opening = createDecipheriv("chacha20-poly1305", key, nonce, {
			authTagLength: TAG_BYTES,
		});
		opening.setAAD(aad);
		opening.setAuthTag(tag);
		return Buffer.concat([opening.update(text), opening.final()]);
	} catch {
		// A point that is no key's, or a tag that doesn't hold: unopened.
		return undefined;
	}
}
