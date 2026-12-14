/**
 * Who asked for a start, as a node keeps it in its book of starts
 * beside who started it (mycelium #1157).
 */

import { isAddress } from "./address.ts";

/**
 * Who asked for a start: the cell at an address, or the person by
 * their own hand. Never the hand that wrote the ask as such: a seat
 * starting one for another cell names that cell.
 */
export type Maker = { readonly cell: string } | "person";

/**
 * `maker` as a node takes it on a start: a cell's address in upper
 * case, as the node writes one; nothing for a cell that names no
 * address, which a node would read as none said.
 */
export function makerOnTheWire(maker: Maker | undefined): Maker | undefined {
	if (maker === undefined || maker === "person") return maker;
	return isAddress(maker.cell) ? { cell: maker.cell.toUpperCase() } : undefined;
}
