/**
 * A server that keeps what each request carried.
 *
 * What a header was sent with is the server's to say, so the suites
 * that judge where a token went serve their pages from one of these
 * and read back what each path was asked with.
 */

import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";

/** A server that keeps what each request carried, by its path. */
export interface Kept {
	readonly port: number;
	/** Each path asked for, in the order it was. */
	paths(): string[];
	/** The `authorization` header a path was asked with, if any. */
	bearer(path: string): string | undefined;
	/** The `cookie` header a path was asked with, if any. */
	cookie(path: string): string | undefined;
	/** Forget what was asked, so a read is judged by its own asks alone. */
	forget(): void;
	close(): Promise<void>;
}

/** What a kept server answers a path with. */
export interface Answered {
	readonly status: number;
	readonly headers: Record<string, string>;
	readonly body: string;
}

/** Serve `answer`'s pages on a loopback port, keeping each request's headers. */
export async function keeping(
	answer: (path: string) => Answered,
): Promise<Kept> {
	const asked = new Map<string, { bearer?: string; cookie?: string }>();
	const server: Server = createServer((request, response) => {
		const path = (request.url ?? "/").split("?")[0] ?? "/";
		asked.set(path, {
			bearer: request.headers.authorization,
			cookie: request.headers.cookie,
		});
		const { status, headers, body } = answer(path);
		response.writeHead(status, headers);
		response.end(body);
	});
	await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
	return {
		port: (server.address() as AddressInfo).port,
		paths: () => [...asked.keys()],
		bearer: (path) => asked.get(path)?.bearer,
		cookie: (path) => asked.get(path)?.cookie,
		forget: () => asked.clear(),
		close: () =>
			new Promise<void>((resolve) => {
				server.close(() => resolve());
			}),
	};
}

const HTML: Record<string, string> = {
	"content-type": "text/html; charset=utf-8",
};

/** A page of `body`, setting `cookie` where one is named. */
export const shown = (body: string, cookie?: string): Answered => ({
	status: 200,
	headers: cookie === undefined ? HTML : { ...HTML, "set-cookie": cookie },
	body,
});

/** A redirect to `location`. */
export const hop = (location: string): Answered => ({
	status: 302,
	headers: { location },
	body: "",
});
