import * as api from "./api";
import { app } from "./state.svelte";

/** Modo Por quê? (ESPEC-v4 §2): pede a aula ao Rust; erro de regra vai para a barra de status. */
export async function startLesson() {
  app.error = null;
  const p = app.params[app.topic];
  try {
    const r = await api.lesson(app.topic, p.a, p.b);
    if (r.error || !r.lesson) {
      app.error = { level: "error", message: r.error ?? "aula vazia" };
      return;
    }
    app.lesson = r.lesson;
    app.lessonStep = 0;
    app.lessonRun++;
  } catch (e) {
    app.error = { level: "error", message: `falha ao falar com o motor: ${e}` };
  }
}

export function nextStep() {
  if (app.lesson && app.lessonStep < app.lesson.steps.length - 1) app.lessonStep++;
}

export function prevStep() {
  if (app.lessonStep > 0) app.lessonStep--;
}

export function restartLesson() {
  app.lessonStep = 0;
  app.lessonRun++;
}
