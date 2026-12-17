/**
 * Where the person's lines may be carried is the machine's to say: a
 * realm its config lists, or a room where it lists none, and nowhere
 * a guess would send their words. On a machine a person sits at, a
 * listed realm carries only a session shown to be of it.
 */

import { describe, expect, it } from "vitest";
import {
	carriesIn,
	parseLineNeedsSettings,
	type SettledLineNeeds,
	settledLineNeeds,
} from "../../../extensions/line-needs-workflow/settings.ts";

const settled = (settings: object = {}): SettledLineNeeds => ({
	settings: { off: false, ...settings },
});

describe("whether a session's lines are carried", () => {
	it("carries a room's lines where the config names no realm", () => {
		expect(carriesIn(settled(), "tern", true)).toEqual({ carried: true });
	});

	it("carries nothing from a person's machine whose config names no realm, and counts it", () => {
		expect(carriesIn(settled(), "tern", false)).toMatchObject({
			carried: false,
			counted: true,
			why: expect.stringContaining("line-needs.realms"),
		});
	});

	it("carries a room's lines in a realm the config lists, whatever shows its session", () => {
		const listed = settled({ realms: ["tern"] });
		const unshown = { shown: false, why: "it only took the realm" } as const;

		expect(carriesIn(listed, "tern", true)).toEqual({ carried: true });
		expect(carriesIn(listed, "tern", true, unshown)).toEqual({
			carried: true,
		});
	});

	it.each(["hypha", "starter"] as const)(
		"carries a person's machine's lines in a realm the config lists, where its %s shows the session to be of it",
		(by) => {
			const listed = settled({ realms: ["tern"] });

			expect(carriesIn(listed, "tern", false, { shown: true, by })).toEqual({
				carried: true,
			});
		},
	);

	it("carries nothing from a person's machine in a realm the config lists, where nothing shows the session to be of it, and counts it with why", () => {
		const listed = settled({ realms: ["tern"] });
		const why = "it only took the realm its machine starts in";

		expect(carriesIn(listed, "tern", false, { shown: false, why })).toEqual({
			carried: false,
			counted: true,
			why,
		});
	});

	// A caller that reads nothing of the session has shown nothing of it.
	it("carries nothing from a person's machine in a realm the config lists, where what shows the session wasn't read", () => {
		expect(
			carriesIn(settled({ realms: ["tern"] }), "tern", false),
		).toMatchObject({ carried: false, counted: true });
	});

	it("leaves a realm the config leaves out on a person's machine, though its session is shown to be of it, and counts nothing", () => {
		const shown = { shown: true, by: "starter" } as const;

		expect(
			carriesIn(settled({ realms: ["tern"] }), "skiff", false, shown),
		).toEqual({
			carried: false,
			counted: false,
			why: "the realm skiff carries no lines",
		});
	});

	it("leaves a realm the config leaves out, on a room too, and counts nothing", () => {
		expect(carriesIn(settled({ realms: ["tern"] }), "skiff", true)).toEqual({
			carried: false,
			counted: false,
			why: "the realm skiff carries no lines",
		});
	});

	it("carries nothing where the session names no realm, and counts it", () => {
		const listed = settled({ realms: ["tern"] });

		expect(carriesIn(listed, undefined, true)).toMatchObject({
			carried: false,
			counted: true,
			why: "the session names no realm",
		});
		expect(carriesIn(settled(), undefined, true)).toMatchObject({
			carried: false,
		});
	});

	it("carries nothing where it is switched off, and counts nothing", () => {
		expect(carriesIn(settled({ off: true }), "tern", true)).toEqual({
			carried: false,
			counted: false,
			why: "switched off",
		});
	});

	it("carries nothing where the config can't be read, and counts it", () => {
		expect(carriesIn({ unread: "not JSON" }, "tern", true)).toMatchObject({
			carried: false,
			counted: true,
			why: "the config can't be read: not JSON",
		});
	});
});

describe("the section of the config", () => {
	it("reads as nothing set where it is absent", () => {
		expect(parseLineNeedsSettings(undefined)).toEqual({
			ok: true,
			value: { off: false },
		});
	});

	it("reads the realms, the judge and the switch", () => {
		expect(
			parseLineNeedsSettings({
				realms: ["tern", "skiff"],
				judge: "osprey/light-1",
				off: true,
			}),
		).toEqual({
			ok: true,
			value: {
				off: true,
				realms: ["tern", "skiff"],
				judge: { provider: "osprey", model: "light-1" },
			},
		});
	});

	it.each([
		["a list", ["tern"]],
		["realms that are no list", { realms: "tern" }],
		["a realm that is no name", { realms: ["../tern"] }],
		["a judge with no provider", { judge: "light-1" }],
		["a judge with no model", { judge: "osprey/" }],
		["a switch that is no yes or no", { off: "yes" }],
	])("refuses %s", (_what, section) => {
		expect(parseLineNeedsSettings(section)).toMatchObject({ ok: false });
	});
});

describe("the settings a machine's config gives", () => {
	const loaded = (sections: Record<string, unknown>) => async () => ({
		ok: true as const,
		path: "/etc/kestrel/config.json",
		config: { version: 1, sections },
	});

	it("are the section's", async () => {
		const read = await settledLineNeeds(
			loaded({ "line-needs": { realms: ["tern"] } }),
		);

		expect(read).toEqual({ settings: { off: false, realms: ["tern"] } });
	});

	it("are nothing set where the config has no such section", async () => {
		expect(await settledLineNeeds(loaded({}))).toEqual({
			settings: { off: false },
		});
	});

	it("are unread where the section is misshapen", async () => {
		const read = await settledLineNeeds(
			loaded({ "line-needs": { realms: "tern" } }),
		);

		expect(read).toMatchObject({ unread: expect.stringContaining("realms") });
	});

	// The loader drops a section written at the root, so an `off` or an
	// empty list there would read as nothing set, and a room would carry.
	it("are unread where the section is written beside sections", async () => {
		const read = await settledLineNeeds(async () => ({
			ok: true,
			path: "/etc/kestrel/config.json",
			config: { version: 1, sections: {} },
			strays: ["line-needs"],
			strayValues: { "line-needs": { off: true } },
		}));

		expect(read).toMatchObject({
			unread: expect.stringContaining("beside sections"),
		});
	});

	it("are unread where the config can't be loaded", async () => {
		const read = await settledLineNeeds(async () => ({
			ok: false,
			path: "/etc/kestrel/config.json",
			error: "not JSON",
		}));

		expect(read).toEqual({ unread: "not JSON" });
	});
});
