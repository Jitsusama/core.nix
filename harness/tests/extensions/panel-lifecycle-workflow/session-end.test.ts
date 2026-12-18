/**
 * A session's end closes every panel, whatever raised it.
 *
 * Pi emits `session_shutdown` for every way a session ends, `/reload`
 * included, before it disposes the session. Nothing else tells a panel
 * raised outside a turn that its session is gone.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import panelLifecycle from "../../../extensions/panel-lifecycle-workflow/index.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	closeEveryPanel,
	trackPanel,
} from "../../../lib/ui/panel/panel-registry.ts";
import { standingBy } from "../../../lib/ui/panel/panel-standing.ts";
import {
	forgetStoodAtEnd,
	keepStoodAtEnd,
	stoodAtEnd,
} from "../../../lib/ui/panel/stood-at-end.ts";
import { installTestHost } from "../../support/session-host.ts";

type Handler = (event: unknown, ctx: unknown) => unknown;

function activate() {
	const handlers = new Map<string, Handler>();
	const pi = {
		on: (name: string, handler: Handler) => handlers.set(name, handler),
		// The hop chord registers here too. What it does is driven in real
		// pi by the screen tests, since a fake cannot dispatch a shortcut.
		registerShortcut: () => {},
	};
	panelLifecycle(pi as unknown as ExtensionAPI);
	return (name: string, event: unknown) => handlers.get(name)?.(event, {});
}

/** What takes down each approval a case left standing. */
const standing: (() => void)[] = [];

afterEach(() => {
	closeEveryPanel();
	for (const leave of standing.splice(0)) leave();
	forgetStoodAtEnd();
});

/** Stand an approval titled `title`, down once its panel is closed. */
function approvalStanding(title: string): void {
	const stood = standingBy({ title });
	if (stood === undefined) throw new Error("nothing stood");
	standing.push(() => stood.leave());
	trackPanel(() => stood.leave());
}

describe("a session ending", () => {
	it.each(["quit", "reload", "new", "resume", "fork"])(
		"closes every panel on %s",
		async (reason) => {
			const fire = activate();
			const stop = vi.fn();
			trackPanel(stop);

			await fire("session_shutdown", { type: "session_shutdown", reason });
			expect(stop).toHaveBeenCalledOnce();
		},
	);

	// The record a cut leaves reads them after this handler has run.
	it("keeps the approvals that stood, though it closed their panels", async () => {
		const fire = activate();
		approvalStanding("Send message to #ops");

		await fire("session_shutdown", {
			type: "session_shutdown",
			reason: "quit",
		});

		expect(stoodAtEnd()).toMatchObject([{ title: "Send message to #ops" }]);
	});

	it("forgets them as a session starts, though the start fails after", async () => {
		const fire = activate();
		approvalStanding("Send message to #ops");
		await fire("session_shutdown", {
			type: "session_shutdown",
			reason: "reload",
		});

		// A context with no session manager fails the rest of the handler.
		try {
			await fire("session_start", { type: "session_start", reason: "reload" });
		} catch {
			// The forgetting comes first.
		}

		expect(stoodAtEnd(), "what stands now, which is nothing").toEqual([]);
		approvalStanding("Push to main");
		expect(stoodAtEnd(), "read live again").toMatchObject([
			{ title: "Push to main" },
		]);
	});

	it("keeps each conversation's own in a host", () => {
		const host = installTestHost();
		try {
			const stood = withSession("a", () => {
				const one = standingBy({ title: "Send message to #ops" });
				keepStoodAtEnd();
				return one;
			});
			withSession("a", () => stood?.leave());

			expect(
				withSession("a", stoodAtEnd),
				"the conversation that ended",
			).toMatchObject([{ title: "Send message to #ops" }]);
			expect(withSession("b", stoodAtEnd), "another").toEqual([]);
		} finally {
			host.dispose();
		}
	});
});
