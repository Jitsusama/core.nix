/**
 * A Chrome profile of a test's own, standing where the person's would:
 * a home folder holding the cookie file Chrome keeps, with the cookies
 * a case names in it, so a case reads cookies by the road pi does, the
 * file's copy and query included, and never from the account's own
 * browser.
 *
 * A value is kept as Chrome kept one before it sealed them, which the
 * reader takes as it stands. The profile is laid out as Chrome lays
 * one on Linux, where a cookie so kept is read with no key of a
 * keyring's; a Mac's reader wants its cached key before any row, so
 * a case that uses this holds on Linux alone, where the package's
 * tests run.
 */

import { mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { removeTree } from "../../../../../lib/internal/files/remove-tree.ts";

/** A cookie the profile holds, as a case names it. */
export interface KeptCookie {
	/** The host it is kept for, as Chrome keys it: a name, or one led by a dot. */
	readonly host: string;
	readonly name: string;
	readonly value: string;
}

/** The profile a case made, and how the process is put back after it. */
export interface ChromeProfile {
	/** The home folder the profile lies in. */
	readonly home: string;
	/** Puts back the home the process had before, and removes this one. */
	restore(): void;
}

const TABLE =
	"CREATE TABLE cookies (name TEXT, encrypted_value BLOB, host_key TEXT, " +
	"path TEXT, expires_utc INTEGER, is_secure INTEGER, is_httponly INTEGER, " +
	"samesite INTEGER)";

const ROW = "INSERT INTO cookies VALUES (?, ?, ?, '/', 0, 0, 1, 2)";

/** Where Chrome keeps its cookie file under `home`, on Linux. */
function cookieFile(home: string): string {
	return join(home, ".config", "google-chrome", "Default", "Cookies");
}

/** Writes the cookie file as Chrome lays it out, with `cookies` in it. */
async function written(file: string, cookies: readonly KeptCookie[]) {
	const sqlite3 = (await import("sqlite3")).default;
	const db = new sqlite3.Database(file);
	const run = (sql: string, values: readonly unknown[] = []) =>
		new Promise<void>((done, failed) => {
			db.run(sql, values, (err: Error | null) => (err ? failed(err) : done()));
		});
	await run(TABLE);
	for (const { name, value, host } of cookies) {
		await run(ROW, [name, Buffer.from(value, "utf8"), host]);
	}
	await new Promise<void>((done) => db.close(() => done()));
}

/**
 * Makes a home folder holding a Chrome profile with `cookies`, and
 * makes it this process's home: pi's state lies under it as it does
 * under the person's, so the folder pi copies the cookie file into is
 * the one a fence hides.
 */
export async function chromeProfile(
	cookies: readonly KeptCookie[],
): Promise<ChromeProfile> {
	const home = mkdtempSync(join(tmpdir(), "chrome-profile-"));
	const file = cookieFile(home);
	mkdirSync(dirname(file), { recursive: true });
	await written(file, cookies);

	const before = {
		HOME: process.env.HOME,
		XDG_STATE_HOME: process.env.XDG_STATE_HOME,
	};
	process.env.HOME = home;
	process.env.XDG_STATE_HOME = join(home, ".local", "state");
	return {
		home,
		restore: () => {
			for (const [name, value] of Object.entries(before)) {
				if (value === undefined) delete process.env[name];
				else process.env[name] = value;
			}
			removeTree(home);
		},
	};
}
