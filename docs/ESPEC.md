# Especificação — Visiomat v1

## 1. Conceito
- Número inteiro = célula (retângulo arredondado) com glóbulos: azul = +1, vermelho = −1. Célula vazia = 0.
- Glóbulo azul + vermelho que se tocam se anulam (par-zero).
- Operar duas células cria uma CÉLULA-MÃE que as contém; a "reação" acontece dentro dela; depois ela se compacta mostrando só o resultado. Célula dentro de célula = parênteses.
- Célula compacta pode ser ABERTA (duplo clique) para rever o que aconteceu dentro, recursivamente.

## 2. Modelo de dados (Rust)
```rust
pub struct Q { pub num: i64, pub den: u64 }          // v1: den == 1 sempre; preparado para frações
pub enum Op { Add, Sub, Mul, Div }
pub enum Expr { Lit(Q), Neg(Box<Expr>), Bin(Op, Box<Expr>, Box<Expr>) }
pub enum Sign { Pos, Neg }
pub struct Glob { pub id: GlobId, pub sign: Sign }    // vale 1/den da célula
pub enum CellState {
    Loose,                                            // solta na tela
    Assembled { op: Option<Op>, children: Vec<CellId> }, // montada, aguardando "=" (op None = oposto)
    Evaluated { history: History },                   // compacta; history permite abrir
}
pub struct History { pub op: Option<Op>, pub children: Vec<CellSnapshot>, pub script: Script }
pub struct Cell { pub id: CellId, pub value: Q, pub expr: Expr, pub globs: Vec<Glob>,
                  pub x: f64, pub y: f64, pub state: CellState, pub tag: Option<String> }
```
- `globs` de célula compacta está sempre simplificado: |value| glóbulos, todos do sinal de value.
- Limite: |value| ≤ 999; acima disso → erro "valor grande demais para visualizar".

## 3. Operações e regras
| Op | Regra | Erro |
|---|---|---|
| a + b | soma | — |
| a − b | soma com o oposto | — |
| −a | oposto | — |
| a × b | produto | — |
| a ÷ b | divisão euclidiana partitiva: a = b·q + r, 0 ≤ r < b | b = 0; a < 0 ou b < 0 ("v1: divisão só com naturais") |

Divisão com r > 0: a célula-mãe vira o QUOCIENTE (value = q) e o resto surge como NOVA célula solta ao lado, com `tag = "resto"`.

### Formatação de expressão
- Lit negativo: `−3`. Neg(Bin): `−(3 + 5)`.
- Bin: `esq op dir` com `+ − × ÷`; parênteses no operando esquerdo se precedência < pai, no direito se ≤ pai; Lit negativo como operando (esquerdo ou direito) sempre entre parênteses: `5 + (−3)`, `(−2) × (−3)`.
- Oposto sempre `−(…)`: `−(3)`, `−(−3)`, `−(3 + 5)`; como operando ganha parênteses externos: `5 + (−(3))`.
- Quociente e resto de divisão com r > 0 entram nas contas seguintes como literais (`3 + 1 = 4`); a divisão continua visível ao abrir a célula. A célula resto guarda a mesma história da divisão. Divisão exata (`6 ÷ 2`) continua como expressão.
- Rótulo da célula avaliada: `<expr> = <valor>`, só na raiz. Nunca encadear igualdades.
- Divisão com resto: quociente `7 ÷ 2 → 3`; célula resto `resto de 7 ÷ 2 = 1`; painel direito mostra também `7 = 2 × 3 + 1`.
- Testes obrigatórios: `1 + 7 = 8`; `(1 + 7) × 2 = 16`; `1 + 7 + 2 = 10`; `9 − (2 + 3) = 4`; `5 + (−3) = 2`; `−(3 + 5) = −8`.

## 4. Roteiros (o motor)
### 4.1 Formato
`Script = Vec<Phase>`; `Phase = Vec<Step>` (passos de uma fase rodam em paralelo; fases em sequência).
```rust
pub enum Step {
    Wrap { mother: CellId, children: Vec<CellId> },
    Flip { globs: Vec<GlobId> },
    Merge { globs: Vec<GlobId>, into: CellId },
    Annihilate { pairs: Vec<(GlobId, GlobId)> },
    Clone { trigger: GlobId, source: Vec<GlobId>, created: Vec<GlobId> }, // 1 cópia por glóbulo do multiplicador
    Consume { globs: Vec<GlobId> },                     // some (glóbulo já "usado")
    MakeGroups { markers: Vec<GlobId> },                // b grupos, um por glóbulo do divisor
    Deal { moves: Vec<(GlobId, u32 /*grupo*/)> },       // uma rodada
    SetAside { globs: Vec<GlobId> },                    // resto
    Collapse { mother: CellId, result: Vec<GlobId> },
    Spawn { cell: CellId },                             // célula resto
}
```
Posições NÃO entram no roteiro; o front calcula o layout.

### 4.2 Roteiro por operação
- **+**: Wrap → Merge(B em A) → Annihilate(pares opostos, se houver) → Collapse.
- **−**: Wrap → Flip(glóbulos de B) → mesma sequência da soma.
- **oposto**: Wrap(A) → Flip(todos) → Collapse.
- **×**: Wrap → para cada glóbulo de B, uma fase Clone(cópia de A) → Consume(glóbulos de A e de B) → se b < 0, Flip(todas as cópias) → Merge(cópias na mãe) → Collapse. a×0 ou 0×b: Consume(A e B) → Collapse vazio.
- **÷**: Wrap → MakeGroups(b) → uma fase Deal por rodada enquanto restarem ≥ b → SetAside(r) → Collapse(mãe = um grupo) com Consume(demais grupos e marcadores) → Spawn(resto) se r > 0.

### 4.3 Invariantes (cargo test)
- Implementar `simulate(initial_globs, &Script) -> multiset final` em Rust puro.
- Para cada operação, testar: o resultado simulado tem exatamente |valor| glóbulos do sinal correto; nenhum GlobId é usado após Consume/Annihilate; todo GlobId referenciado existe.
- Contrato com a animação: um glóbulo aparece em no máximo um passo por fase; ao fim, todo glóbulo vivo está no resultado (Collapse) ou na célula resto (Spawn); o resultado simulado é idêntico (ids e sinais) aos `globs` da célula avaliada.
- Teste por amostragem: todos os pares a, b em −9..=9 (÷ só onde válido).

## 5. Interação (mesma ordem da conta)
Máquina de estados de montagem no front (UI); cada transição que altera células chama o Rust.

| Estado | Ação | Resultado | Status |
|---|---|---|---|
| Ocioso | clique em célula | A escolhida | `3 _` |
| A escolhida | clique em + − × ÷ | aguarda B | `3 + _` |
| Aguarda B | clique em outra célula | `assemble(a, op, b)`: nasce a mãe tracejada com A e B dentro | verde: `3 + 5 — clique em =` |
| Ocioso | clique em ± | aguarda operando | `−_` |
| Aguarda operando | clique em célula | `assemble_neg(a)` | verde: `−(3) — clique em =` |
| Aguarda B | clique em ± | aguarda operando, lembrando A e a operação (± de novo: volta a Aguarda B) | `2 × (−_)` |
| Aguarda operando (vindo de Aguarda B) | clique em célula (não A) | `assemble_neg(b)`; o oposto montado entra como B: `assemble(a, op, −(b))`; o `=` anima os dois níveis (ESPEC-v3 §2) | verde: `2 × (−(3)) — clique em =` |
| Montada | `=` ou Enter | `evaluate(mãe)` → roteiro → animação → compacta | conforme a cena |
| qualquer pré-`=` | Esc / clique no fundo | `cancel_assembly`: desfaz a mãe, A e B voltam soltas | conforme a cena |

- Clique vs arrasto: movimento > 4 px = arrasto (move, `move_cell` no pointerup); caso contrário, clique.
- Só células de nível superior (soltas ou compactas) são operandos. Mãe montada não é operando na v1.
- Teclado: `0`–`9` cria célula no centro da vista e a usa como próximo operando se o estado pedir um (digitar `3 + 5 Enter` funciona); `+ - * /` operações; `Enter` igual; `Esc` cancela; `Delete` remove; `V`, `Z`. Grupos `(` `)` e `⌘Z`/`⇧⌘Z`: ESPEC-v3.
- Abrir: duplo clique em célula compacta → modo isolamento (resto da cena esmaece, câmera centraliza), mostra os filhos e REEXECUTA o roteiro; ao fim volta à vista aberta, de onde os filhos podem ser abertos (trilha no topo: `cena › 16 › 8`, com Reexecutar); Esc interrompe a reexecução e sai um nível; ao sair, a câmera volta onde estava.

## 6. Comandos Tauri
`create_cell(value: i64, x, y)`, `move_cell(id, x, y)`, `delete_cells(ids)`, `assemble(a, op, b)`, `assemble_neg(a)`, `cancel_assembly(mother)`, `evaluate(mother) -> { scene, script }`, `open_cell(path) -> { status, opened: { mother, children, script } }` (`path` = item de nível superior seguido dos filhos abertos, ex. `[16, 8]`; só leitura).
Todos retornam `SceneDto { cells, status }` (exceto onde indicado). Violação de regra → `status.level = Error` com mensagem, cena inalterada; nunca `Err` para regra de negócio.

Status: Error tem prioridade; senão Warning se houver ≥ 2 itens de nível superior soltos (mãe montada conta como um) — "N valores soltos: não formam uma única expressão"; senão Ok.

## 7. Interface
- Grid: toolbar esquerda estreita | canvas | painel direito ~260 px; barra de status embaixo em largura total. Dark UI, alto contraste.
- Toolbar: Selecionar (V), Zoom (Z; Alt = afastar) e Centralizar câmera, em ícones numa linha (com o nome na dica; desde o M16); Nova célula como teclado numérico 0–9 (cada tecla cria a célula, como as teclas `0`–`9`); `+ − × ÷`, `±`, `=`. Botões só habilitados quando válidos no estado atual.
- Câmera: pan arrastando o fundo (V) ou Espaço+arrastar; scroll = zoom suave no cursor; limites 0,25–4.
- Painel direito: uma linha por item de nível superior com o rótulo; clique centraliza a câmera nele. Recolhível
  (botão `›`/`‹` no canto; recolhido vira uma faixa de 32 px e o canvas ganha a largura); cada módulo lembra o seu
  estado entre sessões, e por padrão só o Mistério começa aberto (ESPEC-v2 §2).
- Célula: glóbulos em grade de ceil(√n) colunas; célula cresce com a grade; n > 100 → grade 10×10 esmaecida + badge numérico. Mãe montada: borda tracejada; avaliada: sólida. Rótulo em pílula abaixo; ajustar `resolution` do texto ao zoom. Célula resto: pílula "resto".
- Animação: GSAP timeline gerada do roteiro; fases de 0,3–0,6 s; easing orgânico (elástico/back) + leve tremor; com > 100 glóbulos, animar por blocos (cada agrupamento anda junto, sem tremor) e compactar direto na grade 10×10 esmaecida. Sequências longas de `Clone`/`Deal` tocam em no máximo 6 lotes em cascata (reação de até ~8 s; o roteiro não muda). Input bloqueado durante a animação; Esc pula para o resultado. Velocidade escolhida na barra de status, à direita (1×, 0,5×, 0,2×), guardada entre sessões; vale também para a reexecução de células abertas. Modo "Passo a passo" (botão na barra de status, guardado entre sessões): a reação para depois de cada fase tocada; Espaço, → ou o botão "Próximo passo" avança; desligar no meio segue até o fim.
- Mãe montada que cobre outra célula é empurrada para o lugar livre mais próximo (`move_cell`); células que mudam de lugar deslizam.
- Erro: tremida curta nas células envolvidas (também no duplo clique em célula sem história).

## 8. Preparado para o futuro (NÃO implementar)
Lente/lupa `Refine(d)` para frações e decimais (por isso `Q` e glóbulo = 1/den); encadeamento com precedência como aninhamento; potência; MDC; variáveis; mãe montada como operando. Reais/medidas: fora do projeto.
