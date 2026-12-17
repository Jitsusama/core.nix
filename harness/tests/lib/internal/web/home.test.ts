import { describe, expect, it } from "vitest";
import { asksHome, madeBy } from "../../../../lib/internal/web/home.ts";

/**
 * A read's road to the person's own machine: the machine that made
 * this one, as its node lists it, and no road for a strict session.
 */

const LISTING = JSON.stringify({
	Ok: {
		Machines: [
			{ name: "kestrel", state: "ready" },
			{ name: "skiff", state: "ready", made_by: "kestrel" },
			{ name: "tern", state: "ready", made_by: "not a name" },
		],
	},
});

describe("the machine that made this one", () => {
	it("is the one its node's listing names for it", () => {
		expect(madeBy(LISTING, "skiff")).toBe("kestrel");
	});

	it("is none for a machine no machine made, or one not listed", () => {
		expect(madeBy(LISTING, "kestrel")).toBeUndefined();
		expect(madeBy(LISTING, "osprey")).toBeUndefined();
	});

	it("is none where the listing names it in no shape a machine goes by", () => {
		expect(madeBy(LISTING, "tern")).toBeUndefined();
		expect(madeBy("not json", "skiff")).toBeUndefined();
		expect(madeBy('{"Err":"why"}', "skiff")).toBeUndefined();
	});
});

describe("how a session's reads ask the person's own machine", () => {
	it("is a way to ask, for a session under the fence or none", () => {
		expect(asksHome({})).toBeTypeOf("function");
		expect(asksHome({ PI_SANDBOX: "fence" })).toBeTypeOf("function");
	});

	it("is none for a strict session, the kind that reads a stranger's text", () => {
		expect(asksHome({ PI_SANDBOX: "strict" })).toBeUndefined();
	});

	it("asks nothing on a machine that names no worker socket, which none made", async () => {
		expect(await asksHome({})?.("https://pages.example/a")).toBeUndefined();
	});
});
