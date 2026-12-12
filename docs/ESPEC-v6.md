# Especificação — Visiomat v6 (M27–M28 Lentes) — RASCUNHO

Delta sobre a v5. O que não está aqui continua valendo. Os itens marcados **A decidir** esperam resposta antes
de começar o M27.

## 1. O que muda
- Um sétimo botão de módulo, **Lentes**: um jogo de classificação. Cada número aparece como uma criatura; o aluno
  olha a criatura por lentes que rearrumam o corpo dela e a põe na gaveta certa ("par", "primo"…). Acertou, a
  criatura entra no **Álbum** com o que foi descoberto.
- Propriedades de números (par e ímpar, primo e composto, múltiplos, quadrados) ficam só aqui; a cena não muda.
- Não é uma conta: não há roteiro de reação. Há só o movimento curto da lente (os glóbulos se rearrumam) e o
  veredito certo ou errado.
- Regra de ouro: o Rust gera as criaturas, decide as arrumações de cada lente e confere a classificação; o front
  só desenha e move os glóbulos.

## 2. Criaturas
- **O corpo é o número.** A criatura de `n` é feita de `n` glóbulos (o ponto do estilo em uso: ponto,
  organela ou bolinha de gude), juntos num monte arredondado, com olhos por cima. Cor, olhos e jeito são
  livres; o corpo não.
- **A aparência nunca entrega a resposta.** Parada, toda criatura tem a mesma pose de monte, seja qual for `n`:
  nada de espinhos para primos ou forma de quadrado para quadrados. Só a lente mostra a propriedade.
- Visual, nomes e criaturas são nossos: a mecânica de colecionar é livre, mas nada imita jogos existentes.
- **A decidir — nomes:** (a) só o número ("o 12"), mais simples; (b) um nome inventado pelo Rust a partir do
  número, sempre o mesmo para o mesmo `n` (ex.: "Dozo"), que dá mais imersão e é fácil de testar.
- Os três estilos valem: no Microscópio a criatura é um organismo de organelas, nas Caixas um monte de
  bolinhas de gude.

## 3. Lentes
Cada lente é um pedido ao Rust: `lens(n, kind)` → a arrumação (posição de cada glóbulo numa grade, grupos e
sobras) e uma frase curta do que se vê, sem dizer a classificação.
- **M27:**
  - **Pares:** junta de dois em dois, em colunas; a sobra (se houver) fica sozinha, destacada. "Sobrou 1." ou
    "Não sobrou nenhum."
  - **Retângulos:** mostra uma por uma as arrumações em retângulo com pelo menos 2 linhas e 2 colunas (setas
    ◀ ▶ para trocar; 12 tem 2 × 6, 3 × 4, 4 × 3, 6 × 2). Se não houver nenhuma, mostra a única que cabe: a
    fila. "Só cabe em fila."
  - O **1**: um glóbulo sozinho não forma fila nem retângulo; as duas lentes mostram isso.
- **M28:**
  - **Fileiras de k** (k de 3 a 10, escolhido na lente): arruma em fileiras de k e mostra a sobra.
  - **Quadrado:** tenta o quadrado; se não fecha, mostra o maior quadrado e o que sobra (ou falta).
- Trocar de lente desfaz a anterior com o mesmo movimento ao contrário. A lente não muda nada no número.

## 4. Classificar
- Uma rodada tem um **eixo** e as gavetas dele, embaixo da tela; a criatura da vez fica no meio, com a barra de
  lentes ao lado. Arrastar a criatura até uma gaveta (ou clicar na gaveta) é a resposta.
- O Rust confere: `classify(n, axis, drawer)` → `{ ok, reason }`.
  - **Certo:** a criatura entra na gaveta e vai para o Álbum com a propriedade.
  - **Errado:** a criatura volta ao meio e a barra de status sugere a lente ("Olhe pela lente Pares."); a
    resposta nunca é dita. Uma segunda tentativa vale; o erro fica registrado na rodada.
- Fim da rodada: placar (acertos de primeira) e **Nova rodada**.
- **Eixos e níveis (A decidir a faixa):**
  1. Par × Ímpar (1 a 20).
  2. Primo × Composto × "Nem um nem outro" (só o 1) (1 a 30).
  3. Múltiplo de 3 × Não é; Múltiplo de 5 × Não é (M28).
  4. Quadrado × Não é (M28).
- **A decidir — rodada:** 8 criaturas por rodada, sorteadas pelo Rust com semente, sem repetir na rodada e
  garantindo as duas gavetas.

## 5. Álbum
- Uma página por número (1 a 100, os não vistos em silhueta), com a criatura e as propriedades já descobertas
  (só as que o aluno acertou).
- Lembrado entre sessões no localStorage (`visiomat.album`): números e propriedades, como o Rust as devolveu.
  Botão **Apagar álbum** com confirmação.

## 6. Onde fica
- Botão **Lentes** junto dos outros módulos. Na barra lateral: o nível, **Nova rodada** e **Álbum**. O painel
  direito e a velocidade somem, como no Por quê?.
- A trilha, a lupa e as ferramentas da cena não aparecem no modo.

## 7. Comandos novos
- `lens_round(level, seed)` → `{ axis, drawers, creatures: [n] }`.
- `lens(n, kind, k?)` → `{ slots: [{ x, y, group }], leftover: [índices], caption }`.
- `lens_classify(n, axis, drawer)` → `{ ok, reason }`.
- Testes: toda arrumação cobre exatamente os `n` glóbulos, sem posição repetida; as sobras batem com `n mod k`;
  os retângulos listados são todos os divisores de `n` com os dois lados ≥ 2; `classify` concorda com as
  propriedades calculadas em `Q`/inteiros, nunca em `f64`.

## 8. Nome
- **Lentes** serve bem: a lente é o que o aluno faz o tempo todo, e o nome já existe no app (a Lupa das
  frações é outra coisa e continua chamada Lupa). Alternativas, se preferir dar o nome ao lado do jogo:
  **Bichário**, **Zoológico dos números**. O álbum se chama **Álbum** em qualquer caso.
