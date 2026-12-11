# Especificação — Visiomat v4 (M18–M19)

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
3. "cada retângulo pequeno é 1/12: o inteiro tem 4 × 3 = 12" — números 1…12 no primeiro quadrado. As partes são
   p colunas por q linhas: só com p = q a legenda diz "quadradinho"; senão, "retângulo pequeno".
4. "5/3 são 5 linhas" (só se m > 1): `both` em m linhas; passando de um inteiro, entra o quadrado de baixo (com o
   primeiro número pintado de novo). Chave `5/3` à esquerda.
5. "em cima, 3 × 5 = 15; embaixo, 4 × 3 = 12: 3/4 × 5/3 = 15/12" — números 1…15 nas células `both`.
Denominador fora de 2…10: "use denominadores de 2 a 10" (no tema 3, "de 1 a 10").

### 4.2 Dividir por um inteiro (`n/p ÷ k`, p e k de 2 a 10)
O mesmo quadrado: (1) `3/4`; (2) "÷ 2: cortamos em 2 linhas iguais e ficamos com uma"; (3) "cada retângulo pequeno é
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
- `lesson(topic: "fractionOfFraction" | "divideByWhole" | "divideByFraction" | "minusTimesMinus" | "decimalSquare",
  a: [n, d], b: [n, d])`. Menos com menos: `a = [n, 1]`, `b = [m, 1]` valem −n e −m; 0,7²: `a = [k, 10]`, `b` não
  conta.

## 6. M19: o que ficou para depois
### 6.1 ÷ por fração na cena (Frações)
- O divisor pode ter peças (positivo). A pergunta é "quantas vezes B cabe em A": a lupa leva A e B ao denominador
  comum d (mesmo limite da soma: d ≤ 24), com a legenda "para ver quantas vezes cabe, tudo vira {d avos}".
- Passo novo `Measure { into, ruler, groups }`: as M peças de B são a régua; cada M peças de A cobrem a régua e
  viram um inteiro (cabe uma vez); a sobra r < M vira r peças de 1/M (a parte de uma vez). A régua some no fim.
  Valor: a/b. Sobra em peças menores que 1/24: "o pedaço ficaria menor que 1/24".
- Animação: a régua esmaece; cada pedaço de A vai para cima dela, peça sobre peça, pulsa e vira o que cabe, que
  volta para o lugar de A.

### 6.2 Número misto no rótulo (Frações)
- Resultado e peças criadas que passam de um inteiro (e não são inteiros) ganham o número misto:
  `7 ÷ 2 = 7/2 = 3 e 1/2`, `3/4 × 5/3 = 15/12 = 1 e 3/12`, `6/4 = 1 e 2/4`. Tamanhos misturados: o valor
  (`3/4 ÷ 1/2 = 3/2 = 1 e 1/2`).

## 7. Temas do M19
### 7.1 Menos com menos dá mais (`−n × (−m)`, n e m de 1 a 5)
A mesma ideia da cena: ser negativo é uma propriedade de cada item (vermelho; azul é positivo) e o sinal de menos
a inverte, como a tecla ± (`Flip`). Nada de "tirar": a subtração da cena também inverte e soma. Cada cópia de −n é
uma faixa de n partes, numa linha.
1. "Ser negativo é uma propriedade do número: aqui, vermelho é negativo e azul é positivo. −3 são 3 vermelhos."
2. "O sinal de menos inverte essa propriedade, como a tecla ±: −(−3) = 3" (os vermelhos viram azuis).
3. "−3 × 2 é juntar 2 vezes −3: dá −6" (duas faixas vermelhas; chaves −3 e −6).
4. "Em −3 × (−2), o sinal de menos do −2 inverte as cópias: cada vermelho vira azul" (como o `Flip` das cópias
   no × da cena).
5. "−3 × (−2) = +6: a propriedade foi invertida duas vezes, e inverter duas vezes volta ao positivo. Menos com
   menos dá mais."

### 7.2 0,7² fica menor (`0,k²`, de 0,1 a 1,5)
Retângulo com o inteiro em 10 × 10.
1. "0,7 são 7 décimos": 7 colunas de 10 pintadas.
2. "0,7² = 0,7 × 0,7: pegamos 0,7 do que está pintado": 10 linhas, 7 delas (verde).
3. Cada quadradinho é 1/100 = 0,01; os verdes, numerados, são 7 × 7 = 49.
4. "0,7² = 49/100 = 0,49. 0,7 era toda a parte pintada (70 quadradinhos); 0,7² é só 0,7 dela: multiplicar por
   menos que 1 diminui." Acima de 1 (1,5² = 2,25): "multiplicar por mais que 1 aumenta"; 1² = 1 não muda.
