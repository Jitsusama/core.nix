import { describe, expect, it, vi } from "vitest";
import {
	answerFrom,
	askingHome,
	fitted,
	HOME_ACT,
	type HomeReadRefused,
	type HomeRoad,
	type Ran,
} from "../../../lib/core/web/at-home.ts";
import {
	assembleBundle,
	type BundleSink,
	type Captured,
	fromHomeWhere,
} from "../../../lib/core/web/reader.ts";

/**
 * A page behind a sign-in, asked of the person's own machine: what a
 * machine with no browser profile of the person's asks its node, what
 * it takes back as the page, and what it says where no page comes.
 */

const URL_ASKED = "https://pages.example/a?b=1";

const PAGE: Captured = {
	url: "https://pages.example/a?b=1",
	title: "A page",
	html: "<html><body>signed in</body></html>",
	innerText: "signed in",
	article: { title: "A page", markdown: "signed in", wordCount: 2 },
	tiles: ["QUJD"],
	truncated: false,
};

/** A node standing in for the machine's own: it answers each ask in turn. */
function standIn(...answers: Ran[]) {
	const asked: (readonly string[])[] = [];
	const paused: number[] = [];
	const road: HomeRoad = {
		home: async () => "kestrel",
		acts: async (words) => {
			asked.push(words);
			const next = answers.shift();
			if (next === undefined) throw new Error("asked more than was answered");
			return next;
		},
		pause: async (ms) => {
			paused.push(ms);
		},
	};
	return { road, asked, paused };
}

const ran = (code: number, stdout = "", stderr = ""): Ran => ({
	code,
	stdout,
	stderr,
});

/** What an ask that brings no page is refused with. */
async function refusal(...answers: Ran[]): Promise<HomeReadRefused> {
	const { road } = standIn(...answers);
	return await askingHome(road)(URL_ASKED).then(
		() => {
			throw new Error("a page came back");
		},
		(error: HomeReadRefused) => error,
	);
}

describe("a page asked of the person's own machine", () => {
	it("is asked as the one act, on the machine that made this one, the URL its one word", async () => {
		const { road, asked } = standIn(ran(0, fitted(PAGE, 1 << 20)));

		await askingHome(road)(URL_ASKED);

		expect(asked).toEqual([
			["act", HOME_ACT, "--on", "kestrel", "--", URL_ASKED],
		]);
	});

	it("comes back as the page read there, with nothing cut", async () => {
		const { road } = standIn(ran(0, fitted(PAGE, 1 << 20)));

		expect(await askingHome(road)(URL_ASKED)).toEqual({
			...PAGE,
			home: { cut: [] },
		});
	});

	it("is not asked where no machine made this one, and no page comes", async () => {
		const { road, asked } = standIn();
		road.home = async () => undefined;

		expect(await askingHome(road)(URL_ASKED)).toBeUndefined();
		expect(asked).toEqual([]);
	});
});

describe("a page the person's own machine doesn't hand back", () => {
	it("says the host is not on the list, and a way on", async () => {
		const refused = await refusal(ran(3, "", "pages.example is not listed"));

		expect(refused.kind).toBe("unlisted");
		expect(refused.message).toBe(
			"The person's own machine reads no page of pages.example for another machine: pages.example is not on the list its configuration keeps, so https://pages.example/a?b=1 was not read. Read a page of a host on that list, or say to the person once that this page wants pages.example added to it.",
		);
	});

	it("says so too where that machine's node refused the host before anything ran", async () => {
		const refused = await refusal(
			ran(
				255,
				"",
				"mycelium act: kestrel's act signed-in-page takes one https address whose host is one of: docs.example, wiki.example. This ask's word is no such address, so nothing is run: ask it as `mycelium act signed-in-page --on kestrel -- https://HOST/PAGE`\n",
			),
		);

		expect(refused.kind).toBe("unlisted");
		expect(refused.message).toBe(
			"The person's own machine reads no page for another machine at the address it was asked, so https://pages.example/a?b=1 was not read: \"kestrel's act signed-in-page takes one https address whose host is one of: docs.example, wiki.example. This ask's word is no such address, so nothing is run: ask it as `mycelium act signed-in-page --on kestrel -- https://HOST/PAGE`\". Read a page of a host that line names, by an https address, or say to the person once that this page wants pages.example added to that list.",
		);
	});

	it("says the page still asks a sign-in there, with no command for the person", async () => {
		const refused = await refusal(ran(4));

		expect(refused.kind).toBe("sign-in");
		expect(refused.message).toBe(
			"The person's own machine asked for https://pages.example/a?b=1 and was asked to sign in too, so the page was not read. It is read once the person has signed in to pages.example in the browser there: say so to the person once, and read the page again after.",
		);
	});

	it("says home was not reached in the node's own line", async () => {
		const refused = await refusal(
			ran(255, "", "mycelium act: kestrel is not reached from here\n"),
		);

		expect(refused.kind).toBe("node");
		expect(refused.message).toBe(
			"This machine asked its node to have https://pages.example/a?b=1 read on the person's own machine, and no read began there: \"kestrel is not reached from here\". Read the page again where that line says an ask works; where it says none does, tell the session that asked for this work that the page can't be read from here.",
		);
	});

	it("quotes a line that opens with the program's name alone without it", async () => {
		const refused = await refusal(
			ran(255, "", "mycelium: kestrel refused the run: it declares no acts\n"),
		);

		expect(refused.message).toContain(
			'no read began there: "kestrel refused the run: it declares no acts".',
		);
	});

	it("says its mycelium takes no such ask, where it reads no word with an act", async () => {
		// As the mycelium of 17 December ends for a word after `--`.
		const refused = await refusal(
			ran(
				64,
				"",
				"✕ unexpected argument 'https://pages.example/a?b=1' found\n  try  mycelium act --help\n",
			),
		);

		expect(refused.kind).toBe("node");
		expect(refused.message).toBe(
			"This machine's mycelium took no such ask: it reads no word with an act yet, so https://pages.example/a?b=1 was not asked of the person's own machine. A read of the page works once this machine's mycelium takes a word with an act; until then, tell the session that asked for this work that the page can't be read from here.",
		);
	});

	it("asks again where another's read runs there, and then brings the page", async () => {
		const busy = ran(
			255,
			"",
			"mycelium act: one runs now, so ask it again once that one ends",
		);
		const { road, asked, paused } = standIn(
			busy,
			busy,
			ran(0, fitted(PAGE, 1 << 20)),
		);

		const page = await askingHome(road)(URL_ASKED);

		expect(page?.title).toBe("A page");
		expect(asked).toHaveLength(3);
		expect(paused).toHaveLength(2);
	});

	it("says the machine is busy with other reads once it has asked six times", async () => {
		const busy = ran(
			255,
			"",
			"mycelium act: held apart, so ask it again at 14:10:00Z",
		);

		const refused = await refusal(busy, busy, busy, busy, busy, busy);

		expect(refused.kind).toBe("busy");
		expect(refused.message).toBe(
			'The person\'s own machine reads one page at a time for other machines and was reading for others each of the 6 times this machine asked, so https://pages.example/a?b=1 was not read: "held apart, so ask it again at 14:10:00Z". Read the page again in a few minutes.',
		);
	});

	it("says the answer was cut short on its way, as its own case", async () => {
		const whole = fitted(PAGE, 1 << 20);

		const refused = await refusal(ran(75, whole.slice(0, 40)));

		expect(refused.kind).toBe("cut");
		expect(refused.message).toBe(
			"The person's own machine read https://pages.example/a?b=1 and its answer was cut short on the way here, so no page was laid. Read the page again; where it is cut again, tell the session that asked for this work that the bound on that machine's answer is under what its reader writes.",
		);
	});

	it("takes an answer that is no page as cut short too", async () => {
		expect((await refusal(ran(0, '{"url": 3}'))).kind).toBe("cut");
	});

	it("says why the page could not be read there, in that machine's line", async () => {
		const refused = await refusal(ran(1, "", "net::ERR_NAME_NOT_RESOLVED\n"));

		expect(refused.kind).toBe("failed");
		expect(refused.message).toBe(
			"The person's own machine could not read https://pages.example/a?b=1: \"net::ERR_NAME_NOT_RESOLVED\". Read the page again; where it fails the same way, the page can't be read there either.",
		);
	});

	it("keeps a line a stranger may have had a hand in to one short line", async () => {
		const refused = await refusal(ran(1, "", `a\nb ${"x".repeat(900)}`));

		expect(refused.message).not.toContain("\n");
		expect(refused.message.length).toBeLessThan(700);
	});
});

describe("what the person's own machine writes back", () => {
	it("is the whole page where it fits", () => {
		expect(answerFrom(fitted(PAGE, 1 << 20))).toEqual({
			...PAGE,
			home: { cut: [] },
		});
	});

	it("leaves the screenshot tiles out first, and says so", () => {
		const tall = { ...PAGE, tiles: ["A".repeat(4000), "B".repeat(4000)] };

		const written = fitted(tall, 2000);

		expect(Buffer.byteLength(written)).toBeLessThanOrEqual(2000);
		expect(answerFrom(written)).toEqual({
			...PAGE,
			tiles: [],
			home: { cut: ["tiles"] },
		});
	});

	it("cuts the DOM next, then the text, and never writes past its bound", () => {
		const long = {
			...PAGE,
			html: `<p>${"é\n".repeat(3000)}</p>`,
			innerText: "word ".repeat(2000),
			article: null,
		};

		const written = fitted(long, 3000);
		const back = answerFrom(written);

		expect(Buffer.byteLength(written)).toBeLessThanOrEqual(3000);
		expect(back?.home?.cut).toEqual(["tiles", "dom", "text"]);
		expect(back?.title).toBe("A page");
	});

	it("leaves the page's scripts out of the DOM it sends, since a page writes its tokens there", () => {
		const scripted = {
			...PAGE,
			html: [
				"<html><head>",
				'<script>window.boot = { token: "t0ken" };</script>',
				'<SCRIPT type="application/json" data-a="1 > 0">{"key":"s3cret"}</SCRIPT >',
				"</head><body><p>Kept</p>",
				'<script src="/a.js"></script>',
				"<p>Kept too</p></body></html>",
			].join(""),
		};

		const back = answerFrom(fitted(scripted, 1 << 20));

		expect(back?.html).toBe(
			"<html><head></head><body><p>Kept</p><p>Kept too</p></body></html>",
		);
		expect(back?.home?.cut).toEqual([]);
	});

	it("leaves out a script that never closes, to the end of the DOM", () => {
		const open = { ...PAGE, html: '<p>Kept</p><script>var t = "t0ken";' };

		expect(answerFrom(fitted(open, 1 << 20))?.html).toBe("<p>Kept</p>");
	});

	it("leaves a hidden or password input's value at home, and keeps a shown one's", () => {
		const form = {
			...PAGE,
			html: [
				'<form><input type="hidden" name="authenticity_token" value="t0ken">',
				"<INPUT VALUE='t0ken > 1' TYPE='Hidden' data-value=\"kept\">",
				"<input name=a value=t0ken type=hidden>",
				'<input type="password" value="t0ken">',
				'<input type="text" name="q" value="shown">',
				'<input name="plain" value="shown too"></form>',
			].join(""),
		};

		const back = answerFrom(fitted(form, 1 << 20));

		expect(back?.html).toBe(
			[
				'<form><input type="hidden" name="authenticity_token">',
				"<INPUT TYPE='Hidden' data-value=\"kept\">",
				"<input name=a type=hidden>",
				'<input type="password">',
				'<input type="text" name="q" value="shown">',
				'<input name="plain" value="shown too"></form>',
			].join(""),
		);
		expect(back?.html).not.toContain("t0ken");
	});

	it("leaves out a meta tag whose name says a token, and keeps any other", () => {
		const head = {
			...PAGE,
			html: [
				'<head><meta name="csrf-token" content="t0ken">',
				'<meta content="t0ken" name="csrf-param">',
				"<META NAME='Authenticity_Token' CONTENT='t0ken'>",
				'<meta property="fetch-nonce" content="t0ken">',
				'<meta name="X-XSRF" content="t0ken"/>',
				'<meta name="description" content="A token of thanks">',
				'<meta charset="utf-8"></head>',
			].join(""),
		};

		expect(answerFrom(fitted(head, 1 << 20))?.html).toBe(
			[
				'<head><meta name="description" content="A token of thanks">',
				'<meta charset="utf-8"></head>',
			].join(""),
		);
	});

	it("reads nothing from what is no page", () => {
		for (const said of ["", "not json", "[]", '{"url":"https://a"}']) {
			expect(answerFrom(said)).toBeUndefined();
		}
	});
});

/** The sign-in page a read here ended on. */
const SIGN_IN: Captured = {
	url: "https://accounts.example/login?next=a",
	title: "Sign in",
	html: "<html></html>",
	innerText: "Sign in",
	article: null,
	tiles: [],
	truncated: false,
};

/** The page the person's own machine read in its place. */
const AT_HOME: Captured = { ...PAGE, home: { cut: ["tiles"] } };

const ASKED = "https://pages.example/a";

describe("a read that met a sign-in", () => {
	it("is asked of the person's own machine where this one holds no profile of theirs", async () => {
		const atHome = vi.fn(async () => AT_HOME);

		const page = await fromHomeWhere(
			ASKED,
			SIGN_IN,
			atHome,
			undefined,
			() => false,
		);

		expect(page).toBe(AT_HOME);
		expect(atHome).toHaveBeenCalledWith(ASKED, undefined);
	});

	it("stays the page read here where this machine holds a profile of theirs", async () => {
		const atHome = vi.fn(async () => AT_HOME);

		expect(
			await fromHomeWhere(ASKED, SIGN_IN, atHome, undefined, () => true),
		).toBe(SIGN_IN);
		expect(atHome).not.toHaveBeenCalled();
	});

	it("stays the page read here where it ended on no sign-in", async () => {
		const atHome = vi.fn(async () => AT_HOME);
		const read = { ...SIGN_IN, url: ASKED };

		expect(
			await fromHomeWhere(ASKED, read, atHome, undefined, () => false),
		).toBe(read);
		expect(atHome).not.toHaveBeenCalled();
	});

	it("stays the page read here where a sign-in page was the page asked for", async () => {
		const atHome = vi.fn(async () => AT_HOME);

		expect(
			await fromHomeWhere(SIGN_IN.url, SIGN_IN, atHome, undefined, () => false),
		).toBe(SIGN_IN);
		expect(atHome).not.toHaveBeenCalled();
	});

	it("stays the page read here for a session that may not ask, and where no machine made this one", async () => {
		expect(
			await fromHomeWhere(ASKED, SIGN_IN, undefined, undefined, () => false),
		).toBe(SIGN_IN);
		expect(
			await fromHomeWhere(
				ASKED,
				SIGN_IN,
				async () => undefined,
				undefined,
				() => false,
			),
		).toBe(SIGN_IN);
	});
});

describe("a bundle laid from a page read on the person's own machine", () => {
	const sink: BundleSink = {
		dir: "/tmp/pi-web-read/fake",
		writeText: (name) => `/tmp/pi-web-read/fake/${name}`,
		writeBinary: (name) => `/tmp/pi-web-read/fake/${name}`,
	};

	it("says so, with what was cut on its way", () => {
		expect(assembleBundle(AT_HOME, sink).home).toEqual({ cut: ["tiles"] });
	});

	it("says nothing of it for a page read here", () => {
		expect(assembleBundle(SIGN_IN, sink).home).toBeUndefined();
	});
});
