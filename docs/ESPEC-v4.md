# Especificação — Visiomat v4 (M18)

Delta sobre a v3. O que não está aqui continua valendo.

## 1. O que muda
- Um quinto botão de módulo, **Por quê?**: aulas sobre dúvidas recorrentes, uma por tema. A cena (Inteiros,
  Álgebra, Mistério, Frações) não muda; legendas novas só entram aqui, nunca na cena.
- M18 traz três temas de frações: fração de fração, dividir por um inteiro e dividir por uma fração.
- A estrutura serve para os próximos temas (menos com menos, 0,7² fica menor…): cada tema é um gerador de aula
  no Rust com legendas próprias; os números escolhidos só preenchem as lacunas.

## 2. O modo Por quê?
- A barra lateral mostra os temas e, abaixo, os números do exemplo (setas − e + no numerador e no denominador) e
  **Começar**. Trocar de tema ou de número não começa sozinho.
- A tela mostra a legenda da etapa no alto, o desenho no meio e, embaixo, **◀ Voltar**, `etapa n de N`,
  **Avançar ▶** e **Recomeçar**. Clique no desenho, Espaço, → ou Enter avançam; ← volta. Voltar mostra a etapa
  anterior sem animar.
- O painel direito e os botões de velocidade somem no modo; a câmera não se move (o desenho se ajusta à tela).
- Sair: clicar em outro módulo. O app lembra o modo da última sessão.

## 3. Formato da aula (Rust → front)
- `lesson(topic, a, b)` → `{ lesson?, error? }`. `a` e `b` são `[numerador, denominador]`; no tema 2, `b` é
  `[k, 1]`. Erro de regra vem em `error` (texto da barra de status).
- `Lesson { title, steps: [{ caption, picture }] }`. Cada etapa traz o desenho inteiro; o front anima a diferença
  de uma etapa para a próxima.
- `Picture { units, braces }`:
  - `Unit { x, y, strip, cols, rows, cells, numbers }`: um inteiro na posição (x, y) da grade de inteiros;
    quadrado ou faixa (`strip`, só `rows` = 1), cortado em `cols` colunas e `rows` linhas. `cells[i]` (linha a
    linha) é o tom: `empty`, `a` (primeiro número), `b` e `b2` (segundo número, cópias alternadas), `both`
    (as duas coisas: o produto), `part` (parte de uma cópia). `numbers[i]` > 0 escreve o número na célula.
  - `Brace { axis, line, from, to, after, text }`: chave com texto. `axis` `x`: colunas `from..to` (contadas
    através dos inteiros) da linha de inteiros `line`; em cima (`after` falso) ou embaixo. `axis` `y`: linhas
    `from..to` da coluna de inteiros `line`; à esquerda ou à direita.
- O front decide tamanhos, cores dos tons, posições e animação. Animação de uma etapa para a próxima: inteiros
  novos aparecem; cortes novos crescem do centro; tons mudam célula a célula, em ordem de leitura; números
  aparecem um a um; chaves trocam com esmaecer.

## 4. Temas do M18
Frações positivas; numerador de 1 até 3 inteiros (3 × denominador). Fora disso: "use frações entre um pedaço e 3
inteiros". Valores dos exemplos iniciais: `3/4 × 5/3`, `3/4 ÷ 2`, `3/4 ÷ 1/2`.

### 4.1 Fração de fração (`n/p × m/q`, p e q de 2 a 10)
Quadrados lado a lado para o primeiro número (mais de um inteiro: mais quadrados para a direita) e um embaixo do
outro para o segundo.
1. `3/4`: o inteiro cortado em 4 colunas, 3 pintadas (`a`). Chave `3/4` em cima.
2. "1/3 de 3/4": 3 linhas, fica uma; as células pintadas dessa linha viram `both`. Chave `1/3` à esquerda.
3. "cada quadradinho é 1/12: o inteiro tem 4 × 3 = 12" — números 1…12 no primeiro quadrado.
4. "5/3 são 5 linhas" (só se m > 1): `both` em m linhas; passando de um inteiro, entra o quadrado de baixo (com o
   primeiro número pintado de novo). Chave `5/3` à esquerda.
5. "em cima, 3 × 5 = 15; embaixo, 4 × 3 = 12: 3/4 × 5/3 = 15/12" — números 1…15 nas células `both`.
Denominador fora de 2…10: "use denominadores de 2 a 10" (no tema 3, "de 1 a 10").

### 4.2 Dividir por um inteiro (`n/p ÷ k`, p e k de 2 a 10)
O mesmo quadrado: (1) `3/4`; (2) "÷ 2: cortamos em 2 linhas iguais e ficamos com uma"; (3) "cada quadradinho é
1/8"; (4) "3/4 ÷ 2 = 3/8: dividir por 2 é o mesmo que pegar 1/2", números nas células `both`. k fora de 2…10:
"divida por um inteiro de 2 a 10".

### 4.3 Dividir por uma fração (`n/p ÷ m/q`, p e q de 1 a 10)
Duas faixas, uma embaixo da outra (o dividendo em cima), com tantos inteiros quantos o maior dos dois pede.
1. `3/4`: a faixa do inteiro cortada em 4, 3 pintadas (`a`).
2. "÷ 1/2 pergunta: quantas vezes 1/2 cabe em 3/4?" — a segunda faixa com 1/2 (`b`).
3. Denominador comum d (só se p ou q ≠ d): as duas faixas cortadas em d; "3/4 são 3 quartos; 1/2 são 2 quartos".
   d > 24: "o denominador comum passa de 24".
4. Cópias do divisor ao longo do dividendo, em `b`/`b2` alternados, com chaves `1`, `2`…; a sobra em `part` com
   chave `r/M`: "cabe 1 vez e sobra 1 quarto: 1 de 2 pedaços de 1/2, ou seja, 1/2 de vez" (ou "cabe 2 vezes,
   sem sobrar nada"; ou "não cabe nem uma vez: …").
5. "3/4 ÷ 1/2 = 3 ÷ 2 = 3/2: o mesmo que 3/4 × 2/1" (N ÷ M em pedaços de 1/d; o resultado em `Q`).

## 5. Comandos novos
- `lesson(topic: "fractionOfFraction" | "divideByWhole" | "divideByFraction", a: [n, d], b: [n, d])`.
