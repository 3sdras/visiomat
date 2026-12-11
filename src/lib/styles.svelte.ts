import { style, type StyleId } from "./canvas/style";

/** Estilo dos objetos (ESPEC-v5 §5), lembrado entre sessões. */
const KEY = "visiomat.style";

export const STYLES: { id: StyleId; name: string; hint: string }[] = [
  { id: "classic", name: "Clássico", hint: "Pontos, pizzas e caixas de presente" },
  { id: "microscope", name: "Microscópio", hint: "Células vivas, organelas e vesículas" },
  { id: "boxes", name: "Caixas", hint: "Número é caixa aberta; incógnita, caixa fechada" },
];

function load(): StyleId {
  const saved = localStorage.getItem(KEY);
  return STYLES.some((s) => s.id === saved) ? (saved as StyleId) : "classic";
}

class Styles {
  #id = $state<StyleId>(load());

  constructor() {
    style.id = this.#id;
  }

  get id() {
    return this.#id;
  }

  set id(id: StyleId) {
    this.#id = id;
    style.id = id;
    localStorage.setItem(KEY, id);
  }
}

export const styles = new Styles();
