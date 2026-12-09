//! Regras das operações (ESPEC §3) e geração de roteiros (ESPEC §4.2).

use super::cell::{Cell, CellId, Glob, GlobId, Sign};
use super::expr::Op;
use super::q::Q;
use super::script::{Script, Step};

pub const MAX_ABS_VALUE: u64 = 999;
pub const ERR_TOO_BIG: &str = "valor grande demais para visualizar";
pub const ERR_DIV_ZERO: &str = "não existe divisão por zero";
pub const ERR_DIV_NATURAL: &str = "v1: divisão só com naturais";

/// Resultado de uma operação; `remainder` só existe quando a divisão deixa resto > 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub value: Q,
    pub remainder: Option<Q>,
}

pub fn check_limit(v: Q) -> Result<Q, String> {
    if v.num.unsigned_abs() > MAX_ABS_VALUE {
        Err(ERR_TOO_BIG.into())
    } else {
        Ok(v)
    }
}

pub fn compute(op: Op, a: Q, b: Q) -> Result<Outcome, String> {
    let value = match op {
        Op::Add => a.checked_add(b),
        Op::Sub => a.checked_sub(b),
        Op::Mul => a.checked_mul(b),
        Op::Div => {
            if b == Q::ZERO {
                return Err(ERR_DIV_ZERO.into());
            }
            if a.is_negative() || b.is_negative() || !a.is_integer() || !b.is_integer() {
                return Err(ERR_DIV_NATURAL.into());
            }
            let (q, r) = a.div_euclid_int(b);
            return Ok(Outcome {
                value: q,
                remainder: (r != Q::ZERO).then_some(r),
            });
        }
    };
    let value = check_limit(value.ok_or(ERR_TOO_BIG)?)?;
    Ok(Outcome {
        value,
        remainder: None,
    })
}

pub fn new_glob_id(counter: &mut u64) -> GlobId {
    *counter += 1;
    GlobId(*counter)
}

/// Roteiro de uma avaliação, glóbulos finais da mãe e glóbulos da célula resto.
pub struct Built {
    pub script: Script,
    pub result: Vec<Glob>,
    pub remainder: Vec<Glob>,
}

fn ids(globs: &[Glob]) -> Vec<GlobId> {
    globs.iter().map(|g| g.id).collect()
}

fn flip_all(globs: &mut [Glob]) {
    for g in globs {
        g.sign = g.sign.flipped();
    }
}

/// `+` e `−` (soma com o oposto).
pub fn script_add(mother: CellId, a: &Cell, b: &Cell, subtract: bool) -> Built {
    let mut script = vec![vec![Step::Wrap {
        mother,
        children: vec![a.id, b.id],
    }]];
    let mut moved = b.globs.clone();
    if subtract && !moved.is_empty() {
        script.push(vec![Step::Flip { globs: ids(&moved) }]);
        flip_all(&mut moved);
    }
    if !moved.is_empty() {
        script.push(vec![Step::Merge {
            globs: ids(&moved),
            into: a.id,
        }]);
    }
    let (pos, neg): (Vec<Glob>, Vec<Glob>) = a
        .globs
        .iter()
        .copied()
        .chain(moved)
        .partition(|g| g.sign == Sign::Pos);
    let n = pos.len().min(neg.len());
    if n > 0 {
        let pairs = pos.iter().zip(&neg).map(|(p, q)| (p.id, q.id)).collect();
        script.push(vec![Step::Annihilate { pairs }]);
    }
    let result: Vec<Glob> = pos[n..].iter().chain(&neg[n..]).copied().collect();
    script.push(vec![Step::Collapse {
        mother,
        result: ids(&result),
    }]);
    Built {
        script,
        result,
        remainder: vec![],
    }
}

/// Oposto.
pub fn script_neg(mother: CellId, a: &Cell) -> Built {
    let mut script = vec![vec![Step::Wrap {
        mother,
        children: vec![a.id],
    }]];
    let mut result = a.globs.clone();
    if !result.is_empty() {
        script.push(vec![Step::Flip {
            globs: ids(&result),
        }]);
        flip_all(&mut result);
    }
    script.push(vec![Step::Collapse {
        mother,
        result: ids(&result),
    }]);
    Built {
        script,
        result,
        remainder: vec![],
    }
}

pub fn script_mul(mother: CellId, a: &Cell, b: &Cell, next_glob: &mut u64) -> Built {
    let mut script = vec![vec![Step::Wrap {
        mother,
        children: vec![a.id, b.id],
    }]];
    let mut copies = Vec::new();
    if !a.globs.is_empty() {
        for trigger in &b.globs {
            let created: Vec<Glob> = a
                .globs
                .iter()
                .map(|g| Glob {
                    id: new_glob_id(next_glob),
                    sign: g.sign,
                })
                .collect();
            script.push(vec![Step::Clone {
                trigger: trigger.id,
                source: ids(&a.globs),
                created: ids(&created),
            }]);
            copies.extend(created);
        }
    }
    let used: Vec<GlobId> = a.globs.iter().chain(&b.globs).map(|g| g.id).collect();
    if !used.is_empty() {
        script.push(vec![Step::Consume { globs: used }]);
    }
    if !copies.is_empty() {
        if b.value.is_negative() {
            script.push(vec![Step::Flip {
                globs: ids(&copies),
            }]);
            flip_all(&mut copies);
        }
        script.push(vec![Step::Merge {
            globs: ids(&copies),
            into: mother,
        }]);
    }
    script.push(vec![Step::Collapse {
        mother,
        result: ids(&copies),
    }]);
    Built {
        script,
        result: copies,
        remainder: vec![],
    }
}

/// Divisão partitiva; `compute` já garantiu a ≥ 0 e b > 0. `rest` é a célula resto, se r > 0.
pub fn script_div(mother: CellId, a: &Cell, b: &Cell, rest: Option<CellId>) -> Built {
    let k = b.globs.len();
    let mut script = vec![
        vec![Step::Wrap {
            mother,
            children: vec![a.id, b.id],
        }],
        vec![Step::MakeGroups {
            markers: ids(&b.globs),
        }],
    ];
    let mut groups: Vec<Vec<Glob>> = vec![Vec::new(); k];
    let mut rounds = a.globs.chunks_exact(k);
    for round in rounds.by_ref() {
        let moves = round
            .iter()
            .enumerate()
            .map(|(i, g)| (g.id, i as u32))
            .collect();
        script.push(vec![Step::Deal { moves }]);
        for (group, g) in groups.iter_mut().zip(round) {
            group.push(*g);
        }
    }
    let aside = rounds.remainder().to_vec();
    if !aside.is_empty() {
        script.push(vec![Step::SetAside { globs: ids(&aside) }]);
    }
    let result = groups[0].clone();
    let consumed = groups[1..]
        .iter()
        .flatten()
        .chain(&b.globs)
        .map(|g| g.id)
        .collect();
    script.push(vec![
        Step::Collapse {
            mother,
            result: ids(&result),
        },
        Step::Consume { globs: consumed },
    ]);
    if let Some(cell) = rest {
        script.push(vec![Step::Spawn { cell }]);
    }
    Built {
        script,
        result,
        remainder: aside,
    }
}
