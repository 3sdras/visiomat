import type { MathNode } from "./types";

/** MathML de uma expressão da Oficina (ESPEC-v7 §2): o que o Typst desenha, sem mudar nada. */
export function mathml(n: MathNode, display = false): string {
  return `<math${display ? ' display="block"' : ""}>${row(n)}</math>`;
}

const mo = (s: string) => `<mo>${s}</mo>`;
const paren = (inner: string) => `<mrow>${mo("(")}${inner}${mo(")")}</mrow>`;

function row(n: MathNode): string {
  switch (n.k) {
    case "num":
      return `<mn>${n.v}</mn>`;
    case "var":
      return `<mi>${esc(n.v)}</mi>`;
    case "neg":
      return `<mrow>${mo("−")}${row(n.e)}</mrow>`;
    case "group":
      return paren(row(n.e));
    case "mul":
      return `<mrow>${n.items.map((it, i) => (i > 0 && n.dots[i - 1] ? mo("·") : "") + row(it)).join("")}</mrow>`;
    case "sum":
      return `<mrow>${n.items.map((it, i) => (i > 0 ? mo(n.ops[i - 1]) : "") + row(it)).join("")}</mrow>`;
    case "pow":
      return `<msup>${row(n.base)}<mrow>${row(n.exp)}</mrow></msup>`;
    case "frac":
      return `<mfrac><mrow>${row(n.num)}</mrow><mrow>${row(n.den)}</mrow></mfrac>`;
    case "root":
      return n.index === 2
        ? `<msqrt>${row(n.e)}</msqrt>`
        : `<mroot><mrow>${row(n.e)}</mrow><mn>${n.index}</mn></mroot>`;
    case "eq":
      return `<mrow>${n.items.map((it, i) => (i > 0 ? mo("=") : "") + row(it)).join("")}</mrow>`;
    case "gt":
      return `<mrow>${row(n.a)}${mo("&gt;")}${row(n.b)}</mrow>`;
    case "sub":
      return `<msub>${row(n.base)}${row(n.sub)}</msub>`;
    case "bold":
      return n.e.k === "var" ? `<mi mathvariant="bold-italic">${esc(n.e.v)}</mi>` : row(n.e);
    case "abs":
      return `<mrow><mo fence="true">|</mo>${row(n.e)}<mo fence="true">|</mo></mrow>`;
    case "deg":
      return `<mrow>${row(n.e)}<mo lspace="0" rspace="0">°</mo></mrow>`;
    case "tuple":
      return paren(n.items.map(row).join(mo(",")));
    case "fun":
      return `<mrow><mi>${n.name}</mi><mspace width="0.2em"></mspace>${row(n.arg)}</mrow>`;
  }
}

function esc(s: string): string {
  return s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
}
