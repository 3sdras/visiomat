# Marcos da v1 (um por sessão; commit ao fim de cada)

- [x] **M1 — Motor (só Rust, sem UI):** Q, Expr + formatação, Cell, operações e validações, geração de roteiros, `simulate`, todos os testes da ESPEC §3 e §4.3.
- [x] **M2 — Cena estática:** comandos Tauri de células, layout Svelte (toolbar, painel, status), PixiJS com células e glóbulos, criar/mover/apagar, câmera pan/zoom.
- [x] **M3 — Montagem:** máquina de estados da ESPEC §5, assemble/cancel/evaluate SEM animação (troca direta de estado), teclado.
- [x] **M4 — Animação:** intérprete roteiro → timeline GSAP para as cinco operações, tremida de erro.
- [x] **M5 — Abrir célula:** modo isolamento, replay, trilha, abertura recursiva.
- [x] **M6 — Acabamento:** critérios de aceite abaixo, desempenho com 999 glóbulos, polimento visual.

## Critérios de aceite (M6)
1. `3 + 5 =` pelo teclado: mãe tracejada, animação, célula 8 compacta com `3 + 5 = 8`.
2. `3 − 5 =`: glóbulos de 5 ficam vermelhos, 3 pares se anulam, resultado `3 − 5 = −2` com 2 vermelhos.
3. `(−2) × (−3)`: três cópias vermelhas de −2, depois viram azuis: `(−2) × (−3) = 6`.
4. `7 ÷ 2 =`: distribuição em 2 grupos, quociente 3 e célula "resto" 1 solta; status amarelo.
5. `6 ÷ 0` e `(−6) ÷ 2`: status vermelho, cena inalterada.
6. Duplo clique no 16 de `(1 + 7) × 2` mostra 8 e 2 e reexecuta; duplo clique no 8 mostra 1 e 7.
