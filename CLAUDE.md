# Visiomat

App desktop (macOS/Linux/Windows) que mostra aritmética como células com glóbulos animados.
Especificação: `docs/ESPEC.md` (v1), `docs/ESPEC-v2.md` (o que muda na v2), `docs/ESPEC-v3.md` (M16–M17), `docs/ESPEC-v4.md` (M18–M19, modo Por quê?) e `docs/ESPEC-v5.md` (M20 Cores, M21–M23 Estilo), `docs/ESPEC-v6.md` (M27–M28 Lentes, rascunho) e `docs/ESPEC-v7.md` (M24–M26 Oficina, rascunho). Marcos: `docs/ROTEIRO.md`. Trabalhe só no marco indicado.

## Stack
- Tauri 2 + Rust (`src-tauri/`): estado canônico, álgebra, geração de roteiros.
- Svelte 5 (runes) + TypeScript strict (`src/`): UI periférica e espelho do estado. Manter a estrutura gerada pelo template.
- PixiJS v8 + GSAP 3 (`src/lib/canvas/`): renderização e interpretação de roteiros. Sem PixiPlugin, sem motor de física.

## Regra de ouro
O Rust decide O QUE acontece (valores, expressões, roteiro de passos sobre glóbulos).
O TypeScript decide COMO aparece (layout, posições, easing, tempo).
O front nunca calcula matemática nem decide resultados.

## Comandos
- `npm run tauri dev` — rodar
- `cd src-tauri && cargo test` — testes do motor
- `cd src-tauri && cargo clippy -- -D warnings`
- `npm run check` — tipos do front

## Convenções
- Identificadores em inglês; textos da interface em português do Brasil.
- Respostas curtas: código e comandos, sem explicações longas.
- Matemática sempre com o tipo `Q` (racional); nunca f64.
- Todo roteiro novo exige teste de simulação (ESPEC §4.3).
- Antes de declarar uma tarefa concluída: `cargo test`, `cargo clippy` e `npm run check` sem erros.
