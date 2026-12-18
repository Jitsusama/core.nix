/**
 * Whether anything may be posted in the person's name on a change: on
 * their own, always; on another's, only where its author is on the list
 * they keep, within what the entry is scoped to. Joel, 6 December, after
 * a session approved a colleague's change overnight in his name: "that
 * could have been something that I really wouldn't want to land", and
 * of comments, "it can give them hope that i support the work in some
 * way".
 *
 * And the list as the `review` section says it: an author as the host
 * names them, and where its entry holds, a repository and the paths a
 * change must stay inside. An entry that doesn't read is said and
 * dropped, never read as wider than it was written.
 */

import { describe, expect, it } from "vitest";
import {
	actingOn,
	changeKey,
	isNamed,
	type PostingFacts,
	postingOn,
} from "../../../../lib/core/review/posting/posting.ts";

/** A change by `author` in World, touching `paths`, read as joel. */
const change = (
	author: string,
	paths: readonly string[] = ["areas/core/shop/app.rb"],
	more: Partial<PostingFacts> = {},
): PostingFacts => ({
	author,
	signedIn: "joel",
	repo: "delta:quay/world",
	paths: async () => [...paths],
	...more,
});

const PROJECT = "areas/platforms/their-project";

describe("posting in the person's name on a change", () => {
	it("may on their own change, whatever the list says", async () => {
		expect(await postingOn(change("Joel"), [])).toEqual({
			may: true,
			own: true,
		});
	});

	it("may not on another's with no list kept, and says who wrote it", async () => {
		const posting = await postingOn(change("morgan"), []);

		expect(posting).toEqual({
			may: false,
			why: "morgan wrote this change, which the list of authors whose changes are posted on in the person's name (review.posting.authors) doesn't cover, so nothing is posted here: no verdict, finding, reply or reaction. Read it, and write for the person alone: review_draft's render shows a draft as a document.",
		});
	});

	it("may on a change by an author listed with no scope, in any repository", async () => {
		const listed = [{ author: "Robin" }];

		expect(await postingOn(change("robin"), listed)).toEqual({ may: true });
		expect(
			await postingOn(
				change("robin", [], { repo: "github:Harbour/else" }),
				listed,
			),
		).toEqual({ may: true });
	});

	it("may on a listed author's change only inside the paths its entry names", async () => {
		const listed = [
			{ author: "sasha", repos: ["quay/world"], paths: [`${PROJECT}/`] },
		];
		const inside = change("sasha", [
			`${PROJECT}/node/main.rs`,
			`${PROJECT}/README.md`,
		]);
		const straying = change("sasha", [
			`${PROJECT}/node/main.rs`,
			"areas/core/shop/app.rb",
		]);
		const beside = change("sasha", [`${PROJECT}-tools/x.rs`]);

		expect(await postingOn(inside, listed)).toEqual({ may: true });
		expect((await postingOn(straying, listed)).may, "one file outside").toBe(
			false,
		);
		expect((await postingOn(beside, listed)).may, "a folder beside").toBe(
			false,
		);
	});

	it("says, of a listed author's change outside its entry's paths, that it strays", async () => {
		const listed = [{ author: "sasha", paths: [PROJECT] }];

		expect(
			await postingOn(change("sasha", ["areas/core/shop/app.rb"]), listed),
		).toEqual({
			may: false,
			why: "sasha wrote this change, and their entry in the list of authors whose changes are posted on (review.posting.authors) holds only for changes that stay inside its paths, which this one doesn't, so nothing is posted here: no verdict, finding, reply or reaction. Read it, and write for the person alone: review_draft's render shows a draft as a document.",
		});
	});

	it("says so where a scoped entry's change shows no paths to judge it by, its diff unread", async () => {
		const listed = [{ author: "sasha", paths: [PROJECT] }];
		const unread = change("sasha", []);

		expect(await postingOn(unread, listed)).toEqual({
			may: false,
			why: "sasha wrote this change, and their entry in the list of authors whose changes are posted on (review.posting.authors) holds only for changes that stay inside its paths, and this one shows no paths to judge it by, so nothing is posted here: no verdict, finding, reply or reaction. Read it, and write for the person alone: review_draft's render shows a draft as a document.",
		});
	});

	it("may where an entry names the one file a change touches", async () => {
		const listed = [{ author: "sasha", paths: [`${PROJECT}/README.md`] }];

		expect(
			await postingOn(change("sasha", [`${PROJECT}/README.md`]), listed),
		).toEqual({ may: true });
	});

	it("may not where a scoped entry's change shows no paths, which can't be judged", async () => {
		const listed = [{ author: "sasha", paths: [PROJECT] }];

		const posting = await postingOn(change("sasha", []), listed);

		expect(posting.may, "unjudged").toBe(false);
	});

	it("may not on a listed author's change in a repository its entry doesn't name", async () => {
		const listed = [{ author: "sasha", repos: ["quay/world"] }];
		const elsewhere = change("sasha", [], { repo: "github:Harbour/else" });

		expect((await postingOn(elsewhere, listed)).may, "elsewhere").toBe(false);
		expect((await postingOn(change("sasha"), listed)).may, "in it").toBe(true);
	});

	it("reads an entry's repository as the whole of one, in any case, never as part of another's name", async () => {
		const short = [{ author: "sasha", repos: ["quay/world"] }];
		const whole = [{ author: "sasha", repos: ["delta:quay/world"] }];
		const inRepo = (repo: string, listed: typeof short) =>
			postingOn(change("sasha", [], { repo }), listed).then(({ may }) =>
				may ? "may" : "may not",
			);

		expect(await inRepo("DELTA:Quay/World", short)).toBe("may");
		expect(await inRepo("delta:quay/world-tools", short)).toBe("may not");
		expect(await inRepo("delta:workquay/world", short)).toBe("may not");
		expect(await inRepo("delta:quay/world", whole)).toBe("may");
		expect(await inRepo("github:quay/world", whole)).toBe("may not");
	});

	it("reads no paths for an entry that names none, or an author it doesn't name", async () => {
		let read = 0;
		const counted = (author: string) =>
			change(author, [], {
				paths: async () => {
					read += 1;
					return [];
				},
			});

		await postingOn(counted("robin"), [{ author: "robin" }]);
		await postingOn(counted("morgan"), [{ author: "sasha", paths: [PROJECT] }]);
		await postingOn(counted("joel"), [{ author: "joel", paths: [PROJECT] }]);

		expect(read).toBe(0);
	});

	it("may not where its host names no author, even to one signed in under no name", async () => {
		const posting = await postingOn(change("", [], { signedIn: "" }), [
			{ author: "robin" },
		]);

		expect(posting).toEqual({
			may: false,
			untold:
				"This change's host didn't say who wrote it, so it can't be told from the person's own",
			why: "This change's host didn't say who wrote it, so it can't be told from the person's own, and nothing is posted here. Read it, and write for the person alone: review_draft's render shows a draft as a document.",
		});
	});

	it("may not where its host can't say who is signed in, since whose change it is can't be told", async () => {
		const posting = await postingOn(
			change("joel", [], { signedIn: undefined }),
			[],
		);

		expect(posting).toEqual({
			may: false,
			untold:
				"This change's host didn't say who is signed in, so it can't be told from the person's own",
			why: "This change's host didn't say who is signed in, so it can't be told from the person's own, and nothing is posted here. Read it, and write for the person alone: review_draft's render shows a draft as a document.",
		});
	});

	it("says why its host didn't say who is signed in, where the host gave a reason", async () => {
		const posting = await postingOn(
			change("joel", [], { signedIn: undefined, unsaid: "HTTP 401" }),
			[],
		);

		expect(posting).toEqual({
			may: false,
			untold:
				"This change's host didn't say who is signed in (HTTP 401), so it can't be told from the person's own",
			why: "This change's host didn't say who is signed in (HTTP 401), so it can't be told from the person's own, and nothing is posted here. Read it, and write for the person alone: review_draft's render shows a draft as a document.",
		});
	});
});

describe("an entry that holds only when the person is asked to review", () => {
	const listed = [{ author: "robin", whenAsked: true as const }];

	it("lets a post go where the change's host says they are asked", async () => {
		const asked = change("robin", [], { asked: async () => true });

		expect(await postingOn(asked, listed)).toEqual({ may: true });
	});

	it("holds one where the host says they are not, and says the list is not what to mend", async () => {
		const unasked = change("robin", [], { asked: async () => false });

		expect(await postingOn(unasked, listed)).toEqual({
			may: false,
			why: "robin wrote this change, and their entry in the list of authors whose changes are posted on (review.posting.authors) holds only where the change's host says the person is asked to review it, which it doesn't say of this one, so nothing is posted here: no verdict, finding, reply or reaction. Read it, and write for the person alone: review_draft's render shows a draft as a document.",
		});
	});

	it("lets one go by another entry of the same author that holds always", async () => {
		const unasked = change("robin", ["docs/guide.md"], {
			asked: async () => false,
		});

		expect(
			await postingOn(unasked, [
				...listed,
				{ author: "robin", paths: ["docs"] },
			]),
		).toEqual({ may: true });
	});

	it("holds as it did before the key where a caller reads no request of the host", async () => {
		expect(await postingOn(change("robin"), listed)).toEqual({ may: true });
	});
});

describe("a change one of the person's own accounts wrote", () => {
	const OWN = ["River-Bot", "runtime@agents.example"];

	it("is posted on as their own, in any case, with no list kept", async () => {
		expect(
			await postingOn(change("river-bot", undefined, { own: OWN }), []),
		).toEqual({ may: true, own: true });
	});

	it("is acted on as their own, whoever is signed in", () => {
		expect(
			actingOn({
				author: "runtime@agents.example",
				signedIn: "joel",
				own: OWN,
			}),
		).toEqual({ may: true });
		expect(
			actingOn({ author: "river-bot", signedIn: undefined, own: OWN }),
			"where the host didn't say who is signed in",
		).toEqual({ may: true });
	});

	it("makes nobody else's change their own, nor one with no author named", async () => {
		expect(
			(await postingOn(change("morgan", undefined, { own: OWN }), [])).may,
			"a post on another's",
		).toBe(false);
		expect(
			actingOn({ author: " ", signedIn: "joel", own: [" "] }).may,
			"an act on a change with no author",
		).toBe(false);
	});
});

describe("whether a change may be acted on in the person's name, beyond its conversation", () => {
	const UNASKED =
		"no line the person typed in this session's window asks for this of it";
	const ELSEWHERE =
		"Where they asked for it somewhere this session can't see, say so to them, or put it to their steward as a question (mesh_send to: person), naming the change and the act.";

	it("may on their own change, the host naming them in another case", () => {
		expect(actingOn({ author: "Joel ", signedIn: "joel" })).toEqual({
			may: true,
		});
	});

	it("may not on another's no line of the person's asks for, and says where to take it", () => {
		expect(actingOn({ author: "morgan", signedIn: "joel" })).toEqual({
			may: false,
			why: `morgan wrote this change, and ${UNASKED}, so it isn't done in their name. ${ELSEWHERE}`,
		});
	});

	it("may not where the person's newest line on it says not to, and says which line", () => {
		expect(
			actingOn(
				{ author: "morgan", signedIn: "joel" },
				{ not: "don't merge it yet" },
			),
		).toEqual({
			may: false,
			why: "morgan wrote this change, and the person's newest line on this says not to (\"don't merge it yet\"), so it isn't done in their name. It goes once a line they type in this session's window says to.",
		});
	});

	it("never leaves an act to the person's hands", () => {
		for (const facts of [
			{ author: "morgan", signedIn: "joel" },
			{ author: " ", signedIn: "joel" },
			{ author: "morgan", signedIn: undefined },
		]) {
			const refused = actingOn(facts);
			expect(refused.may ? "" : refused.why).not.toContain("by hand");
		}
	});

	it("may not where its host didn't say who wrote it", () => {
		expect(actingOn({ author: " ", signedIn: "joel" })).toEqual({
			may: false,
			why: `This change's host didn't say who wrote it, so it can't be told from the person's own, and ${UNASKED}, so nothing is done to it here. ${ELSEWHERE}`,
		});
	});

	it("may not where its host failed to say who is signed in, and leaves it to be asked again", () => {
		expect(
			actingOn({ author: "joel", signedIn: undefined, unsaid: "HTTP 401" }),
		).toEqual({
			may: false,
			why: "This change's host didn't say who is signed in (HTTP 401), so it can't be told from the person's own, and nothing is done to it here until it does, or a line the person types in this session's window asks for it.",
		});
	});
});

describe("saying which change a label and a page are, however spelled", () => {
	it("is one key for a link, a label and another case of either", () => {
		const page = "https://github.com/Harbour/world/pull/12";
		const keys = [
			changeKey({ label: "Harbour/world#12", url: page }),
			changeKey({ label: "harbour/WORLD#12" }),
			changeKey({ label: "change 12", url: page }),
		];

		expect(new Set(keys)).toEqual(new Set(["harbour/world#12"]));
	});

	it("is none where neither the label nor a page says which", () => {
		expect(changeKey({ label: "change 12" })).toBeUndefined();
	});
});

describe("telling whether a change is the one a line named", () => {
	const named = { host: "github.com", repo: "harbour/world", number: "12" };
	const change = {
		label: "Harbour/world#12",
		url: "https://github.com/Harbour/world/pull/12",
	};

	it("is, by its label in any case and its host", () => {
		expect(isNamed(named, change), "the same change").toBe(true);
	});

	it.each([
		["another number", { ...change, label: "Harbour/world#13" }],
		["another repository", { ...change, label: "Harbour/else#12" }],
		[
			"another host",
			{ ...change, url: "https://example.test/Harbour/world/pull/12" },
		],
	])("is not, with %s", (_what, other) => {
		expect(isNamed(named, other), "another change").toBe(false);
	});

	it("is, with no host on either side to compare", () => {
		const { host: _host, ...bare } = named;

		expect(isNamed(bare, change), "named by label").toBe(true);
		expect(isNamed(named, { label: change.label }), "no page").toBe(true);
	});

	it("is, by its page where its label is in no such form", () => {
		expect(
			isNamed(named, { label: "change 12", url: change.url }),
			"read from the page",
		).toBe(true);
		expect(isNamed(named, { label: "change 12" }), "nothing to go on").toBe(
			false,
		);
	});
});
