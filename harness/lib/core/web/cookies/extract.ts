/**
 * Cookie extraction: reads encrypted cookies from the local
 * Chrome profile, decrypts them, and returns puppeteer-compatible
 * cookie objects.
 *
 * Handles __Host- prefix cookies and correct domain matching
 * per RFC 6265.
 */

import * as crypto from "node:crypto";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { tidyTree } from "../../../internal/files/remove-tree.ts";
import { sealedFolder } from "../sealed.ts";
import {
	type CookieKeys,
	getDecryptionKeys,
	isSetUp,
	KeyringSetupNeeded,
	StaleKeyError,
} from "./setup.ts";
import { type Resolves, reachesThisMachine } from "./this-machine.ts";

/** Microseconds between 1601-01-01 and 1970-01-01. */
const CHROME_EPOCH_OFFSET = 11644473600n * 1_000_000n;

/** Length of the SHA-256 hash prefix Chrome prepends to cookie values. */
const HASH_PREFIX_LENGTH = 32;

/** Cookie in puppeteer-compatible format. */
export interface PuppeteerCookie {
	name: string;
	value: string;
	domain: string;
	path: string;
	expires: number;
	httpOnly: boolean;
	secure: boolean;
	sameSite?: "Strict" | "Lax" | "None";
}

function chromeDataDir(): string {
	if (process.platform === "darwin") {
		return path.join(
			os.homedir(),
			"Library",
			"Application Support",
			"Google",
			"Chrome",
		);
	}
	return path.join(os.homedir(), ".config", "google-chrome");
}

function findCookiesDb(): string | null {
	const base = chromeDataDir();
	const defaultDb = path.join(base, "Default", "Cookies");
	if (fs.existsSync(defaultDb)) return defaultDb;

	try {
		const entries = fs.readdirSync(base).sort();
		for (const entry of entries) {
			if (entry.startsWith("Profile ")) {
				const db = path.join(base, entry, "Cookies");
				if (fs.existsSync(db)) return db;
			}
		}
	} catch {
		/* Chrome data dir unreadable: no profile found */
	}
	return null;
}

/**
 * Whether this machine holds a browser profile of the person's: a
 * Chrome profile with a cookie file. A machine made for the work holds
 * none, so no setup there brings a sign-in, and its read of a page
 * behind one is asked of the person's own machine (`../at-home.ts`).
 */
export function holdsProfile(): boolean {
	return findCookiesDb() !== null;
}

/**
 * What came of opening one cookie: its value, no key for its
 * version, or a key that would not open it.
 */
export type Decrypted =
	| { value: string }
	| { missing: keyof CookieKeys }
	| { failed: true };

/** Open one cookie value with the key for the version that sealed it. */
export function decryptCookieValue(
	encryptedValue: Buffer,
	keys: CookieKeys,
): Decrypted {
	if (encryptedValue.length < 4) return { failed: true };

	const prefix = encryptedValue.slice(0, 3).toString("ascii");
	if (prefix !== "v10" && prefix !== "v11") {
		return { value: encryptedValue.toString("utf-8") };
	}
	const key = keys[prefix];
	if (!key) return { missing: prefix };

	const value = decrypt(encryptedValue.slice(3), key);
	return value === null ? { failed: true } : { value };
}

function decrypt(ciphertext: Buffer, key: Buffer): string | null {
	const iv = Buffer.alloc(16, 0x20);

	try {
		const decipher = crypto.createDecipheriv("aes-128-cbc", key, iv);
		const decrypted = Buffer.concat([
			decipher.update(ciphertext),
			decipher.final(),
		]);
		if (decrypted.length > HASH_PREFIX_LENGTH) {
			return decrypted.slice(HASH_PREFIX_LENGTH).toString("utf-8");
		}
		return decrypted.toString("utf-8");
	} catch {
		/* Decryption failed: wrong key or corrupted value */
		return null;
	}
}

function cookieHostKeys(hostname: string): string[] {
	const keys = [hostname];
	const parts = hostname.split(".");
	for (let i = 0; i < parts.length - 1; i++) {
		keys.push(`.${parts.slice(i).join(".")}`);
	}
	return keys;
}

interface CookieRow {
	name: string;
	encrypted_value: Buffer;
	host_key: string;
	path: string;
	expires_utc: bigint;
	is_secure: number;
	is_httponly: number;
	samesite: number;
}

/** How long a copy another pi left may stand before it is taken as left behind. */
const COPY_LEFT_MS = 60 * 60_000;

/** A copy as it was named in the temporary folder until 16 December 2026. */
const FORMER_COPY = /^pi-chrome-cookies-\d+\.db(-wal|-shm)?$/;

/**
 * Removes the copies an earlier pi left in the temporary folder, each
 * every site's cookies where a fenced command reads: one killed
 * mid-query, or whose query's module wouldn't load, left its own. By
 * name and never through one, so a link a command laid there is the
 * most that goes.
 */
function removeFormerCopies(): void {
	const temp = os.tmpdir();
	const named = fs.existsSync(temp) ? fs.readdirSync(temp) : [];
	for (const name of named.filter((name) => FORMER_COPY.test(name))) {
		try {
			fs.unlinkSync(path.join(temp, name));
		} catch {
			// Taken meanwhile, or no file: nothing of the person's is there.
		}
	}
}

/**
 * Removes the folder one copy was made in. Its few files are pi's own,
 * in a folder no command writes, so they go one by one with nothing
 * walked; only where that fails does the system's `rm` take the tree.
 */
function removeCopy(folder: string): void {
	try {
		for (const name of fs.readdirSync(folder)) {
			fs.unlinkSync(path.join(folder, name));
		}
		fs.rmdirSync(folder);
	} catch {
		tidyTree(folder);
	}
}

/**
 * A copy of Chrome's cookie file to query, since Chrome holds its own
 * locked, and what removes it. It is the whole file, every site's
 * cookies, so it is made in a folder of its own within the one the
 * fence hides (`../sealed.ts`), never the temporary folder, where a
 * fenced command would read it or lay a link at its name first.
 * Nothing where that folder can't be made: no cookie is read then. A
 * copy a pi killed mid-query left there goes with the next one made.
 *
 * A reader that runs with the person's home hidden, as the program the
 * person's own machine runs for another's read does, names the folder
 * itself, `into`: one no other account's command reads, as a
 * temporary folder of its run's own, made the reader's alone here.
 */
export function copiedAside(
	dbPath: string,
	into?: string,
): { db: string; remove: () => void } | undefined {
	removeFormerCopies();
	if (into !== undefined) fs.mkdirSync(into, { recursive: true, mode: 0o700 });
	const copies = into ?? sealedFolder("cookies");
	if (copies === undefined) return undefined;
	for (const left of fs.readdirSync(copies)) {
		const at = path.join(copies, left);
		const made = fs.lstatSync(at, { throwIfNoEntry: false })?.mtimeMs;
		if (made !== undefined && Date.now() - made > COPY_LEFT_MS) removeCopy(at);
	}
	const folder = fs.mkdtempSync(path.join(copies, "query-"));
	const db = path.join(folder, "Cookies");
	const remove = () => removeCopy(folder);
	try {
		fs.copyFileSync(dbPath, db);
		for (const suffix of ["-wal", "-shm"]) {
			const src = dbPath + suffix;
			if (fs.existsSync(src)) fs.copyFileSync(src, db + suffix);
		}
	} catch (error) {
		remove();
		throw error;
	}
	return { db, remove };
}

async function queryCookies(
	dbPath: string,
	hostKeys: string[],
	into?: string,
): Promise<CookieRow[]> {
	const copy = copiedAside(dbPath, into);
	if (copy === undefined) return [];

	const placeholders = hostKeys.map(() => "?").join(", ");
	const sql = `
		SELECT name, encrypted_value, host_key, path,
		       expires_utc, is_secure, is_httponly, samesite
		FROM cookies
		WHERE host_key IN (${placeholders})
	`;

	// The copy goes however the query ends, a module that won't load
	// included, so none outlasts its one query.
	try {
		// We lazy-import sqlite3 because it's a native module and
		// we only want to load it when cookies are actually needed,
		// not on every extension load.
		const sqlite3 = await import("sqlite3");
		const db = new sqlite3.default.Database(
			copy.db,
			sqlite3.default.OPEN_READONLY,
		);
		return await new Promise((resolve, reject) => {
			db.all(sql, hostKeys, (err: Error | null, rows: CookieRow[]) => {
				db.close();
				if (err) reject(err);
				else resolve(rows || []);
			});
		});
	} finally {
		copy.remove();
	}
}

const SAMESITE_MAP: Record<number, "Strict" | "Lax" | "None" | undefined> = {
	[-1]: undefined,
	0: "None",
	1: "Lax",
	2: "Strict",
};

/**
 * Read Chrome cookies for a URL, decrypt them, and return in
 * puppeteer-compatible format. Returns an empty array if the key
 * hasn't been set up, the profile can't be found, or decryption
 * fails. `into` names the folder the cookie file is copied into, for
 * a reader that has no sealed one ({@link copiedAside}).
 *
 * None is returned for a page this machine itself serves, or whose
 * name this machine's resolver gives no address for, and the cookie
 * file is not read for one: a server there may take a cookie as
 * proof that the browser is the person's own (`this-machine.ts`).
 * `resolves` gives a name's addresses, for a case that has no
 * resolver to ask.
 */
export async function getCookiesForUrl(
	url: string,
	into?: string,
	resolves?: Resolves,
): Promise<PuppeteerCookie[]> {
	const dbPath = findCookiesDb();
	if (!dbPath) return [];

	const keys = getDecryptionKeys();
	if (!keys.v10 && !keys.v11) return [];

	const parsed = new URL(url);
	if (await reachesThisMachine(parsed.hostname, resolves)) return [];
	const hostKeys = cookieHostKeys(parsed.hostname);

	const rows = await queryCookies(dbPath, hostKeys, into);
	if (rows.length === 0) return [];

	let decryptFailures = 0;
	let missingKeyring = false;
	const cookies: PuppeteerCookie[] = [];
	for (const row of rows) {
		const opened = decryptCookieValue(row.encrypted_value, keys);
		if ("missing" in opened) {
			missingKeyring = true;
			continue;
		}
		if ("failed" in opened) {
			decryptFailures++;
			continue;
		}
		const { value } = opened;

		const expiresUtc = BigInt(row.expires_utc);
		const expires =
			expiresUtc === 0n
				? -1
				: Number((expiresUtc - CHROME_EPOCH_OFFSET) / 1_000_000n);

		cookies.push({
			name: row.name,
			value,
			domain: row.host_key,
			path: row.path,
			expires,
			httpOnly: row.is_httponly === 1,
			secure: row.is_secure === 1,
			sameSite: SAMESITE_MAP[row.samesite],
		});
	}

	// Half a site's cookies is a signed-out session that looks signed
	// in, so a cookie the keyring sealed is reported even when others
	// opened.
	if (missingKeyring) throw new KeyringSetupNeeded();
	if (cookies.length === 0 && decryptFailures > 0 && isSetUp()) {
		throw new StaleKeyError();
	}

	return cookies;
}
