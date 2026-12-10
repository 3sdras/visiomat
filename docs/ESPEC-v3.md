# Especificação — Visiomat v3 (M16)

Complementa `ESPEC.md` (v1) e `ESPEC-v2.md`. O que não aparece aqui continua como lá. Marcos: `ROTEIRO.md`, M16.

## 1. O que muda
Parênteses aninhados animados só no `=`, botões ao quadrado e ao cubo, e um histórico com Apagar tudo, Desfazer e
Refazer. Isso tira da lista "depois da v2" (ESPEC-v2 §12) a mãe montada como operando e o desfazer.

## 2. Grupos: `( )`, `[ ]` e `{ }`
- Botões `(` e `)` (teclas `(` e `)`) em Inteiros, Álgebra e Mistério. Frações não tem grupos.
- **Montar**: `(` guarda o estado de fora (Ocioso, Aguarda B ou Aguarda operando) e a conta do grupo começa do zero.
  Dentro dele a montagem é a de sempre (ESPEC §5). `)` fecha o grupo:
  - conta montada → `group(mãe)`: ela vira um grupo, que é operando de outra conta;
  - um valor sozinho (`( 3 )`) entra como está, sem grupo;
  - o estado de fora recebe o grupo: Ocioso → A escolhida; Aguarda B → `assemble(a, op, grupo)`;
    Aguarda operando → `assemble_neg(grupo)`.
- `2 × ( 3 + 4 ) =` monta `3 + 4` dentro de `2 × …`, com as bordas tracejadas uma dentro da outra; nada anima antes do
  `=`. `( 3 + 4 ) × 2` também vale. Um grupo sozinho escolhido aceita `=`: `(3 + 4) =`.
- **`=`**: fecha os grupos abertos e avalia de dentro para fora, um nível por vez (`evaluate` devolve um roteiro por
  nível e a cena de antes de cada um). Passo a passo e Esc valem em cada nível; Esc pula também os níveis seguintes.
- **Rótulos**: o grupo digitado fica no rótulo, mesmo redundante (`(2 × 3) + 4`). O símbolo vem da profundidade:
  `( )` por dentro, `[ ]` em volta, `{ }` por fora: `{2 × [3 + (4 − 1)]} − 5`. No máximo três níveis (erro
  "no máximo três níveis: ( ), [ ] e { }"). O rótulo da própria célula não mostra os seus parênteses (`3 + 4 = 7`).
- **Erros na hora de montar**: a mãe montada guarda o valor previsto (só no Rust; a pílula mostra a expressão).
  `5 ÷ (3 − 3)` dá "não existe divisão por zero" ao fechar o `)`. Divisão com resto dentro de um grupo: "dentro de
  parênteses a divisão tem que ser exata". Uma conta montada sem `)` não é operando.
- **Esc** com grupo aberto desfaz só o que há dentro dele e volta ao estado de fora (`2 × _`). Esc numa conta montada
  desfaz a árvore inteira: as células voltam soltas.
- **± no meio da conta** (`2 × ± 3`): o oposto montado entra como B e o `=` anima os dois níveis: `2 × (−(3)) = −6`.
  No módulo Frações o oposto se resolve na hora, como antes.
- Balança: um grupo não é operando dela.
- A câmera centraliza e afasta quando a conta montada não cabe na vista.

## 3. Ao quadrado e ao cubo
- Botões `x²` e `x³` em Inteiros, Álgebra e Mistério: com uma célula (ou grupo) escolhida, montam `a²` ou `a³`
  (`assemble_power(a, n)`: o expoente nasce como célula). A animação é a da potência (ESPEC-v2 §4).
- Inteiros passa a ter potência, só por esses botões; `xⁿ` e a tecla `^` continuam só no Álgebra. Frações não tem.

## 4. Apagar tudo, Desfazer, Refazer
- Três botões em ícone abaixo das ferramentas (que também viram uma linha de ícones); `⌘Z` desfaz e `⇧⌘Z` refaz.
- O Rust guarda as **10** últimas cenas de cada módulo. Um passo é uma ação que muda a cena a partir de uma cena sem
  conta montada: montar e `=` contam como um passo só; desfazer no meio de uma montagem a descarta.
- Arrastar e abrir células não entram no histórico. Ação nova apaga o que havia para refazer.
- **Apagar tudo** some com tudo da cena e pode ser desfeito. Na Caixa-mistério, volta ao começo da rodada (o placar
  fica).
- Na Caixa-mistério, Chutar e Novo desafio zeram o histórico: desfazer não devolve pontos.

## 5. Comandos novos
`group(mother)`, `assemble_power(a, n)`, `undo`, `redo`, `clear`. `SceneDto` ganha `canUndo` e `canRedo`;
`EvalDto` ganha `stages` (a cena antes de cada nível, quando os níveis tocam um depois do outro).
