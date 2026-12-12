# Especificação — Visiomat v7 (M24–M26 Oficina) — RASCUNHO

Delta sobre a v5. O que não está aqui continua valendo. As Lentes (ESPEC-v6) ficam para depois: viraram
M27–M28. Os itens marcados **A decidir** esperam resposta antes de começar o M24.

## 1. O que muda
- Um sexto botão de módulo, **Oficina**: as listas de exercícios do professor, por tópico, e a **solução passo a
  passo** de cada item, quando o aluno pedir.
- O aluno resolve no papel. O app não recebe nem confere a resposta dele: só mostra a lista e, a pedido, a
  solução, o mais detalhada possível.
- Cada lista (`01 - Jogo de sinais.typ`, `02 - Monômios.typ`…) é um tópico; as quatro partes (Diagnóstico,
  Fixação, Atenção, Avaliação) são os níveis, de a) a z).
- Não há cena nem reação: a Oficina não usa o canvas. É interface em Svelte, com as cores do estilo em uso.
- Regra de ouro: o Rust lê as listas, resolve cada item e escreve os passos; o front só desenha a expressão e
  mostra os passos.

## 2. As listas
- Entram como estão, em Typst: o Rust lê os itens `+ $...$` de cada parte e a frase de abertura ("considere as
  variáveis positivas"), que vale para todos os itens.
- O leitor entende só o pedaço de Typst que as listas usam: números, letras, `dot`, `^`, `( )`, `-`, `+`,
  frações `a/b` (com ou sem `destaque( )`), `sqrt( )`, `root(k, )` e as condições depois da vírgula
  (`, com $n$ par`, `$n in NN$`, `$n in ZZ$`, `$x > 0$`). Um item que ele não entenda é recusado no teste.
- A fração segue a regra do Typst (`a dot b/c` é `a · (b/c)`), para o app mostrar o que o papel mostra.
- A fonte das listas é a pasta do professor `Calculo-Matematica/listas/Listas - Visiomat/` (lista e gabarito de
  cada tópico, 01 a 10). O app não lê essa pasta: `npm run listas` copia os `.typ` dos tópicos prontos para
  `src-tauri/data/oficina/`, que entram no app com `include_str!` e no git. Assim o app instalado funciona em
  qualquer máquina, e a mudança numa lista só entra quando é copiada.
- Uma lista nova de um tópico que já existe é só um par de arquivos a mais (lista e gabarito).
- Os tópicos 03 a 10 (Produtos notáveis, Componentes, Expoentes negativos e fracionários, Módulo,
  Trigonometria essencial, Identidades trigonométricas, Exponencial e logaritmo, Funções compostas) ficam para
  marcos próprios, cada um com o seu jeito de resolver.
- A expressão aparece como no papel (frações empilhadas, raízes, expoentes): o Rust manda a árvore e o front
  desenha em MathML, que o WebView já sabe mostrar. Sem biblioteca nova.

## 3. A solução passo a passo
- **Ver solução** abre o primeiro passo; **Próximo passo** abre um por vez, para o aluno comparar com o caderno e
  parar onde o dele mudou; **Tudo** abre o resto. Cada passo tem a conta daquele passo e uma frase do porquê.
- Cada passo faz uma coisa só. O que estava na linha anterior e mudou fica marcado.
- **Por quê?** em um passo abre a regra usada, desenrolada no próprio exercício, quando os expoentes são
  pequenos (até 6): `x³ · x² = (x·x·x)·(x·x) = x⁵`; `(−2)³ = (−2)·(−2)·(−2)`.

### 3.1 Jogo de sinais
1. Os fatores, separados como a expressão é lida: em `-2²` o `−` fica fora do `2²`; em `(-2)²` fica dentro.
2. O sinal de cada fator: número ou letra positivos; `(−a)ⁿ` pela paridade de `n`; um fator `0` zera tudo.
3. Com `n`: a paridade do expoente, e, quando depende de `n` (`n² + n + 1`), caso a caso: `n` par, `n` ímpar.
4. A contagem dos fatores negativos e a conclusão: par dá `+`, ímpar dá `−`.

### 3.2 Monômios
1. Raízes e potências de cada fator, uma por passo: `(−3a²)² = (−3)² · (a²)² = 9a⁴`.
2. O sinal, como no Jogo de sinais.
3. Os números: `3 · (−4) = −12`, `18 ÷ (−6) = −3`, `√49 = 7`.
4. Uma letra por passo, com a regra: multiplicar soma os expoentes, dividir subtrai, potência multiplica, raiz
   divide.
5. Juntar sinal, número e letras.
- Somas: simplificar cada termo, ver se os termos são semelhantes (mesmas letras, mesmos expoentes), somar os
  números dos semelhantes. Se não houver o que juntar, o último passo diz: "Os termos não são semelhantes; a
  expressão já está simplificada."
- Resultado `0`: "Os termos se anulam." ou "Um fator é zero."

## 4. Onde fica
- Barra lateral: **Tópico**, **Nível** e a grade de a) a z). O painel da direita, os controles de velocidade e o
  editor de expressão somem.
- Centro: o item grande, **◀ ▶**, **Ver solução** e os passos embaixo. Trocar de item fecha a solução.

## 5. Marcos
- **M24:** leitor de Typst, Oficina com o Jogo de sinais e a solução passo a passo.
- **M25:** Monômios.
- **M26:** **Abrir lista…** (um `.typ` de fora; os itens que o leitor não entender aparecem riscados, com o
  motivo) e **Outro parecido** (o Rust gera um item com a mesma forma e números novos, com solução).

## 6. As listas atuais
- O gabarito do professor (`01 - Gabarito.typ`, `02 - gabarito.typ`) é a resposta oficial; o motor tem que
  chegar a ele, item por item.
- Avaliação s) do Jogo de sinais depende de `n` de propósito: a solução mostra os dois casos.
- O que foi mudado nas listas do Visiomat (as de `Matemática Básica/` ficam como estavam):
  - Jogo de sinais: `0⁰` saiu (Atenção h vira `-(-3)^2`); Diagnóstico q) e r) passam a dar `+`, e u) deixa de
    repetir s); o Diagnóstico tinha 19 `−` em 26 e agora tem 16.
  - Monômios: oito frações escritas como `12x^3/(3x)` ou `a dot b^3/(...)`, que punham só a última letra em cima,
    viraram `(12x^3)/(3x)`; Atenção r) deixa de repetir a Fixação r) e vira `-(-2x)^2`.
- Monômios, Atenção: k), l), m), n), q), v), w) e x) continuam itens comuns, sem armadilha.

## 7. Motor e comandos
- Módulo novo `engine/oficina/`, separado do motor das células (que só conhece `x`):
  - `typst.rs`: lê a lista e cada item para uma árvore (número, letra, produto, quociente, potência, raiz, soma,
    oposto, grupo) e as condições.
  - `sign.rs`: o sinal (`+`, `−`, `0`, depende de `n`), com as letras positivas e os expoentes com `n` decididos
    por paridade, caso a caso.
  - `mono.rs`: `Monomial { coef: Q, exps: BTreeMap<char, Q> }`, simplificação e somas que não juntam.
  - `steps.rs`: os passos de cada solução (conta, frase, o que mudou, o porquê desenrolado).
- Comandos: `oficina_topics()`, `oficina_item(topic, level, index)` → árvore,
  `oficina_solution(topic, level, index)` → passos; M26: `oficina_open(path)`, `oficina_similar(..., seed)`.
- Testes:
  - os 208 itens são lidos e chegam às respostas do gabarito do professor, lido pelo mesmo leitor;
  - cada passo é uma igualdade verdadeira: o motor recalcula o valor antes e depois de cada passo (com valores
    de teste para as letras) e eles batem;
  - sem `f64`.

## 8. Nome
- Recomendo **Oficina**. Alternativas: **Treino**, **Listas**.
