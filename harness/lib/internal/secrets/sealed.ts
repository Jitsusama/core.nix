/**
 * A released value sealed to one key: how a secret crosses from the
 * person's own machine to the machine its command runs on, read by
 * nothing on the way.
 *
 * The session that asks makes an X25519 key for the one ask and keeps
 * its private half in memory alone. The public half goes home in the
 * ask as `sealedTo`, its 32 raw bytes as base64url. On the person's
 * yes the passwords daemon there seals the value to it with HPKE (RFC
 * 9180, base mode, DHKEM(X25519, HKDF-SHA256), HKDF-SHA256,
 * ChaCha20Poly1305; hpke.ts) and answers `sealed`: the sender's
 * one-use key and the ciphertext with its tag, as base64url. What
 * the node carries, what lies in the session's inbox and what a log
 * keeps of either is that sealing, which opens for nobody once the
 * private half is gone.
 *
 * The sealing is bound to what the row showed, as HPKE's `info`: the
 * item, the variable, the folder and each word of the command. So a
 * value opens only for the command the person read, and a body
 * changed on the way home leaves a value that opens for nothing.
 *
 * A key opens once. Its private half is let go at the first try,
 * whether that opened or not, so a second answer under the same ask
 * opens nothing.
 */

import { generateKeyPairSync, type KeyObject } from "node:crypto";
import { hpkeOpen } from "./hpke.ts";

/** How a sealing's `info` opens, so no other use of the suite reads as one. */
const SEALED_AS = "secret-ask sealed v1";

/** What the person's row showed of an ask, which its sealing is bound to. */
export interface Shown {
	/** The reference of the item released. */
	readonly item: string;
	/** The variable the value stands in. */
	readonly given: string;
	/** The folder the command runs in, on the machine that asked. */
	readonly tree: string;
	/** The command, as words. */
	readonly argv: readonly string[];
}

/**
 * What a row showed as the bytes a sealing is bound to: the opening
 * words, then the item, the variable, the folder and each word of the
 * command in order, each as its length in bytes, four bytes with the
 * largest first, and then its UTF-8 bytes. Said by length, so no two
 * commands read alike however their words are split.
 */
export function shownAs(shown: Shown): Buffer {
	const parts = [shown.item, shown.given, shown.tree, ...shown.argv];
	return Buffer.concat([
		Buffer.from(SEALED_AS),
		...parts.flatMap((part) => {
			const bytes = Buffer.from(part, "utf8");
			const length = Buffer.alloc(4);
			length.writeUInt32BE(bytes.length);
			return [length, bytes];
		}),
	]);
}

/** A key made for one ask, which opens one sealing. */
export interface OneUseKey {
	/** Its public half, as an ask says it. */
	readonly sealedTo: string;
	/**
	 * The value `sealed` holds for what the row `shown` showed, or
	 * nothing when it doesn't open. The private half is let go here,
	 * so a second call opens nothing.
	 */
	open(sealed: string, shown: Shown): Buffer | undefined;
}

/** A new key for one ask, its private half held here alone. */
export function oneUseKey(): OneUseKey {
	const pair = generateKeyPairSync("x25519");
	let mine: KeyObject | undefined = pair.privateKey;
	return {
		sealedTo: String(pair.publicKey.export({ format: "jwk" }).x),
		open(sealed, shown) {
			const key = mine;
			mine = undefined;
			if (key === undefined || !/^[A-Za-z0-9_-]+$/.test(sealed)) {
				return undefined;
			}
			return hpkeOpen(
				key,
				Buffer.from(sealed, "base64url"),
				shownAs(shown),
				Buffer.alloc(0),
			);
		},
	};
}
