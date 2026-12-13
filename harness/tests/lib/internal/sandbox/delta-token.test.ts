/**
 * Delta's token for the fence comes from mint at most once a quarter
 * hour, is minted fresh when it has under two hours left, and is never
 * handed on spent, malformed or missing. It is asked for the change
 * host the machine's config names, and of nobody where it names none.
 */

import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	ASK_EVERY_MS,
	deltaTokens,
	deltaVariables,
	expiresAt,
	FRESH_BELOW_MS,
	type MintAsk,
	mintEnvironment,
	toldChangeHost,
} from "../../../../lib/internal/sandbox/delta-token.ts";

const HOUR = 60 * 60_000;

/** The change host every source here is told, unless a case says. */
const HOST = "changes.tideline.example";

/**
 * The token a source told {@link HOST} hands on, each time it is asked:
 * what most cases judge, the host it goes beside judged by its own.
 */
function tokensFrom(
	ask: MintAsk,
	now: () => number,
	unowned: () => "namespace" | "unread" | undefined = () => undefined,
): () => string | undefined {
	const source = deltaTokens(ask, now, unowned, () => HOST);
	return () => source()?.token;
}

/** A JWT whose claims are `claims`, its signature made up. */
function jwt(claims: unknown): string {
	const part = (value: unknown) =>
		Buffer.from(JSON.stringify(value)).toString("base64url");
	return `${part({ alg: "RS256" })}.${part(claims)}.c2lnbmF0dXJl`;
}

/** A token expiring `at` milliseconds after the epoch. */
function expiring(at: number): string {
	return jwt({ exp: at / 1000, sub: "the person" });
}

/** A mint answering `answers` in turn, saying whether each ask was fresh. */
function mint(...answers: Array<string | Error>) {
	const asked: boolean[] = [];
	const hosts: string[] = [];
	const ask: MintAsk = (fresh, host) => {
		const answer = answers[Math.min(asked.length, answers.length - 1)];
		asked.push(fresh);
		hosts.push(host);
		if (answer instanceof Error) throw answer;
		return answer ?? "";
	};
	return { ask, asked, hosts };
}

describe("Delta's tokens from mint", () => {
	it("are mint's cached answer, asked for once a quarter hour", () => {
		const token = expiring(24 * HOUR);
		const { ask, asked } = mint(`${token}\n`);
		let now = 0;
		const tokens = tokensFrom(ask, () => now);
		expect(tokens()).toBe(token);
		now = ASK_EVERY_MS - 1;
		expect(tokens()).toBe(token);
		expect(asked).toEqual([false]);
		now = ASK_EVERY_MS;
		tokens();
		expect(asked).toEqual([false, false]);
	});

	it("are minted fresh when mint's cached one has under two hours left", () => {
		const nearlySpent = expiring(FRESH_BELOW_MS - 1);
		const fresh = expiring(24 * HOUR);
		const { ask, asked } = mint(nearlySpent, fresh);
		expect(tokensFrom(ask, () => 0)()).toBe(fresh);
		expect(asked).toEqual([false, true]);
	});

	it("are asked again before the quarter hour once the one held runs low", () => {
		const { ask, asked } = mint(
			expiring(FRESH_BELOW_MS + 60_000),
			expiring(24 * HOUR),
		);
		let now = 0;
		const tokens = tokensFrom(ask, () => now);
		tokens();
		now = 2 * 60_000;
		tokens();
		expect(asked.length).toBe(2);
	});

	it("still hand on a short-lived one when no fresh one comes, but never a spent one", () => {
		const short = expiring(HOUR);
		expect(tokensFrom(mint(short, new Error("no")).ask, () => 0)()).toBe(short);
		const spent = expiring(HOUR);
		expect(tokensFrom(mint(spent, spent).ask, () => HOUR)()).toBeUndefined();
	});

	it("keep a short-lived one until the quarter hour when no fresh one comes, not asking on every command", () => {
		const short = expiring(HOUR);
		const { ask, asked } = mint(short, new Error("no"));
		let now = 0;
		const tokens = tokensFrom(ask, () => now);
		expect(tokens()).toBe(short);
		now = ASK_EVERY_MS - 1;
		expect(tokens()).toBe(short);
		expect(asked).toEqual([false, true]);
		now = ASK_EVERY_MS;
		tokens();
		expect(asked).toEqual([false, true, false, true]);
	});

	it("ask again once a short-lived one runs out, even before the quarter hour", () => {
		const soon = expiring(60_000);
		const { ask, asked } = mint(soon, new Error("no"));
		let now = 0;
		const tokens = tokensFrom(ask, () => now);
		expect(tokens()).toBe(soon);
		now = 60_000;
		expect(tokens()).toBeUndefined();
		expect(asked).toEqual([false, true, false, true]);
	});

	it("are none where mint gives none, and it isn't asked again at once", () => {
		const { ask, asked } = mint(new Error("spawnSync mint ENOENT"));
		const tokens = tokensFrom(ask, () => 0);
		expect(tokens()).toBeUndefined();
		expect(tokens()).toBeUndefined();
		expect(asked).toEqual([false, true]);
	});

	it("aren't asked of mint where no owner can be trusted, for either cause, nor once it's gone", () => {
		for (const why of ["namespace", "unread"] as const) {
			const { ask, asked } = mint(expiring(24 * HOUR));
			let now = 0;
			let unowned: typeof why | undefined = why;
			const tokens = tokensFrom(
				ask,
				() => now,
				() => unowned,
			);
			expect(tokens(), `the token handed on, ${why}`).toBeUndefined();
			now = ASK_EVERY_MS;
			expect(tokens(), `a quarter hour on, ${why}`).toBeUndefined();
			expect(asked, `mint asked, ${why}`).toEqual([]);
			// Trusted again, mint is asked at the next quarter hour, not before.
			unowned = undefined;
			now = 2 * ASK_EVERY_MS - 1;
			expect(tokens(), `before the quarter hour, ${why}`).toBeUndefined();
			now = 2 * ASK_EVERY_MS;
			expect(tokens(), `once trusted, ${why}`).toBeDefined();
			expect(asked, `mint asked once trusted, ${why}`).toEqual([false]);
		}
	});

	it("are none when mint answers with something other than a token", () => {
		for (const answer of [
			"",
			"not a token",
			"a.b",
			`${expiring(24 * HOUR)} extra`,
			"$(rm -rf ~).e30.x",
			jwt({ sub: "no expiry" }),
			jwt({ exp: "tomorrow" }),
			"bm90IGpzb24.bm90IGpzb24.bm90IGpzb24",
			jwt({ exp: 24 * 3600, pad: "x".repeat(9000) }),
		]) {
			expect(tokensFrom(mint(answer).ask, () => 0)(), answer).toBeUndefined();
		}
	});

	// The package holds no host's name: the machine's config tells it.
	it("are asked for the change host the machine is told, and handed on beside it", () => {
		const token = expiring(24 * HOUR);
		const { ask, hosts } = mint(token);
		const source = deltaTokens(
			ask,
			() => 0,
			() => undefined,
			() => "changes.shoal.example",
		);
		expect(source()).toEqual({ token, host: "changes.shoal.example" });
		expect(hosts).toEqual(["changes.shoal.example"]);
	});

	it("aren't asked of mint on a machine told no change host, until it is told one", () => {
		const { ask, asked } = mint(expiring(24 * HOUR));
		let now = 0;
		let told: string | undefined;
		const source = deltaTokens(
			ask,
			() => now,
			() => undefined,
			() => told,
		);
		expect(source(), "told no host").toBeUndefined();
		expect(asked, "mint asked, told no host").toEqual([]);
		told = HOST;
		now = ASK_EVERY_MS - 1;
		expect(source(), "before the quarter hour").toBeUndefined();
		now = ASK_EVERY_MS;
		expect(source()?.host, "once told").toBe(HOST);
		expect(asked, "mint asked once told").toEqual([false]);
	});

	it("are never handed on beside a host they weren't minted for", () => {
		const first = expiring(24 * HOUR);
		const second = expiring(25 * HOUR);
		const { ask, hosts } = mint(first, second);
		let now = 0;
		let told = "changes.tideline.example";
		const source = deltaTokens(
			ask,
			() => now,
			() => undefined,
			() => told,
		);
		source();
		told = "changes.shoal.example";
		now = ASK_EVERY_MS - 1;
		expect(source(), "within the quarter hour").toEqual({
			token: first,
			host: "changes.tideline.example",
		});
		now = ASK_EVERY_MS;
		expect(source(), "at the quarter hour").toEqual({
			token: second,
			host: "changes.shoal.example",
		});
		expect(hosts).toEqual([
			"changes.tideline.example",
			"changes.shoal.example",
		]);
	});
});

describe("the change host a machine is told", () => {
	const home = mkdtempSync(join(tmpdir(), "told-change-host-"));
	const file = join(home, ".config", "pi", "agentic-harness.pi", "config.json");
	const told = (config: unknown) => {
		mkdirSync(dirname(file), { recursive: true });
		writeFileSync(file, JSON.stringify(config));
		return toldChangeHost(home);
	};

	it("is the one the home folder's own config names, and none where it names none or one out of shape", () => {
		expect(toldChangeHost(home), "no config").toBeUndefined();
		expect(
			told({ sections: { workplace: { changeHost: HOST } } }),
			"a host named",
		).toBe(HOST);
		expect(told({ sections: { workplace: {} } }), "none named").toBeUndefined();
		expect(
			told({ sections: { workplace: { changeHost: `https://${HOST}` } } }),
			"a host with its scheme",
		).toBeUndefined();
		writeFileSync(file, "{");
		expect(toldChangeHost(home), "a config that isn't JSON").toBeUndefined();
	});
});

describe("what mint runs with", () => {
	it("is who it runs as and where its broker listens, with a PATH of the system's folders alone", () => {
		const env = mintEnvironment(
			{
				HOME: "/home/p",
				USER: "p",
				LOGNAME: "p",
				XDG_RUNTIME_DIR: "/run/user/1000",
				PATH: "/home/p/src/repo/.direnv/bin:/usr/bin",
				WGH_TOKEN: "the person's",
				LD_PRELOAD: "/tmp/planted.so",
			},
			["/etc/profiles/per-user/p/bin", "/run/current-system/sw/bin"],
		);
		expect(env).toEqual({
			HOME: "/home/p",
			USER: "p",
			LOGNAME: "p",
			XDG_RUNTIME_DIR: "/run/user/1000",
			PATH: "/etc/profiles/per-user/p/bin:/run/current-system/sw/bin",
		});
	});
});

describe("a token's expiry", () => {
	it("is its exp claim, in milliseconds", () => {
		expect(expiresAt(jwt({ exp: 1795440000 }))).toBe(1795440000_000);
	});
});

describe("what a fenced command is handed for Delta", () => {
	it("is the token and the host it was minted for, or nothing", () => {
		expect(deltaVariables({ token: "t.o.k", host: HOST })).toEqual({
			WGH_TOKEN: "t.o.k",
			WGH_HOST: HOST,
		});
		expect(deltaVariables(undefined)).toEqual({});
	});
});
