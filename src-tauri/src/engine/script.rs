use serde::Serialize;

use super::cell::{CellId, GlobId};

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
}
