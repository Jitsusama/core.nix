import { afterEach, describe, expect, it, vi } from "vitest";
import { reachesThisMachine } from "../../../../lib/core/web/cookies/this-machine.ts";

/**
 * Which hosts are this machine itself, as a URL says a host: the rule
 * the person's cookies are held back by, so it is told from the host
 * alone wherever it can be, and asks a resolver only for a name.
 */

/** A resolver that must not be asked: the host says enough. */
const unasked = async (name: string): Promise<readonly string[]> => {
	throw new Error(`${name} was asked of a resolver`);
};

/** The host a URL says, as the cookie copy reads it. */
const hostOf = (url: string): string => new URL(url).hostname;

afterEach(() => vi.useRealTimers());

describe("a host that is this machine itself", () => {
	it("is told by its name or address alone, in every form a URL takes", async () => {
		for (const url of [
			"http://localhost/",
			"http://LOCALHOST:8484/",
			"http://live.localhost/",
			"http://live.localhost./",
			"http://a.b.localhost/",
			"http://127.0.0.1/",
			"http://127.255.255.254/",
			"http://127.1/",
			"http://0x7f.0.0.1/",
			"http://2130706433/",
			"http://0.0.0.0/",
			"http://[::1]/",
			"http://[0:0:0:0:0:0:0:1]/",
			"http://[::]/",
			"http://[::ffff:127.0.0.1]/",
		]) {
			expect(await reachesThisMachine(hostOf(url), unasked), url).toBe(true);
		}
	});

	it("is not an address elsewhere, nor a name that only looks like it", async () => {
		const elsewhere = async () => ["203.0.113.7", "2001:db8::7"];

		for (const url of [
			"http://203.0.113.7/",
			"http://10.0.0.1/",
			"http://128.0.0.1/",
			"http://[2001:db8::1]/",
			"http://[::ffff:10.0.0.1]/",
		]) {
			expect(await reachesThisMachine(hostOf(url), unasked), url).toBe(false);
		}
		for (const name of [
			"notlocalhost.example",
			"localhost.example",
			"127.0.0.1.example",
		]) {
			expect(await reachesThisMachine(name, elsewhere), name).toBe(false);
		}
		expect(await reachesThisMachine("", unasked), "no host").toBe(false);
	});

	it("is a name any of whose addresses is this machine's own", async () => {
		const mixed = async () => ["203.0.113.7", "127.0.0.53"];
		const mapped = async () => ["::ffff:127.0.0.1"];

		expect(
			await reachesThisMachine("sites.test", mixed),
			"one address of two",
		).toBe(true);
		expect(
			await reachesThisMachine("sites.test", mapped),
			"an IPv4 address written as IPv6",
		).toBe(true);
	});

	it("is not a name with no address, or none within the wait", async () => {
		const none = async (): Promise<readonly string[]> => {
			throw new Error("ENOTFOUND");
		};
		const never = () => new Promise<readonly string[]>(() => {});
		vi.useFakeTimers();

		expect(
			await reachesThisMachine("gone.example", none),
			"a name with no address",
		).toBe(false);
		const waited = reachesThisMachine("slow.example", never);
		await vi.advanceTimersByTimeAsync(2000);
		expect(await waited, "a name never answered for").toBe(false);
	});
});
