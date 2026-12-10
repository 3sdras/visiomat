# Especificação — Visiomat v2

Complementa `ESPEC.md` (v1). O que não aparece aqui continua como na v1. Marcos: `ROTEIRO.md`, M7 em diante.
As seções 1–10 valem para os marcos M7–M15, no nível de detalhe da v1.

## 1. Conceito
- Além dos pontos (glóbulos, ±1), uma célula pode conter **caixas**. Uma caixa é uma variável: guarda uma quantidade
  que ninguém vê. A caixa azul vale +x e a vermelha vale −x.
- `2x + 6` é uma célula com 2 caixas e 6 pontos. Caixas e pontos seguem as mesmas regras de sempre: uma caixa azul e
  uma vermelha se anulam, e caixa com ponto não se anula.
- **Grau**: multiplicar caixa por caixa embrulha de novo. A caixa x² tem faixas na lateral e o expoente `2` no canto
  superior direito; x³, x⁴, … seguem o mesmo desenho, com o expoente correspondente. Ponto = grau 0.
- **Abrir a caixa** (`x = n`): cada caixa despeja n itens de um grau abaixo. Uma caixa x² vira n caixas x, e cada uma
  delas vira n pontos. Assim a substituição reaproveita a abertura recursiva da v1.
- Uma variável só: **x**. Mais variáveis (x, y, caixas mistas `xy`) ficam para depois da v2.

## 2. Módulos
Seletor no topo da barra lateral: um botão por módulo (Inteiros, Álgebra, Mistério, Frações).
A barra lateral cabe em 1280×800 sem rolar em todos os módulos: botões de operação três por linha, peças quatro por linha, em fração empilhada (1 sobre o denominador) do tamanho das teclas numéricas; velocidade e Passo a passo ficam na barra de status, à direita. O painel direito recolhe (ESPEC §7) e
cada módulo lembra se ele está aberto; por padrão só o Mistério o abre, pelos controles do jogo. Cada módulo tem a sua cena; trocar de módulo não apaga a cena dos outros
(tudo em memória, sem salvar em disco). O último módulo usado fica guardado entre sessões.

| Módulo | O que oferece | Marcos |
|---|---|---|
| Inteiros | a v1, sem nenhuma mudança | — |
| Álgebra | inteiros + caixas, expoentes, potência, `x = n` e equações | M7–M12 |
| Caixa-mistério | jogo: a caixa guarda um número escondido | M13 |
| Frações | pontos divididos em partes iguais | M14–M15 |

O motor é um só. O módulo decide quais operações são permitidas e quais teclas aparecem.

## 3. Modelo de dados (Rust)
```rust
pub type Degree = u8;                                   // 0 = ponto; 1..=9 = caixa x^grau
pub struct Poly { terms: BTreeMap<Degree, Q> }          // sem coeficiente zero; vazio = 0
pub struct Glob { pub id: GlobId, pub sign: Sign, pub degree: Degree }
pub enum Op { Add, Sub, Mul, Div, Pow, Subst }          // Pow: aⁿ; Subst: a [x = n]
pub enum Expr { Lit(Q), Var, Neg(Box<Expr>), Bin(Op, Box<Expr>, Box<Expr>) }
pub enum Module { Integers, Algebra, Mystery, Fractions }
pub struct Cell { pub value: Poly, /* demais campos como na v1 */ }
```
- `value` passa de `Q` para `Poly`. Uma célula sem caixas tem o polinômio de grau 0 e se comporta como na v1.
- Célula compacta simplificada: para cada grau g com coeficiente c, há exatamente |c| itens de grau g e sinal de c.
- Coeficientes inteiros nos módulos Inteiros, Álgebra e Caixa-mistério (`Q` com den = 1); frações só no módulo
  Frações.
- Limites (erro com a cena inalterada): grau ≤ 9 → "grau grande demais (máximo 9)"; |coeficiente| ≤ 99 em cada grau
  ≥ 1 → "caixas demais para visualizar"; pontos ≤ 999, como na v1. Nos roteiros que criam itens (×, aⁿ, `[x = n]`),
  no máximo 999 itens vivos em qualquer passo → "valor grande demais para visualizar". Exemplo: `(x + 31)(x − 31)` dá
  erro porque nascem 32 × 32 cópias, embora `x² − 961` caiba. Soma e subtração seguem a v1, que só limita o resultado.
- Fora dos módulos com caixas, `x` e `[x = n]` dão erro "não disponível neste módulo". A potência também dava; desde o
  M16 Inteiros a tem pelos botões `x²` e `x³` (ESPEC-v3 §3).

## 4. Operações no módulo Álgebra
| Op | Regra | Erro |
|---|---|---|
| a + b, a − b, −a | soma termo a termo | — |
| a × b | distributiva: cada item de B multiplica todos os itens de A | — |
| aⁿ | a × a × … × a; n é uma célula só de pontos, 1 ≤ n ≤ 9 | n fora de 1..=9 → "v2: expoente de 1 a 9"; n com caixa → "o expoente tem que ser um número" |
| a ÷ b | b só de pontos, b > 0. Sem caixas em A: como na v1 (resto), mas aceita a < 0 quando a divisão é exata. Com caixas em A: cada coeficiente tem que ser múltiplo de b | b = 0; b com caixa → "v2: só divide por número"; b < 0 → "v2: divisor tem que ser positivo"; a < 0 sem caixas e com resto → "divisão com resto só com naturais"; coeficiente não múltiplo → "só divide quando cada parte se reparte igualmente" |
| a [x = n] | substitui x por n em A; n é uma célula só de pontos (pode ser negativa ou 0) | n com caixa → "x só pode valer um número"; A sem caixas → "não há caixa para abrir" |

- O resultado de `[x = n]` entra nas contas seguintes como literal, como o quociente na v1; a substituição continua
  visível ao abrir a célula.
- A célula resto da v1 só aparece em divisão sem caixas.

### 4.1 Formatação
- Polinômio, do maior para o menor grau: `2x² − 3x + 1`; coeficiente 1 omitido (`x`, `−x²`); zero → `0`.
- Potência com expoente sobrescrito: `x²`, `(x + 1)²`, `2³`, `(−2)²`. Base composta ou negativa vai entre parênteses.
  O expoente e o n de `[x = n]` entram pelo valor: se vieram de uma conta, ela fica na história do operando.
- Expressão: `×` explícito entre fatores (`2 × (x + 3)`); a juxtaposição (`2x`) só aparece no valor.
- Substituição: `<expr de A> [x = n]`. Exemplo: `2 × (x + 3) [x = 4] = 14`.
- Rótulo da célula avaliada: `<expr> = <valor>`, como na v1. Se os dois textos forem iguais (`x²` avaliado a partir
  de `x` e 2), mostra só um.
- Testes obrigatórios: `x + x = 2x`; `x − x = 0`; `2 × (x + 3) = 2x + 6`; `(x + 1) × (x − 1) = x² − 1`;
  `x × x × x = x³` (avaliado em dois passos); `(x + 1)² = x² + 2x + 1`; `(2 × x + 6) ÷ 2 = x + 3`;
  `2 × (x + 3) [x = 4] = 14`; `x² [x = −3] = 9`.

## 5. Roteiros (v2)
### 5.1 Passos novos
```rust
Step::Pack   { globs: Vec<GlobId>, by: Degree }                 // embrulha de novo: grau sobe `by`
Step::Unpack { boxes: Vec<(GlobId, Vec<GlobId>)>, flip: bool }  // cada caixa abre em itens de um grau abaixo
```
- No `Unpack`, cada caixa some e no lugar dela nascem |n| itens de grau − 1, com o sinal da caixa, trocado se `flip`
  (n < 0). Com n = 0, a lista de criados é vazia. Todas as caixas de um mesmo `Unpack` abrem na mesma quantidade.
- Os passos da v1 não mudam, mas agora valem para itens de qualquer grau. `Clone` copia o grau da origem. `Annihilate`
  só junta pares de mesmo grau e sinais opostos.

### 5.2 Roteiro por operação
- **+, −, oposto**: como na v1. A aniquilação acontece por grau, numa fase só.
- **×**:
  1. `Wrap`;
  2. para cada item t de B, uma fase `Clone` (cópia de todos os itens de A);
  3. `Consume` (A e B);
  4. `Flip` (cópias geradas por itens negativos de B);
  5. `Pack` (cópias geradas por caixas de B, uma entrada por grau, `by` = grau de t; numa fase só);
  6. `Merge` (cópias na mãe);
  7. `Annihilate`, se houver pares;
  8. `Collapse`.

  Sem caixas, isso se reduz exatamente ao roteiro da v1. Em `(x + 1)(x − 1)` os termos em x se anulam: a diferença
  de quadrados fica visível.
- **aⁿ**:
  1. `Wrap`;
  2. `Clone` de A para cada ponto de B além do primeiro, uma fase por ponto;
  3. `Consume` (B);
  4. n − 1 multiplicações em sequência dentro da mesma mãe, cada uma com o roteiro do × (resultado acumulado × próxima cópia);
  5. `Collapse`.

  Na tela, cada cópia vinda do expoente é um fator com moldura própria (a mãe mostra `2 2 2`). Em cada
  multiplicação, ficam acesos só o produto acumulado e o fator em ação; os que esperam a vez ficam esmaecidos, e as
  cópias nascem logo depois do fator em ação. O `Merge` junta o produto num fator emoldurado no começo da fila:
  `2 2 2` → `4 2` → `8`. O front reconhece a potência pelo símbolo `^` da mãe; o × comum não muda.
- **÷ com caixas**:
  1. `Wrap`;
  2. `MakeGroups` (b);
  3. rodadas de `Deal` do maior grau para o menor (uma fase por rodada; uma rodada reparte b itens do mesmo grau e sinal);
  4. `Collapse` (um grupo) com `Consume` (demais grupos e marcadores).
- **[x = n]**:
  1. `Wrap`;
  2. `Consume` (pontos de B);
  3. para cada grau, do maior até 1, uma fase `Unpack` com todas as caixas daquele grau, seguida de `Annihilate` dos
     pares que a abertura formou, se houver (em `x² − 2x [x = 2]`, as caixas x se anulam antes de virar pontos);
  4. `Collapse`.

### 5.3 Invariantes (cargo test)
- `simulate` passa a acompanhar o grau de cada item. O multiset final (id, sinal, grau) é idêntico aos `globs` da célula
  avaliada.
- Contrato da v1 mantido: no máximo um passo por item em cada fase; nada usado depois de `Consume`, `Annihilate` ou
  `Unpack`.
- `Pack` nunca passa do grau 9; `Annihilate` só junta itens de mesmo grau.
- Testes por amostragem:
  - todos os pares A, B com A em {a·x + b : a, b ∈ −3..=3} e B em −3..=3, para +, −, × (÷ e `[x = n]` onde válidos);
  - os produtos (a·x + b)(c·x + d) com coeficientes em −2..=2;
  - aⁿ para a em −3..=3 e n em 1..=3.

## 6. Interação
- Tecla e botão **x** (só no Álgebra) criam uma célula com uma caixa, no centro da vista, e a usam como próximo
  operando se o estado pedir um, como os dígitos. `± x` monta `−(x)`.
- Botões novos na grade de operações: `xⁿ` (potência, tecla `^`) e `x =` (substituir, tecla `s`; `=` e `Enter`
  continuam sendo "igual"). Seguem a ordem da conta: A, operação, B.
- Status, como na v1: `x + 3 _`, `2x + 6 [x = _]`, `x ^ _`.
- Abrir célula, trilha, velocidade e passo a passo funcionam como na v1.

## 7. Interface
- **Caixa**: quadrado arredondado do tamanho de 2×2 pontos, com tampa, um laço e a letra `x`. Azul para +, vermelha
  para −. A partir do grau 2: faixas na lateral (uma por grau acima de 1, até 3 faixas visíveis) e o expoente no canto
  superior direito.
- **Layout da célula**: uma faixa por grau, do maior (em cima) para o menor; os pontos sempre embaixo. Acima de 100
  itens de um grau, vale a regra da v1 (grade 10×10 esmaecida + número).
- **Animações novas**:
  - `Pack`: uma segunda embalagem envolve a cópia e ganha faixa e expoente;
  - `Unpack`: a tampa sobe girando e esmaece, os itens de um grau abaixo pulam de dentro da caixa (em leque) e
    o corpo some; depois os itens vão para a grade. As caixas do mesmo grau abrem em cascata. Bem afastado
    (bloco), a caixa só some.

  Easing e tempos como na v1.
- **Zoom semântico** (só front, M9). Por tamanho da caixa na tela:
  - menor que ~24 px: um bloco com `x`;
  - normal: a caixa fechada;
  - maior que ~96 px: a caixa fica translúcida e mostra a estrutura de dentro. Uma caixa x² mostra caixas x lado a
    lado com reticências, porque a quantidade é desconhecida. Uma caixa cujo valor é conhecido (ao reabrir uma
    `[x = n]` ou no Caixa-mistério depois de revelar) mostra o conteúdo: |n| itens de um grau abaixo, com o sinal
    trocado se n < 0 (até 9 em grade; acima, grade 3×3 esmaecida com o número). Ao reabrir, `open_cell` informa
    `known: { label, count, flip }`, da substituição mais interna do caminho aberto; vale também na reexecução.

  As transições entre os níveis são suaves, sem salto: cada caixa tem os três desenhos empilhados, e o de cima
  esmaece entre 20 e 28 px (bloco → fechada) e entre 88 e 104 px (fechada → aberta), acompanhando a câmera quadro
  a quadro. Os pontos não mudam. Durante uma reação, as caixas ficam no nível do momento do `=`.
- Painel direito e barra de status como na v1, com o valor formatado.

## 8. Equações — balança (M12)
- **Item novo de nível superior: equação.** Dois lados, esquerdo e direito, cada um uma célula, numa moldura de
  balança com `=` no meio. Só no módulo Álgebra (nos outros: "não disponível neste módulo").
- **Montar**: A, botão `⚖ =` (tecla `B`), B. A e B são operandos comuns (soltos ou compactos, diferentes). A balança
  nasce no lugar de A e já fica escolhida. A balança guarda os lados originais (para Conferir).
- **Mesma operação nos dois lados**, no ritmo da v1 (montar, depois `=`):
  1. escolher a balança, uma operação (`+ − × ÷`) e uma célula c;
  2. c sai da cena e uma cópia dela entra em cada lado, que vira uma mãe montada: `2x + 6 − 6 = 14 − 6`;
  3. `=` avalia os dois lados; as duas reações animam juntas (no passo a passo, avançam juntas). Esc antes do `=`
     desfaz: os lados voltam e c volta à cena.

  Cada lado avaliado é uma célula compacta com história: duplo clique num lado abre a história daquele lado.
  Clicar em qualquer parte da balança a escolhe; arrastar move a balança inteira; Delete apaga com os lados.
- **Regras** (Rust; erro com a cena inalterada):
  - só `+ − × ÷` → senão "na balança: só + − × ÷" (também para `xⁿ`, `x =` e oposto);
  - c pode ter caixas em `+ − ×`; `÷` segue a §4 (c só número, positivo);
  - `× 0` → "multiplicar por 0 apaga a equação";
  - `÷` que deixa resto ou não reparte igualmente em algum dos lados → "só divide quando cada parte se reparte
    igualmente";
  - os limites da §3 valem em cada lado;
  - uma balança não é operando de outra conta.
- **Veredito** (Rust; calculado com os dois lados avaliados, nunca durante a montagem):
  - resolvida: um lado é exatamente uma caixa `x` e o outro é só pontos (`x = 4` ou `4 = x`) → "x = 4", verde;
  - sem caixas dos dois lados e iguais → "toda x serve", verde; diferentes → "nenhum x serve", amarelo;
  - demais casos (inclusive grau ≥ 2): sem veredito.

  O status mostra o veredito da balança escolhida, ou da única balança quando ela é o único item da cena.
- **Conferir**: botão no status quando a balança escolhida (ou a única) está resolvida. Cria uma balança nova com
  cópias dos lados originais; cada lado com caixas vira `[x = n]` e é avaliado na hora, com a abertura das caixas
  animada. A balança nova nasce num lugar livre perto da original e termina com os dois lados iguais: veredito
  "x = 4 confere", verde. Um lado sem caixas entra como está.
- **Desenho**: os dois lados como células sem pílula própria; `=` grande entre eles; moldura sólida em volta e um
  triângulo de apoio embaixo do `=`; pílula da balança embaixo com os valores (`2x + 6 = 14`; montada:
  `2x + 6 − 6 = 14 − 6`). A balança não inclina: x é desconhecido, não há o que pesar.
- **Fio**: `SceneDto.equations: [{ id, left, right, x, y, label, topLevel, verdict, checkable }]`; os lados são
  células com `topLevel: false`. `assemble(eq, op, c)` monta os dois lados; `evaluate(eq)` devolve um roteiro por
  lado (`reactions: [{ mother, script }]`, que também é a forma de `evaluate` de uma célula comum);
  `assemble_equation(a, b)` e `check_equation(eq)` são comandos novos.

## 9. Caixa-mistério (M13)
- **Módulo próprio** ("Mistério" no seletor). A caixa mostra `?` no lugar de `x`, e os textos também (`? + 3 = 7`,
  `2 × ? + 6 = 14`, a operação `? =`).
  Na barra: números, `+ − × ÷ ± =`; sem `x`, `xⁿ`, `x =` nem `⚖ =`. O jogador não cria caixas: elas vêm do desafio.
- **O desafio é uma balança** (§8), gerada pelo Rust: as caixas fechadas de um lado e o resultado em pontos do outro.
  O segredo nunca é animado antes do acerto: se as caixas abrissem na conta, cada uma soltaria s pontos e entregaria
  a resposta.
- **O segredo**: s sorteado em 1..=9 a cada rodada, guardado só no Rust; nenhuma resposta ao front contém s antes do
  acerto, a não ser como resultado da conta do desafio. Sorteio com gerador próprio (sem dependência), semente do
  relógio no app e fixa nos testes.
- **Níveis** (o jogador escolhe 1–4 no painel direito; a = 1..=9, k = 2..=4):
  1. `[?] + a`;
  2. `k × [?]`;
  3. `k × [?] + a`;
  4. `[?] + [?] − a` (o resultado pode ser negativo: pontos vermelhos).

  "Novo desafio" (ou escolher um nível) limpa a cena e monta a rodada. Entrar no módulo com a cena vazia já começa
  uma rodada do nível 1.
- **Resolver**: operar dos dois lados como no §8 (`− 3` dá `? = 4`) ou chutar direto. Sem Conferir neste módulo.
- **Palpite** (campo no painel direito, Enter):
  - errou → a balança treme, status "não é 5" (amarelo) e a sequência zera; dá para tentar de novo;
  - acertou → os lados com caixas viram `[x = s]` ali mesmo e são avaliados com a abertura animada (§7); a balança
    termina igual dos dois lados; status "acertou! ? = 4" (verde). Vale também depois de operar a balança;
  - com um lado montado → "termine a conta da balança com = ou Esc"; sem rodada ou depois do acerto → "peça um
    desafio novo".
- **Pontuação**: acerto → +1 ponto e +1 na sequência; erro → sequência zera (os pontos ficam). Em memória.
- **Fio**: `SceneDto.game: { level, score, streak, active, solved, secret }` só no módulo (`secret` só depois do
  acerto); `new_challenge(level, x, y)` → cena; `guess(value)` → `{ scene, assembled, correct, reactions }`, onde `assembled`
  (só no acerto) é a cena com os lados montados em `[? = s]`: o front a mostra por um instante e a abertura parte dela.
- **Depois do M13**: segredo definido pelo professor (falta decidir o que é "campo protegido"); contas livres com
  caixas `?` fora do desafio (precisam de uma animação que não revele o conteúdo).

## 10. Frações (M14–M15)
### 10.1 M14 — peças, lupa, Juntar, soma e subtração
- **Peças**: o ponto continua valendo 1. Cada glóbulo guarda o próprio tamanho, `parts` (1 = ponto inteiro; d = peça
  de 1/d, d ≤ 12; desde o M17, até 24 nas contas: ESPEC-v3 §6), então uma célula pode misturar tamanhos (`3½` no M15). O valor da célula é a soma, em `Q`; o texto
  vem do Rust (`5/6`). Nos outros módulos `parts` é sempre 1.
- **Criar**: no módulo, o seletor "Peça" (inteiro, ½, ⅓ … 1/12) define o tamanho: com ⅓ escolhido, a tecla 2 cria
  ⅔ (duas peças de um terço). O rótulo mostra o que foi criado: `2/4` não vira `1/2`.
- **Lupa** (`refine(cell, parts)`): cada item da célula escolhida é repartido em peças do tamanho do seletor
  (½ em sextos → 3/6). Só quando o tamanho atual divide o novo; senão "meios não se repartem em terços". Itens já do
  tamanho ficam; nada a repartir → "a célula já está em sextos".
- **Juntar** (`coarsen(cell)`): cada grupo completo de peças iguais (mesmo tamanho e sinal) vira um ponto inteiro; o
  que não completa fica (7/6 → 1 ponto + 1 sexto). Sem grupo completo → "não há peças para formar um inteiro".
  Simplificar pelo MDC fica no M15.
- Lupa e Juntar valem para células soltas ou compactas de nível superior (não montadas). O valor e a história não
  mudam; o roteiro é da própria célula: `[[Refine]] [[Collapse]]` ou `[[Coarsen]] [[Collapse]]`.
- **Passos novos** (simulados como os da v1):
  - `Refine { globs, created: Vec<Vec<GlobId>>, parts }`: `globs[i]` some e nascem `created[i]`, peças de 1/parts com
    o sinal dele; `parts` é múltiplo do tamanho dele;
  - `Coarsen { groups: Vec<(Vec<GlobId>, GlobId)> }`: cada grupo (peças iguais, tantas quanto o tamanho) vira o ponto.
- **Soma e subtração**: o Rust calcula o MMC dos tamanhos dos dois lados; uma fase `Refine` por célula que precisar
  (antes da troca de sinal e da junção), depois a v1. Só peças do mesmo tamanho se aniquilam. MMC > 12 → "o
  denominador comum passa de 12". O resultado fica em peças do MMC (½ + ⅓ = 5/6 em sextos).
- **Multiplicação**: o segundo fator só com inteiros (as peças do primeiro são copiadas, como na v1). **Divisão**: só
  inteiros, como na v1. (O M15 troca as duas: §10.2.) **Oposto**: como na v1. Sem caixas, balança nem potência.
- **Limites** (erro com a cena inalterada): peça até 1/12 → "pedaço pequeno demais (máximo 1/12)"; no máximo 999
  itens por célula, contando os que a lupa e o MMC criam → "valor grande demais para visualizar".
- **Desenho**: a peça de 1/d é uma fatia de 360°/d; as peças do mesmo tamanho se arrumam em pizzas de d fatias (7/6 =
  uma pizza cheia e uma fatia), os pontos inteiros ao lado. No módulo, ponto e pizza têm o mesmo tamanho, maior que o
  ponto dos outros módulos. A lupa corta o item em fatias que se encaixam nas pizzas; o Juntar funde uma pizza cheia
  num ponto.

### 10.2 M15 — divisão sem resto, Simplificar, multiplicação por fração
- **Divisão sem resto** (só no módulo; Inteiros segue com resto): o divisor é um inteiro positivo, só de pontos
  inteiros → senão "por enquanto, divida por um número inteiro" (superado no M19: ESPEC-v4 §6.1) (0 e negativo: os erros de sempre). O dividendo pode
  ter peças e ser negativo. Roteiro com os passos que já existem: `MakeGroups` (b grupos), rodadas de inteiros; a
  sobra (< b) passa pela lupa em peças de 1/b e entra na fila desse tamanho; depois cada tamanho de peça, do maior
  para o menor, em rodadas, e a sobra de 1/p vira peças de 1/(p·b). Nada sobra; o grupo 0 é o resultado (`Collapse`),
  os outros e o divisor somem (`Consume`). `7 ÷ 2` = 3 pontos e meio. Peça menor que 1/12 → "o pedaço ficaria menor
  que 1/12"; mais de 999 itens → "valor grande demais para visualizar".
- **Simplificar** (`simplify(cell)`, botão na barra): em cada grupo de peças iguais (tamanho p, mesmo sinal, n
  peças), g = MDC(n, p); se g > 1, cada g peças viram uma peça de 1/(p/g) (6/8 → 3 quartos; 6/6 → 1 inteiro). Os
  inteiros ficam. Nada muda → "já está simplificada". O valor e a história não mudam, como na lupa.
- **`Coarsen` generalizado**: cada grupo de k peças iguais de 1/p, k divisor de p, vira uma peça de 1/(p/k)
  (o Juntar é o caso k = p). A animação encaixa as fatias na forma da fatia maior.
- **Multiplicação por fração**: cada item do segundo fator faz uma cópia do primeiro (§5.2); um gatilho de 1/p copia
  em peças p vezes menores (o item de 1/q vira peça de 1/(q·p)): `3 × ½` = 3 meios. O `Clone` passa a criar cópias
  do tamanho origem × gatilho (gatilho inteiro: como antes). Peça menor que 1/12 → "o pedaço ficaria menor que 1/12".
- **Texto**: o valor continua fração imprópria (`7 ÷ 2 = 7/2`); o desenho mostra 3 pontos e meio.
- **Depois do M15**: dividir por fração ("quantos meios cabem"), número misto no texto, frações com caixas (`½x`).

## 11. Comandos Tauri (novos)
- `set_module(module) -> SceneDto` (a cena do módulo);
- `create_var(x, y)`;
- `assemble(a, op, b)` aceita `Pow` e `Subst`;
- M12: `make_equation(a, b)`, `apply_both(eq, op, c)`;
- M13: `new_challenge(level)`, `guess(n)`;
- M14: `create_cell(value, x, y, parts?)`, `refine(cell, parts)` e `coarsen(cell)` (→ `{ scene, reactions }`, uma
  reação da própria célula); `GlobDto` ganha `parts`;
- M15: `simplify(cell)` (como `coarsen`).

DTO: `GlobDto` ganha `degree`; `CellDto.value` vira texto formatado pelo Rust (o front nunca calcula).
Violação de regra continua sendo status de erro com a cena inalterada.

## 12. Preparado para depois da v2 (NÃO implementar)
Mais variáveis e caixas mistas (`xy`); divisão por polinômio; fatoração guiada; equações de 2º grau; frações com
caixas além de `½x`; encadeamento com precedência; salvar e abrir cena. (Mãe montada como operando e desfazer
entraram no M16: ESPEC-v3.)
