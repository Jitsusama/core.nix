/**
 * The attention news gets from a peer for naming a repository it shares
 * with every peer working there: no more than news naming nothing of
 * its own, and one line where the repository's group is all it went to.
 */
import { describe, expect, it } from "vitest";
import {
	attend,
	REPOSITORY_NEWS,
	type Standing,
	showsOwn,
} from "../../../lib/mesh/attention.ts";
import type { Message } from "../../../lib/mesh/message.ts";

const landing: Message = {
	v: 1,
	id: "1-2HN63P-1-aaaa",
	at: "2026-12-16T14:00:00.000Z",
	from: "2HN63P",
	to: ["#repo/core-nix"],
	text: "2HN63P landed core.nix#330, Say the Gate's Lines. Said by the mesh; feedback to 2HN63P.",
	intent: "fyi",
	pid: 1,
};

const sharing: Standing = {
	receiver: {
		addresses: ["5GV2AH", "24B025FE"],
		worksOn: "Protections That Lead to Good Outcomes",
		owns: ["core.nix", "harness", "QEST-20261021-5GV2AH"],
		shared: ["core.nix"],
	},
	idle: false,
};

describe("a peer sharing a repository with every peer working there", () => {
	it("glances at news to the repository's group alone that names nothing it holds, room or no room", () => {
		expect(attend(landing, sharing)).toEqual({
			attention: "glance",
			why: REPOSITORY_NEWS,
		});
		expect(
			attend({ ...landing, to: ["#repo/core-nix", "#repo/world"] }, sharing)
				.attention,
			"two repositories' groups",
		).toBe("glance");
	});

	it("notes what a glance would cost someone: a finding, news to a group it joined, news judged its own", () => {
		const beside = {
			attention: "note",
			why: "not judged, so noted",
			beside: true,
		};
		expect(attend({ ...landing, intent: "finding" }, sharing)).toEqual(beside);
		expect(
			attend({ ...landing, to: ["#repo/core-nix", "#harness"] }, sharing),
		).toEqual(beside);
		expect(
			attend(landing, { ...sharing, concern: "receiver" }),
			"judged this peer's by the classifier",
		).toEqual({ attention: "note", why: "about this peer's work" });
		expect(
			attend(landing, { ...sharing, concern: "machine" }).attention,
			"judged the whole machine's",
		).toBe("note");
		expect(
			attend({ ...landing, to: ["#repo/core-nix", "@5GV2AH"] }, sharing),
			"put to this peer by address beside the group",
		).toEqual({ attention: "note", why: "sent to this peer", put: true });
	});

	it("takes news naming only the repository as beside its work", () => {
		// Spelled out to a long list, it is no more this peer's own.
		const others = ["@WCJQSG", "@P9R1KI", "@LUQ49E", "@2AF2DH", "@J6OCG0"];
		expect(
			attend({ ...landing, to: ["@5GV2AH", ...others] }, sharing),
		).toMatchObject({ why: "sent to this peer", beside: true });
		// A receiver that says no repository it shares reads it as before.
		expect(
			attend(landing, {
				...sharing,
				receiver: { ...sharing.receiver, shared: [] },
			}).why,
		).toBe("about this peer's work");
	});

	it("still takes news naming the peer, its quest, a group it owns or a file it changes as its own", () => {
		const own = [
			"core.nix#330 is 5GV2AH's to rebase over",
			"core.nix#330 lands QEST-20261021-5GV2AH's plan",
			"core.nix#330 changes the harness gate",
			"core.nix#330 moved src/queue.ts",
		].map((text) =>
			attend(
				{ ...landing, text },
				{
					...sharing,
					receiver: { ...sharing.receiver, changing: ["pi:src/queue.ts"] },
				},
			),
		);

		expect(own.map((heed) => heed.why)).toEqual(
			own.map(() => "about this peer's work"),
		);
		expect(own.map((heed) => heed.beside)).toEqual(own.map(() => undefined));
	});

	it("still takes a question or a hold naming the repository as about its work", () => {
		const asked: Message = { ...landing, intent: "question" };
		const held: Message = { ...landing, intent: "hold" };

		expect(attend(asked, { ...sharing, idle: true })).toEqual({
			attention: "act",
			why: "about this peer's work",
		});
		expect(attend(held, sharing).why).toBe("about this peer's work");
		expect(
			showsOwn(asked, sharing.receiver),
			"a question naming the repository is shown as the peer's own",
		).toBe(true);
		expect(
			showsOwn(landing, sharing.receiver),
			"news naming only the repository is not",
		).toBe(false);
	});
});
