// An element of the map's drawing, made with its attributes: the one way
// the page makes an SVG element, for the marks (stage.ts) and the names
// (labels.ts) alike.

const SVG = "http://www.w3.org/2000/svg";

/** An element of the drawing, made with `attributes`. */
function made(tag: string, attributes: Readonly<Record<string, string | number>>): SVGElement {
  const element = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) {
    element.setAttribute(name, String(value));
  }
  return element;
}

export { made };
