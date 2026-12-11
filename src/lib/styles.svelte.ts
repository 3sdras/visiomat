import { loadSkin } from "./canvas/skin";
import { style, type StyleId } from "./canvas/style";

/** Estilo dos objetos (ESPEC-v5 §5–7), lembrado entre sessões. */
const KEY = "visiomat.style";

export const STYLES: { id: StyleId; name: string; hint: string }[] = [
  { id: "classic", name: "Clássico", hint: "Pontos, pizzas e caixas de presente" },
  { id: "microscope", name: "Microscópio", hint: "Uma lâmina no microscópio: células, organelas e vesículas" },
  { id: "boxes", name: "Caixas", hint: "Material na mesa: número é caixa aberta; incógnita, caixa fechada" },
];

function load(): StyleId {
  const saved = localStorage.getItem(KEY);
  return STYLES.some((s) => s.id === saved) ? (saved as StyleId) : "classic";
}

class Styles {
  #id = $state<StyleId>(load());
  /** Muda quando as peças de um estilo ficam prontas: a cena redesenha. */
  ready = $state(0);

  constructor() {
    style.id = this.#id;
    this.#load(this.#id);
  }

  get id() {
    return this.#id;
  }

  set id(id: StyleId) {
    this.#id = id;
    style.id = id;
    localStorage.setItem(KEY, id);
    this.#load(id);
  }

  #load(id: StyleId) {
    if (id !== "classic") void loadSkin(id).then(() => this.ready++);
  }
}

export const styles = new Styles();
