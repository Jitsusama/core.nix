/**
 * The status line says its fields on the bus as it draws them, so a
 * window that frames the session can draw the one line itself; pi
 * still draws its own, and says so.
 */
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, expect, it, vi } from "vitest";
import statusLine from "../../../extensions/status-line-widget/index.ts";
import { SAY_EVERY_MS } from "../../../extensions/status-line-widget/parts.ts";
import { type Host, installHost } from "../../../lib/core/session/host.ts";
import { withSession } from "../../../lib/core/session/identity.ts";
import {
	type FooterSaid,
	onFooter,
} from "../../../lib/internal/session/footer.ts";
import { extensionRunner } from "../../support/extension-runner.ts";

vi.mock("../../../extensions/status-line-widget/git.ts", () => ({
	Engine: class {
		ask() {}
		stop() {}
	},
}));
vi.mock(
	"../../../extensions/status-line-widget/where.ts",
	async (original) => ({
		...(await original<object>()),
		readWhere: () => ({
			engine: "fake",
			roots: [],
			marks: {
				branch: "",
				more: "~",
				complete: "c",
				active: "a",
				pending: "p",
				thinking: "",
			},
		}),
	}),
);

interface Footer {
	render(columns: number): string[];
}
type FooterFactory = (tui: unknown, theme: unknown, data: unknown) => Footer;

/** What the screen's theme writes before a text it paints as an error. */
const FAILED = "\u001b[31m";

/** A screen that keeps the footer it's given, drawn with `statuses`. */
function screen(statuses: Map<string, string>) {
	const held: { factory?: FooterFactory } = {};
	const ui = new Proxy(
		{
			setFooter(factory: FooterFactory) {
				held.factory = factory;
			},
		},
		{
			get: (target, name) =>
				name in target ? Reflect.get(target, name) : () => undefined,
		},
	);
	const footer = (): Footer | undefined =>
		held.factory?.(
			{ requestRender() {} },
			// A theme that paints an error alone, as the case of a status's tone wants.
			{
				fg: (colour: string, text: string) =>
					colour === "error" ? `${FAILED}${text}\u001b[39m` : text,
			},
			{
				onBranchChange: () => () => {},
				getGitBranch: () => "main",
				getExtensionStatuses: () => statuses,
			},
		);
	return { ui, footer };
}

/** A session with the status line, its screen, and what its bus hears of footers. */
async function drawing(statuses = new Map<string, string>()) {
	// The line's own clock and timers alone, moved by hand below.
	vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "Date"] });
	const manager = SessionManager.inMemory("/work/a");
	const session = extensionRunner(statusLine, "/work/a", manager);
	const heard: FooterSaid[] = [];
	onFooter(session.events, (said) => heard.push(said));
	const { ui, footer } = screen(statuses);
	session.runner.setUIContext(ui as never, "tui");
	await session.start();
	return {
		session,
		heard,
		footer,
		drawn: footer(),
		id: manager.getSessionId(),
	};
}

/** Take the host of {@link framedBy} out again. */
let unhost: (() => void) | undefined;

afterEach(() => {
	vi.useRealTimers();
	unhost?.();
	unhost = undefined;
});

/**
 * A host whose windows on every session all draw the line themselves
 * while `framed.all` is true, as its screens would say.
 */
function framedBy(framed: { all: boolean }): void {
	unhost = installHost({
		viewersSay: (_session: string, feature: string) =>
			framed.all && feature === "status",
	} as unknown as Host);
}

/** What a footer heard says on its right, as words. */
const right = (said: FooterSaid | undefined) =>
	said?.footer.right.map((part) => part.text);

it("says its fields for its session as it draws, and that pi draws the line", async () => {
	const { session, heard, drawn, id } = await drawing(
		new Map([
			["mesh", "a status in words"],
			["checks", `${FAILED}\u2715\u001b[39m`],
		]),
	);

	const line = drawn?.render(200);
	await session.stop();

	expect(line, "the footer drew").toBeDefined();
	expect(heard).toHaveLength(1);
	expect(heard[0]?.session).toBe(id);
	expect(heard[0]?.footer).toMatchObject({ drawn: true });
	expect(heard[0]?.footer.left[0]).toEqual({ text: "/work/a", rank: 0 });
	expect(right(heard[0])).toEqual(
		expect.arrayContaining(["a status in words", "main"]),
	);
	expect(
		heard[0]?.footer.right.filter((part) => part.tone !== undefined),
		"a status painted as an error says so on its part",
	).toEqual([{ text: "\u2715", rank: expect.any(Number), tone: "alert" }]);
	expect(session.errors).toEqual([]);
});

// A node may pass a session's footer, as written, to a viewer on
// another machine, which is not otherwise told the session's fence.
it("draws a status that says the fence on pi's own line, and says none of it", async () => {
	const { session, heard, drawn } = await drawing(
		new Map([
			["mesh", "a status in words"],
			["fence", "fenced, strict"],
		]),
	);

	const line = drawn?.render(200);
	await session.stop();

	expect(line?.join("\n")).toContain("fenced, strict");
	expect(right(heard[0])).toContain("a status in words");
	expect(right(heard[0])).not.toContain("fenced, strict");
	expect(JSON.stringify(heard), "no part says it").not.toContain("fenced");
});

it("stands its line down where every window on it draws the line itself, and says so", async () => {
	framedBy({ all: true });
	const { session, heard, drawn, id } = await drawing(
		new Map([["mesh", "a status in words"]]),
	);

	const rows = withSession(id, () => drawn?.render(200));
	await session.stop();

	expect(rows, "pi draws no row of its own").toEqual([]);
	expect(heard).toHaveLength(1);
	expect(heard[0]?.footer).toMatchObject({ drawn: false });
	expect(heard[0]?.footer.left[0]).toEqual({ text: "/work/a", rank: 0 });
	expect(right(heard[0]), "its parts are said all the same").toContain(
		"a status in words",
	);
});

// A window with no line of its own beside one that draws it would be
// left with none until the pace let the next saying through.
it("draws again, and says so at once, the moment a window that draws none joins", async () => {
	const framed = { all: true };
	framedBy(framed);
	const { session, heard, drawn, id } = await drawing();
	const draw = () => withSession(id, () => drawn?.render(200));
	draw();

	framed.all = false;
	const joined = draw();
	framed.all = true;
	const left = draw();
	await session.stop();

	expect(joined?.join("\n"), "pi's line is back").toContain("/work/a");
	expect(left, "and stands down again as that window leaves").toEqual([]);
	expect(
		heard.map((said) => said.footer.drawn),
		"each turn said as it happened, inside the pace",
	).toEqual([false, true, false]);
});

it("says that turn at once though a change of its parts waits out the pace", async () => {
	const framed = { all: true };
	framedBy(framed);
	const statuses = new Map([["mesh", "a status in words"]]);
	const { session, heard, drawn, id } = await drawing(statuses);
	const draw = () => withSession(id, () => drawn?.render(200));
	draw();
	statuses.set("mesh", "another status");
	draw();

	framed.all = false;
	draw();
	const atTheJoin = heard.map((said) => said.footer.drawn);
	vi.advanceTimersByTime(SAY_EVERY_MS * 2);
	await session.stop();

	expect(atTheJoin, "said in the frame the window joined").toEqual([
		false,
		true,
	]);
	expect(right(heard[1]), "as its parts then stood").toContain(
		"another status",
	);
	expect(heard, "and what waited is not said again").toHaveLength(2);
});

it("keeps its line where a status says the fence, which no window is told", async () => {
	framedBy({ all: true });
	const { session, heard, drawn, id } = await drawing(
		new Map([["fence", "fenced, strict"]]),
	);

	const line = withSession(id, () => drawn?.render(200));
	await session.stop();

	expect(line?.join("\n")).toContain("fenced, strict");
	expect(heard[0]?.footer).toMatchObject({ drawn: true });
});

it("says nothing again where a status that says the fence is all that changed", async () => {
	const statuses = new Map([
		["mesh", "a status in words"],
		["fence", "fenced, strict"],
	]);
	const { session, heard, drawn } = await drawing(statuses);
	drawn?.render(200);

	statuses.set("fence", "fenced, read only");
	vi.advanceTimersByTime(SAY_EVERY_MS * 2);
	const line = drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 2);
	await session.stop();

	expect(line?.join("\n")).toContain("fenced, read only");
	expect(heard).toHaveLength(1);
});

it("says nothing again for a line drawn the same, at any width, however long after", async () => {
	const { session, heard, drawn } = await drawing();

	drawn?.render(200);
	drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 2);
	drawn?.render(40);
	vi.advanceTimersByTime(SAY_EVERY_MS * 2);
	drawn?.render(120);
	await session.stop();

	expect(heard).toHaveLength(1);
});

it("says a change drawn soon after a saying once its time is up, as it then stands", async () => {
	const statuses = new Map([["mesh", "one"]]);
	const { session, heard, drawn } = await drawing(statuses);
	drawn?.render(200);
	statuses.set("mesh", "two");
	drawn?.render(200);
	statuses.set("mesh", "three");
	drawn?.render(200);
	const before = heard.length;

	vi.advanceTimersByTime(SAY_EVERY_MS);
	await session.stop();

	expect(before).toBe(1);
	expect(heard).toHaveLength(2);
	expect(right(heard[1])).toContain("three");
	expect(session.errors).toEqual([]);
});

it("says nothing more once its session is shut down, a change that waited included", async () => {
	const statuses = new Map([["mesh", "one"]]);
	const { session, heard, drawn } = await drawing(statuses);
	drawn?.render(200);
	statuses.set("mesh", "two");
	drawn?.render(200);

	await session.stop();
	session.runner.invalidate("This extension ctx is stale.");
	drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 3);
	statuses.set("mesh", "three");
	drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 3);

	expect(heard).toHaveLength(1);
	expect(session.errors).toEqual([]);
});

it("draws no row once shut down where its line stood down", async () => {
	framedBy({ all: true });
	const { session, drawn, id } = await drawing();
	withSession(id, () => drawn?.render(200));

	await session.stop();
	session.runner.invalidate("This extension ctx is stale.");

	expect(drawn?.render(200), "no stale row under the window's").toEqual([]);
	expect(session.errors).toEqual([]);
});

// A reload or a new session on the same screen is a new peer, which
// holds no footer until it is told one.
it("says its footer anew for a session started again, though the line is the same", async () => {
	const { session, heard, footer, drawn } = await drawing();
	drawn?.render(200);

	await session.start();
	footer()?.render(200);
	await session.stop();

	expect(heard).toHaveLength(2);
	expect(heard[1]?.footer).toEqual(heard[0]?.footer);
});

it("says nothing for the session before once started again, a change that waited included", async () => {
	const statuses = new Map([["mesh", "one"]]);
	const { session, heard, footer, drawn } = await drawing(statuses);
	drawn?.render(200);
	statuses.set("mesh", "two");
	drawn?.render(200);

	await session.start();
	footer()?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 3);
	await session.stop();

	expect(heard.map(right)).toEqual([
		expect.arrayContaining(["one"]),
		expect.arrayContaining(["two"]),
	]);
});

// The late saying runs from a timer, with nothing around it to
// catch what a hearer on the bus throws.
it("is not ended by a hearer of its footer that throws, at once or when a change falls due", async () => {
	const statuses = new Map([["mesh", "one"]]);
	const { session, heard, drawn } = await drawing(statuses);
	onFooter(session.events, () => {
		throw new Error("a hearer's own fault");
	});

	const first = drawn?.render(200);
	statuses.set("mesh", "two");
	drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS);
	await session.stop();

	expect(first, "the line drew").toBeDefined();
	expect(heard).toHaveLength(2);
});
