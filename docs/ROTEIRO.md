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

# Marcos da v2 (`ESPEC-v2.md`; um por sessão; commit ao fim de cada)

- [x] **M7 — Motor algébrico (só Rust, sem UI):** `Poly`, `Glob.degree`, `Expr::Var`, `Op::Pow`/`Op::Subst`, `Module`; formatação (ESPEC-v2 §4.1); roteiros de +, −, oposto, ×, ÷, aⁿ e `[x = n]` com `Pack`/`Unpack`; `simulate` com grau; testes de §4.1 e §5.3. Todos os testes da v1 continuam passando.
- [x] **M8 — Caixas na tela:** seletor de módulo (Inteiros fica idêntico à v1), botão e tecla `x`, botões `xⁿ` e `x =`, desenho da caixa (sinal, faixas, expoente), layout por grau, animação de `Pack`.
- [x] **M9 — Zoom semântico:** três níveis de detalhe da caixa conforme o tamanho na tela, com transição suave; estrutura de x² por dentro.
- [x] **M10 — Substituir `x = n`:** animação de `Unpack` (tampa abre, itens saem), abertura em cascata por grau, história e reabertura com os pontos visíveis no zoom.
- [x] **M11 — Potência:** `aⁿ` de ponta a ponta (cópias nascendo dos pontos do expoente, multiplicações encadeadas), inclusive para números (`2³`).
- [x] **M12 — Equações (balança):** detalhar ESPEC-v2 §8 no início; montar, operar dos dois lados, detectar "resolvida", Conferir.
- [x] **M13 — Caixa-mistério:** detalhar ESPEC-v2 §9 no início; segredo só no Rust, desafios por nível, palpite e revelação.
- [x] **M14 — Frações I:** detalhar ESPEC-v2 §10 no início; lupa `Refine`/`Coarsen`, desenho em fatias, soma e subtração pelo MMC.
- [x] **M15 — Frações II:** divisão sem resto (`7 ÷ 2 = 3½`), simplificar pelo MDC, multiplicação por fração.

## Critérios de aceite (v2)
1. Álgebra: `x + x =` mostra duas caixas azuis, `2x`; `x − x =` aniquila as caixas, `0`.
2. `2 × (x + 3) =` clona caixa e pontos: `2 × (x + 3) = 2x + 6`.
3. `(x + 1) × (x − 1) =`: nasce uma caixa x² (faixas e `2`), as caixas x se anulam: `x² − 1`.
4. `x xⁿ 3 =` mostra `x³` com o expoente 3; `x xⁿ 0` dá erro vermelho.
5. `(2x + 6) ÷ 2 = x + 3`; `(x + 1) ÷ 2` dá erro vermelho, cena inalterada.
6. `2x + 6 [x = 4]`: as caixas abrem em 4 pontos cada, resultado `14`; `x² [x = −3]` abre em dois níveis e termina com 9 azuis.
7. Zoom: aproximar uma caixa x² mostra caixas x por dentro; afastar volta à caixa fechada sem salto.
8. Balança `2x + 6 = 14`: `− 6` e `÷ 2` dos dois lados levam a `x = 4` verde; Conferir confirma.
9. Caixa-mistério: `[?] + 3` mostra 7 pontos com a caixa fechada; palpite 4 abre a caixa.
10. Frações: `½ + ⅓` refina para sextos e dá `5/6`; `7 ÷ 2 = 3½`.
11. O módulo Inteiros passa nos critérios 1–6 da v1 sem nenhuma mudança visível.

# Marcos depois da v2 (`ESPEC-v3.md`)

- [x] **M16 — Grupos, potências e histórico:** `( )` aninhados animados no `=` de dentro para fora, rótulos com
  `( ) [ ] { }`, botões `x²` e `x³`, Apagar tudo, Desfazer e Refazer (10 passos por módulo).

## Critérios de aceite (M16)
1. `2 × ( 3 + 4 ) =`: o grupo anima primeiro (7), depois `2 × 7`: `2 × (3 + 4) = 14`.
2. `( 2 × ( 3 + ( 4 − 1 ) ) ) − 5 =` mostra `{2 × [3 + (4 − 1)]} − 5` e termina em `= 7`.
3. `5 ÷ ( 3 − 3 )`: erro vermelho ao fechar o `)`, cena inalterada.
4. Em Inteiros, `3 x² =` dá `3² = 9`; `± 2 =` e depois `x³ =` dão `(−(2))³ = −8`.
5. Apagar tudo e `⌘Z` trazem a cena de volta; `⇧⌘Z` refaz.

- [x] **M17 — Frações em ritmo de aula:** câmera de perto, peças até 1/24, denominador comum com legenda, cortes e
  rótulos `4/3 = 8/6`, montagem do resultado peça a peça (ESPEC-v3 §6).

## Critérios de aceite (M17)
1. `4/3 − 1/2 =`: legenda "terços e meios não se juntam: tudo vira sextos"; cortes; `4/3 = 8/6` e `1/2 = 3/6`; três
   pares se anulam um a um; `5/6` numa pizza.
2. `1/8 + 1/6 = 7/24`, com as fatias de 1/24 visíveis; `1/5 + 1/7` dá "o denominador comum passa de 24".
3. Durante a reação as fatias formam pizzas (não se empilham), e a conta ocupa a maior parte da vista.

# Modo Por quê? (`ESPEC-v4.md`)

- [x] **M18 — Por quê? com três temas de frações:** quinto módulo com aulas por tema, uma etapa por clique;
  fração de fração e dividir por um inteiro no retângulo, dividir por uma fração em faixas (ESPEC-v4).

## Critérios de aceite (M18)
1. `3/4 × 5/3`: 3 colunas de 4; 1 linha de 3 (3 retângulos pequenos); `4 × 3 = 12` numerado; 5 linhas com o
   quadrado de baixo; `15/12` com 15 retângulos pequenos numerados.
2. `3/4 ÷ 2 = 3/8`, com "dividir por 2 é o mesmo que pegar 1/2".
3. `3/4 ÷ 1/2`: quartos nas duas faixas, 1/2 cabe 1 vez e meia, `3/2` e "o mesmo que 3/4 × 2/1"; `3 ÷ 1/2 = 6`;
   `1/4 ÷ 3/4 = 1/3` ("não cabe nem uma vez").
4. ◀ Voltar mostra a etapa anterior; Recomeçar volta à primeira; Espaço e clique avançam.
5. `1/7 ÷ 1/9` dá "o denominador comum passa de 24"; a cena dos outros módulos fica como estava.

- [x] **M19 — o que ficou para depois:** ÷ por fração na cena do Frações (quantas vezes cabe, passo `Measure`),
  número misto nos rótulos e os temas "menos com menos dá mais" e "0,7² fica menor" no Por quê? (ESPEC-v4 §6–7).

## Critérios de aceite (M19)
1. Frações: `3/4 ÷ 1/2` passa A e B a quartos, mede 2/4 (um inteiro) e sobra 1 quarto (1/2 de vez):
   `3/4 ÷ 1/2 = 3/2 = 1 e 1/2`; `3 ÷ 1/2` dá 6 inteiros; divisor negativo recusa.
2. Rótulos: `7 ÷ 2 = 7/2 = 3 e 1/2`; `6/4 = 1 e 2/4`.
3. Por quê?: `−3 × (−2)` em 5 etapas termina com 6 positivos e "= +6"; `0,7²` termina com 49 quadradinhos
   numerados e "0,49"; `1,5²` usa 2 × 2 inteiros e "2,25"; as setas param em −5 e em 1,5.

# Cores (`ESPEC-v5.md`)

- [x] **M20 — Cores:** paletas Escura, Clara, Lousa e Papel; editor com as oito cores principais e "Mais cores",
  prévia ao vivo; paletas do usuário salvas no localStorage, renomeáveis e apagáveis (ESPEC-v5).

## Critérios de aceite (M20)
1. Cores → Clara: cena, painéis e barra de status mudam na hora; células, seleção e câmera continuam onde
   estavam; o app reaberto volta na Clara.
2. Duplicar a Escura, mudar Fundo e Positivo: a cena muda a cada ajuste; Cancelar volta à Escura.
3. Salvar uma paleta nova com outro nome: aparece na lista, fica escolhida e sobrevive a fechar e abrir o app;
   Editar renomeia; Apagar (dois cliques) volta à Escura.
4. Positivo e negativo parecidos dão aviso no editor.
5. Inteiros, Álgebra (caixas abertas e fechadas), Mistério, Frações (pizzas) e Por quê? (tons e números das
   aulas) ficam legíveis nas quatro prontas; trocar durante a reação do `=` muda o fundo na hora e o resto no fim.

- [x] **M21 — Estilo:** Clássico e Microscópio (membrana dupla que respira, organelas, vesículas, fundo de
  microscópio), botão Estilo ao lado de Cores, lembrado entre sessões (ESPEC-v5 §5).

## Critérios de aceite (M21)
1. Estilo → Microscópio: células, glóbulos, pizzas e caixas mudam na hora, sem mexer em posições, seleção ou
   câmera; Clássico volta ao desenho de antes; o app reaberto lembra a escolha.
2. Inteiros `3 − 6`, Álgebra `x³ [x = 2]` (as vesículas abrem em cascata até 8), Frações `1/2 + 1/3` e a balança
   do Mistério com o `?` animam e terminam como no Clássico.
3. As células paradas respiram; os glóbulos não se mexem; durante a reação, nada respira.
4. Microscópio com as quatro paletas: positivo e negativo distintos; o fundo não esconde nada.

- [x] **M22 — Estilo Caixas:** número é caixa aberta, incógnita é caixa fechada com fita; pontos e pizzas
  continuam (ESPEC-v5 §6).

## Critérios de aceite (M22)
1. Estilo → Caixas: as células viram caixas abertas e as caixas `x` viram caixas fechadas com fita, sem mudar
   posições; Clássico volta ao de antes.
2. Álgebra `x² [x = 2]`: as tampas saem, as caixas `x` caem nas caixas abertas e terminam em 4 pontos.
3. Frações: a pizza dentro da caixa aberta, legível; a parede do fundo não cobre nenhum item.

- [x] **M23 — Arte sob medida:** Microscópio (lâmina suja, células e organelas irregulares) e Caixas (mesa,
  papelão, bolinhas de gude, caixas pintadas) com arte própria e cores fixas; Cores só no Clássico (ESPEC-v5 §7).

## Critérios de aceite (M23)
1. Estilo → Microscópio ou Caixas: a cena e a interface trocam para a arte e as cores do estilo, sem mudar
   posições; o botão Cores fica apagado; voltar ao Clássico devolve a paleta escolhida antes.
2. Álgebra `x³ [x = 2]` nos dois estilos: as caixas abrem, o conteúdo cabe dentro da boca e termina como no
   Clássico.
3. Frações `3/4` e `5/7`: as peças irregulares ou de madeira formam a pizza, legíveis.
4. A forma de cada célula não salta enquanto ela cresce ou encolhe na reação.

Pendente do M23: a balança do Mistério (com o `?`) ainda não foi conferida no Microscópio nem nas Caixas.

- [x] **M24 — Oficina:** sexto módulo, as listas Typst do professor por tópico e a solução passo a passo de cada
  item, a pedido; leitor de Typst e Jogo de sinais (ESPEC-v7).

## Critérios de aceite (M24)
1. Oficina → Jogo de sinais: os 104 itens aparecem como no papel (expoentes, condições como "com n ∈ ℕ").
2. Ver solução abre um passo por vez; Tudo abre o resto; trocar de item fecha a solução; ← → e Enter funcionam.
3. A resposta de cada item bate com o gabarito do professor (teste); `−2²`, `0 · (−5)` e os itens com `n`
   explicam a armadilha e a paridade, caso a caso quando depende de `n`.
4. Voltar a um módulo da cena devolve a cena como estava.
- [ ] **M25 — Monômios:** solução passo a passo dos monômios (ESPEC-v7 §3.2).
- [ ] **M26 — Mais listas:** abrir lista `.typ` de fora e outro parecido gerado pelo Rust (ESPEC-v7 §5).
- [ ] **M27 — Lentes:** jogo de classificação: criaturas feitas dos próprios glóbulos, lentes
  Pares e Retângulos, gavetas Par × Ímpar e Primo × Composto, veredito do Rust e Álbum (ESPEC-v6, rascunho).
- [ ] **M28 — Mais lentes:** Fileiras de k e Quadrado, eixos de múltiplos e quadrados (ESPEC-v6 §3–4).
