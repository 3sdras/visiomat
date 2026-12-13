import type { MathNode } from "./types";

/** Entre fatores: o ponto, ou um espaço antes de `sen x`. */
function sep(dot: boolean, it: MathNode): string {
  if (dot) return mo("·");
  const fun = it.k === "fun" || it.k === "log" || (it.k === "pow" && it.base.k === "fun");
  return fun ? `<mspace width="0.2em"></mspace>` : "";
}

/** MathML de uma expressão da Oficina (ESPEC-v7 §2): o que o Typst desenha, sem mudar nada. */
export function mathml(n: MathNode, display = false): string {
  return `<math${display ? ' display="block"' : ""}>${row(n)}</math>`;
}

const mo = (s: string) => `<mo>${s}</mo>`;
const paren = (inner: string) => `<mrow>${mo("(")}${inner}${mo(")")}</mrow>`;

/** `slash`: dentro de um expoente, a fração fica na linha, `3/2`, como a lista escreve. */
function row(n: MathNode, slash = false): string {
  switch (n.k) {
    case "num":
      return `<mn>${n.v}</mn>`;
    case "var":
      return `<mi>${esc(n.v)}</mi>`;
    case "neg":
      return `<mrow>${mo("−")}${row(n.e, slash)}</mrow>`;
    case "group":
      return paren(row(n.e, slash));
    case "mul":
      return `<mrow>${n.items.map((it, i) => (i > 0 ? sep(n.dots[i - 1], it) : "") + row(it, slash)).join("")}</mrow>`;
    case "sum":
      return `<mrow>${n.items.map((it, i) => (i > 0 ? mo(n.ops[i - 1]) : "") + row(it, slash)).join("")}</mrow>`;
    case "pow":
      // `sen²x`: o expoente vai no nome da função.
      if (n.base.k === "fun")
        return `<mrow><msup><mi>${n.base.name}</mi><mrow>${row(n.exp, true)}</mrow></msup>${n.base.arg.k === "group" ? "" : `<mspace width="0.2em"></mspace>`}${row(n.base.arg, slash)}</mrow>`;
      return `<msup>${row(n.base, slash)}<mrow>${row(n.exp, true)}</mrow></msup>`;
    case "frac":
      if (slash) return `<mrow>${row(n.num, slash)}${mo("/")}${row(n.den, slash)}</mrow>`;
      return `<mfrac><mrow>${row(n.num, slash)}</mrow><mrow>${row(n.den, slash)}</mrow></mfrac>`;
    case "root":
      return n.index === 2
        ? `<msqrt>${row(n.e, slash)}</msqrt>`
        : `<mroot><mrow>${row(n.e, slash)}</mrow><mn>${n.index}</mn></mroot>`;
    case "eq":
      return `<mrow>${n.items.map((it, i) => (i > 0 ? mo("=") : "") + row(it, slash)).join("")}</mrow>`;
    case "gt":
      return `<mrow>${row(n.a, slash)}${mo("&gt;")}${row(n.b, slash)}</mrow>`;
    case "rel":
      return `<mrow>${n.items.map((it, i) => (i > 0 ? mo(esc(n.ops[i - 1])) : "") + row(it, slash)).join("")}</mrow>`;
    case "or":
      return `<mrow>${n.items.map((it) => row(it, slash)).join(`<mtext>&#160;ou&#160;</mtext>`)}</mrow>`;
    case "sub":
      return `<msub>${row(n.base, slash)}${row(n.sub, slash)}</msub>`;
    case "bold":
      return n.e.k === "var" ? `<mi mathvariant="bold-italic">${esc(n.e.v)}</mi>` : row(n.e, slash);
    case "abs":
      return `<mrow><mo fence="true">|</mo>${row(n.e, slash)}<mo fence="true">|</mo></mrow>`;
    case "deg":
      return `<mrow>${row(n.e, slash)}<mo lspace="0" rspace="0">°</mo></mrow>`;
    case "tuple":
      return paren(n.items.map((it) => row(it, slash)).join(mo(",")));
    case "fun":
      return `<mrow><mi>${n.name}</mi>${n.arg.k === "group" ? "" : `<mspace width="0.2em"></mspace>`}${row(n.arg, slash)}</mrow>`;
    case "compose":
      return `<mrow>${n.items.map((it) => row(it, slash)).join(mo("∘"))}</mrow>`;
    case "list":
      return `<mrow>${n.items.map((it) => row(it, slash)).join(`<mtext>${esc(n.sep).replace(/ /g, "&#160;")}</mtext>`)}</mrow>`;
    case "log":
      return `<mrow><msub><mi>log</mi><mrow>${row(n.base, true)}</mrow></msub>${n.arg.k === "group" ? "" : `<mspace width="0.2em"></mspace>`}${row(n.arg, slash)}</mrow>`;
    case "interval":
      return `<mrow>${mo(n.left ? "[" : "(")}${row(n.a, slash)}${mo(",")}${row(n.b, slash)}${mo(n.right ? "]" : ")")}</mrow>`;
  }
}

function esc(s: string): string {
  return s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
}
