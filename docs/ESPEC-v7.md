# Especificação — Visiomat v7 (M24–M26 Oficina) — RASCUNHO

Delta sobre a v5. O que não está aqui continua valendo. As Lentes (ESPEC-v6) ficam para depois: viraram
M27–M28. Os itens marcados **A decidir** esperam resposta antes de começar o M24.

## 1. O que muda
- Um sexto botão de módulo, **Oficina**: listas de exercícios por tópico, um exercício por vez. Cada lista do
  professor (`listas/Matemática Básica/01 - Jogo de sinais.typ`, `02 - Monômios.typ`…) é um tópico, e as
  quatro partes de cada lista (Diagnóstico, Fixação, Atenção, Avaliação) são os níveis, de a) a z).
- Não há cena nem reação: a Oficina não usa o canvas. É interface em Svelte, com as cores do estilo em uso.
- **O aluno monta a resposta; o app nunca mostra a resposta pronta.** O Rust confere cada peça da resposta e
  diz qual peça está errada, não qual é a certa. Quem se enrolar sobe uma escada de ajuda (§4), que divide o
  exercício em perguntas menores, mas cada degrau também é respondido pelo aluno.
- Regra de ouro: o Rust lê as listas, calcula as respostas, confere e monta as ajudas; o front só mostra a
  expressão, as peças e os vereditos.

## 2. As listas
- As listas entram como estão, em Typst: o Rust lê os itens `+ $...$` de cada parte. Para o professor, criar
  um tópico novo de um tipo que já existe (outra lista de sinais, outra de monômios) é só pôr o arquivo na pasta
  `src-tauri/data/oficina/`.
- O leitor entende só o pedaço de Typst que as listas usam: números, letras, `dot`, `^`, `( )`, `-`, `+`,
  frações `a/b` (com ou sem `destaque( )`), `sqrt( )`, `root(k, )` e as condições depois da vírgula
  (`, com $n$ par`, `$n in NN$`, `$n in ZZ$`, `$x > 0$`). Um item que ele não entenda é recusado no teste, não
  no app.
- A frase de abertura da lista vale para todos os itens: "considere as variáveis positivas".
- A expressão aparece como no papel (frações empilhadas, raízes, expoentes): o Rust manda a árvore e o front
  desenha em MathML, que o WebView já sabe mostrar. Sem biblioteca nova.

## 3. Ferramentas de resposta
Cada tipo de tópico tem uma ferramenta, e a ferramenta é o próprio conceito: decidir o sinal é olhar só o
sinal; simplificar um monômio é tratar sinal, número e cada letra separados.

### 3.1 Jogo de sinais (M24)
- Três botões grandes: **+**, **−** e **0**, e um quarto, **não existe**, só para o `0⁰` (**A decidir**: aceitar
  "não existe" ou outra resposta para o `0⁰`).
- Errou: "Não é esse sinal." e o item fica marcado; pode tentar de novo ou abrir a ajuda.

### 3.2 Monômios (M25)
- O **montador**: um botão de sinal (+ ou −), uma casa para o número e uma casa de expoente para cada letra que
  aparece na expressão (todas, mesmo as que somem, para não entregar o cancelamento; expoente 0 vale). Mais dois
  botões: **dá 0** e **não junta** (para `2x + 3y` e `3x² + 5x`, que já estão simplificados).
- **Conferir** marca cada peça com ✓ ou ✗: "sinal ✓, número ✗, x ✓, y ✗". Não diz o número certo.
- Frações no número (`1/2`) e raízes que não fecham não aparecem nas listas atuais; ficam de fora até aparecer
  uma lista que precise.

## 4. Escada de ajuda
O botão **Ajuda** sobe um degrau por vez. Nenhum degrau mostra a resposta; cada um é uma pergunta menor.
1. **Onde olhar** (os dois tópicos): o Rust marca na expressão o trecho que decide a peça errada. No sinal,
   pisca o expoente quando o erro é de paridade, o `-` de fora em `-2²`, o `0` quando há um fator zero.
2. **Fator por fator** (sinais): a expressão se divide nos fatores do jeito que o Rust a lê (no `-2²`, o `-`
   fica separado do `2²`, que é a armadilha), e o aluno dá o sinal de cada fator. Depois conta: "Quantos
   negativos você marcou?" e decide o sinal final. Com `n`, a pergunta vira "o expoente é par ou ímpar?" e,
   quando depende de `n` (como `n² + n + 1`), "e se `n` for par? e se for ímpar?".
3. **Trilhos** (monômios): a expressão se abre em trilhos paralelos, e cada trilho é um exercício menor que o
   aluno responde:
   - o trilho do sinal, que é o Jogo de sinais;
   - o trilho dos números, só os coeficientes (`3 · (−2)`, `18 ÷ 3`, `√49`);
   - um trilho por letra, só os expoentes (`x³ · x² → x^?`, `(x²)³ → x^?`, `√x⁴ → x^?`).
   Ao lado fica o cartão das regras (multiplicar soma, dividir subtrai, potência multiplica, raiz divide), sem
   os números do exercício.
- Cada item guarda como foi resolvido: **de primeira**, **com ajuda** ou **pulado**.
- **A decidir — e se travar de vez?** (a) nunca mostrar a resposta; o aluno pula e volta depois; (b) depois de
  todos os degraus, um botão "ver resposta" que marca o item como **visto**.

## 5. Onde fica
- Barra lateral: **Tópico** (Jogo de sinais, Monômios), **Nível** (Diagnóstico, Fixação, Atenção, Avaliação) e
  uma grade de a) a z) com a cor de cada item (não feito, de primeira, com ajuda, pulado). O painel da direita, os
  controles de velocidade e o editor de expressão somem.
- Centro: a expressão grande, a ferramenta embaixo, **Conferir**, **Ajuda**, **◀ ▶** e a linha do veredito.
- O teclado responde: `+`, `-`, `0` no sinal; números e Tab no montador; Enter confere.
- O progresso fica no `localStorage` (`visiomat.oficina`), com **Apagar progresso** e confirmação.

## 6. Mais do mesmo jeito (M26)
- **Outro parecido:** em qualquer item, o Rust gera outro com a mesma forma e números novos (mesma semente,
  mesmo exercício), para quem errou treinar de novo sem decorar a resposta.
- **Abrir lista…:** escolher um `.typ` fora da pasta do app; os itens que o leitor não entender aparecem
  riscados, com o motivo.

## 7. Motor e comandos
- Módulo novo `engine/oficina/`, separado do motor das células (que só conhece `x`):
  - `typst.rs`: lê a lista e cada item para uma árvore (número, letra, produto, quociente, potência, raiz, soma,
    oposto, grupo), guardando onde cada pedaço está no texto, para a ajuda marcar.
  - `sign.rs`: o sinal de uma árvore (`+`, `−`, `0`, não existe), com as letras positivas e os expoentes com
    `n` decididos por paridade, caso a caso (`n` par, `n` ímpar).
  - `mono.rs`: `Monomial { coef: Q, exps: BTreeMap<char, Q> }`, simplificação, e "não junta" para somas de
    termos que não são semelhantes.
  - `help.rs`: os degraus de ajuda de cada item.
- Comandos: `oficina_topics()`, `oficina_item(topic, level, index)` → árvore e ferramenta,
  `oficina_check(item, answer)` → veredito por peça, `oficina_help(item, step)`,
  `oficina_similar(item, seed)` (M26).
- Testes:
  - todos os 208 itens das duas listas são lidos e têm resposta;
  - respostas conferidas à mão para as armadilhas: `-2²` é `−`, `(-2)²` é `+`, `0 · (-5)` é `0`,
    `(-1)^(n² + n + 1)` é `−` para todo `n`, `√(x²)` é `x`, `∛(−8a⁶b³)` é `−2a²b`, `0x⁵` dá 0, `2x + 3y` não junta;
  - cada degrau de ajuda tem uma resposta que o motor confere, e nenhum texto de ajuda contém a resposta final;
  - `oficina_similar` mantém a forma e muda os números; sem `f64`.

## 8. Nome
- Recomendo **Oficina**: o aluno monta a resposta com as próprias mãos. Alternativas: **Treino**, **Listas**.
- Nas listas, um item repetido (Jogo de sinais, Diagnóstico, s) e u) são ambos `(-a) dot b`) fica como está; o
  leitor não corrige as listas.
