use serde::Serialize;

use super::cell::{CellId, GlobId};
use super::poly::Degree;

/// Passos de uma fase rodam em paralelo; fases rodam em sequência (ESPEC §4.1).
pub type Phase = Vec<Step>;
pub type Script = Vec<Phase>;

/// Posições não entram no roteiro: o front calcula o layout.
/// Em JSON: `{"type": "merge", "globs": [..], "into": 3}`; pares e jogadas viram arrays `[id, id]`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Step {
    Wrap {
        mother: CellId,
        children: Vec<CellId>,
    },
    Flip {
        globs: Vec<GlobId>,
    },
    Merge {
        globs: Vec<GlobId>,
        into: CellId,
    },
    Annihilate {
        pairs: Vec<(GlobId, GlobId)>,
    },
    /// Uma cópia de `source` por glóbulo do multiplicador; `created[i]` copia `source[i]`.
    Clone {
        trigger: GlobId,
        source: Vec<GlobId>,
        created: Vec<GlobId>,
    },
    /// O glóbulo some (já foi usado).
    Consume {
        globs: Vec<GlobId>,
    },
    /// Um grupo por glóbulo do divisor; o grupo `i` é marcado por `markers[i]`.
    MakeGroups {
        markers: Vec<GlobId>,
    },
    /// Uma rodada da distribuição: (glóbulo, grupo).
    Deal {
        moves: Vec<(GlobId, u32)>,
    },
    /// Resto da divisão.
    SetAside {
        globs: Vec<GlobId>,
    },
    Collapse {
        mother: CellId,
        result: Vec<GlobId>,
    },
    /// Célula resto, formada pelos glóbulos separados.
    Spawn {
        cell: CellId,
    },
    /// Embrulha de novo: o grau dos itens sobe `by` (ESPEC-v2 §5.1).
    Pack {
        globs: Vec<GlobId>,
        by: Degree,
    },
    /// Cada caixa abre em itens de um grau abaixo: (caixa, itens criados). Os itens têm o
    /// sinal da caixa, trocado se `flip` (x negativo).
    Unpack {
        boxes: Vec<(GlobId, Vec<GlobId>)>,
        flip: bool,
    },
    /// Lupa (ESPEC-v2 §10): `globs[i]` some e nascem `created[i]`, peças de 1/`parts` com o sinal dele.
    Refine {
        globs: Vec<GlobId>,
        created: Vec<Vec<GlobId>>,
        parts: u8,
        /// Soma e subtração: o texto da célula repartida (`8/6`), para o rótulo `4/3 = 8/6`.
        #[serde(skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        /// A primeira lupa de uma soma: a legenda que explica o denominador comum.
        #[serde(skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
    },
    /// ÷ por fração (ESPEC-v4 §6): `ruler` são as peças do divisor (M, todas de 1/d); cada grupo
    /// `(peças, criados, parts)` é um pedaço do dividendo medido por ele: M peças viram um inteiro
    /// (`parts` 1); a sobra r < M vira r peças de 1/M (`parts` = M). Os criados vão para a mãe.
    Measure {
        into: CellId,
        ruler: Vec<GlobId>,
        groups: Vec<(Vec<GlobId>, Vec<GlobId>, u8)>,
    },
    /// Juntar e Simplificar: cada grupo de k peças iguais de 1/p (k divisor de p) vira uma peça de
    /// 1/(p/k); k = p dá o ponto inteiro.
    Coarsen {
        groups: Vec<(Vec<GlobId>, GlobId)>,
    },
}
