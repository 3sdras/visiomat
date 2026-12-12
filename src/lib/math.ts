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
  }
}

function esc(s: string): string {
  return s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
}
