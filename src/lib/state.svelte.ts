import type { SceneDto } from "./types";

export type Tool = "select" | "zoom";

/** Espelho do estado do Rust mais o estado puramente visual da UI. */
class AppState {
  scene = $state.raw<SceneDto>({ cells: [], status: { level: "ok", message: "" } });
  selected = $state<number | null>(null);
  tool = $state<Tool>("select");
  newValue = $state(1);
  topLevel = $derived(this.scene.cells.filter((c) => c.topLevel));

  /** Aplica a resposta de um comando: a cena do Rust substitui a atual. */
  async run(request: Promise<SceneDto>) {
    try {
      const scene = await request;
      this.scene = scene;
      if (this.selected !== null && !scene.cells.some((c) => c.id === this.selected)) {
        this.selected = null;
      }
    } catch (e) {
      this.scene = {
        ...this.scene,
        status: { level: "error", message: `falha ao falar com o motor: ${e}` },
      };
    }
  }
}

export const app = new AppState();
