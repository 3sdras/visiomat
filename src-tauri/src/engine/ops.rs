//! Regras das operações (ESPEC §3, ESPEC-v2 §4) e geração de roteiros (ESPEC §4.2, ESPEC-v2 §5).

use std::collections::BTreeMap;

use super::cell::{Cell, CellId, Glob, GlobId, Sign};
use super::expr::Op;
use super::poly::{Degree, Poly};
use super::q::Q;
use super::script::{Script, Step};

pub const MAX_ABS_VALUE: u64 = 999;
/// Itens vivos em qualquer momento de um roteiro que cria itens (×, aⁿ, x = n).
pub const MAX_ITEMS: u64 = 999;
pub const MAX_DEGREE: Degree = 9;
pub const MAX_BOXES: u64 = 99;
/// Menor peça: 1/24 (ESPEC-v3 §6; o seletor cria até 1/12, as contas chegam a 1/24).
pub const MAX_PARTS: u8 = 24;

pub const ERR_TOO_BIG: &str = "valor grande demais para visualizar";
pub const ERR_DIV_ZERO: &str = "não existe divisão por zero";
pub const ERR_DIV_NATURAL: &str = "v1: divisão só com naturais";
pub const ERR_DEGREE: &str = "grau grande demais (máximo 9)";
pub const ERR_BOXES: &str = "caixas demais para visualizar";
pub const ERR_MODULE: &str = "não disponível neste módulo";
pub const ERR_DIV_BY_NUMBER: &str = "v2: só divide por número";
pub const ERR_DIV_POSITIVE: &str = "v2: divisor tem que ser positivo";
pub const ERR_DIV_UNEVEN: &str = "só divide quando cada parte se reparte igualmente";
pub const ERR_DIV_REMAINDER: &str = "divisão com resto só com naturais";
pub const ERR_EXP_RANGE: &str = "v2: expoente de 1 a 9";
pub const ERR_EXP_NUMBER: &str = "o expoente tem que ser um número";
pub const ERR_SUBST_NUMBER: &str = "x só pode valer um número";
pub const ERR_NO_BOX: &str = "não há caixa para abrir";
pub const ERR_TOO_SMALL: &str = "o pedaço ficaria menor que 1/24";

/// Módulo da cena (ESPEC-v2 §2): decide quais operações valem.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Module {
    #[default]
    Integers,
    Algebra,
    Mystery,
    Fractions,
}

impl Module {
    /// Caixas, potência e `x = n`.
    pub fn has_boxes(self) -> bool {
        matches!(self, Module::Algebra | Module::Mystery)
    }
}

/// Resultado de uma operação; `remainder` só existe quando a divisão deixa resto > 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub value: Poly,
    pub remainder: Option<Q>,
}

pub fn check_limit(v: Q) -> Result<Q, String> {
    if v.num.unsigned_abs() > MAX_ABS_VALUE {
        Err(ERR_TOO_BIG.into())
    } else {
        Ok(v)
    }
}

/// Limites de uma célula simplificada (ESPEC-v2 §3).
pub fn check_poly(p: Poly) -> Result<Poly, String> {
    if p.degree() > MAX_DEGREE {
        return Err(ERR_DEGREE.into());
    }
    for (d, q) in p.terms() {
        if d > 0 && q.num.unsigned_abs() > MAX_BOXES {
            return Err(ERR_BOXES.into());
        }
    }
    check_limit(p.coef(0))?;
    Ok(p)
}

fn check_items(n: u64) -> Result<(), String> {
    if n > MAX_ITEMS {
        Err(ERR_TOO_BIG.into())
    } else {
        Ok(())
    }
}

pub fn compute(module: Module, op: Op, a: &Poly, b: &Poly) -> Result<Outcome, String> {
    let value = match op {
        Op::Add => a.checked_add(b),
        Op::Sub => a.checked_add(&b.neg()),
        Op::Mul => {
            // Uma cópia de A por item de B, antes de qualquer aniquilação.
            check_items(a.items().saturating_mul(b.items()))?;
            a.checked_mul(b)
        }
        Op::Div => return divide(module, a, b),
        // Inteiros também têm potência, pelos botões ² e ³ (ESPEC-v3 §3).
        Op::Pow if module != Module::Fractions => return power(a, b),
        Op::Subst if module.has_boxes() => return substitute(a, b),
        Op::Pow | Op::Subst => return Err(ERR_MODULE.into()),
    };
    Ok(Outcome {
        value: check_poly(value.ok_or(ERR_TOO_BIG)?)?,
        remainder: None,
    })
}

fn divide(module: Module, a: &Poly, b: &Poly) -> Result<Outcome, String> {
    if module == Module::Fractions {
        // ESPEC-v2 §10.2 e ESPEC-v4 §6: sem resto; divisor positivo, inteiro ou fração.
        let k = b.coef(0);
        if k == Q::ZERO {
            return Err(ERR_DIV_ZERO.into());
        }
        if k.is_negative() {
            return Err(ERR_DIV_POSITIVE.into());
        }
        let inverse = Q {
            num: i64::try_from(k.den).map_err(|_| ERR_TOO_BIG)?,
            den: k.num.unsigned_abs(),
        };
        let value = a.coef(0).checked_mul(inverse).ok_or(ERR_TOO_BIG)?;
        return Ok(Outcome {
            value: value.into(),
            remainder: None,
        });
    }
    if !module.has_boxes() {
        // v1: só naturais, com resto.
        let (av, bv) = (a.coef(0), b.coef(0));
        if bv == Q::ZERO {
            return Err(ERR_DIV_ZERO.into());
        }
        if av.is_negative() || bv.is_negative() || !av.is_integer() || !bv.is_integer() {
            return Err(ERR_DIV_NATURAL.into());
        }
        return Ok(euclid(av, bv));
    }
    let k = b.as_constant().ok_or(ERR_DIV_BY_NUMBER)?;
    if k == Q::ZERO {
        return Err(ERR_DIV_ZERO.into());
    }
    if k.is_negative() {
        return Err(ERR_DIV_POSITIVE.into());
    }
    match a.as_constant() {
        Some(av) if !av.is_negative() => Ok(euclid(av, k)),
        Some(_) => Ok(Outcome {
            value: a.div_exact(k.num).ok_or(ERR_DIV_REMAINDER)?,
            remainder: None,
        }),
        None => Ok(Outcome {
            value: a.div_exact(k.num).ok_or(ERR_DIV_UNEVEN)?,
            remainder: None,
        }),
    }
}

fn euclid(a: Q, b: Q) -> Outcome {
    let (q, r) = a.div_euclid_int(b);
    Outcome {
        value: q.into(),
        remainder: (r != Q::ZERO).then_some(r),
    }
}

/// aⁿ: n − 1 cópias de A e n − 1 multiplicações; os limites valem em cada uma.
fn power(a: &Poly, b: &Poly) -> Result<Outcome, String> {
    let n = b.as_constant().ok_or(ERR_EXP_NUMBER)?;
    if !n.is_integer() || !(1..=9).contains(&n.num) {
        return Err(ERR_EXP_RANGE.into());
    }
    check_items(a.items() * n.num.unsigned_abs())?;
    let mut acc = a.clone();
    for _ in 1..n.num {
        check_items(acc.items().saturating_mul(a.items()))?;
        acc = check_poly(acc.checked_mul(a).ok_or(ERR_TOO_BIG)?)?;
    }
    Ok(Outcome {
        value: acc,
        remainder: None,
    })
}

/// a [x = n]: as caixas abrem grau a grau; os itens vivos não passam de 999 em nenhuma abertura.
fn substitute(a: &Poly, b: &Poly) -> Result<Outcome, String> {
    let n = b.as_constant().ok_or(ERR_SUBST_NUMBER)?;
    if !a.has_boxes() {
        return Err(ERR_NO_BOX.into());
    }
    let mut net: BTreeMap<Degree, i64> = a.terms().map(|(d, q)| (d, q.num)).collect();
    for d in (1..=a.degree()).rev() {
        let boxes = net.remove(&d).unwrap_or(0);
        let created = boxes.unsigned_abs().saturating_mul(n.num.unsigned_abs());
        let others: u64 = net.values().map(|c| c.unsigned_abs()).sum();
        check_items(others.saturating_add(created))?;
        *net.entry(d - 1).or_default() += boxes * n.num;
    }
    let value = a.eval(n).ok_or(ERR_TOO_BIG)?;
    Ok(Outcome {
        value: check_poly(value.into())?,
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

/// Pares azul/vermelho do mesmo grau e tamanho e os itens que sobram, na ordem de chegada.
fn annihilation(items: &[Glob]) -> (Vec<(GlobId, GlobId)>, Vec<Glob>) {
    let mut by_degree: BTreeMap<(Degree, u8), (Vec<Glob>, Vec<Glob>)> = BTreeMap::new();
    for g in items {
        let (pos, neg) = by_degree.entry((g.degree, g.parts)).or_default();
        (if g.sign == Sign::Pos { pos } else { neg }).push(*g);
    }
    let mut pairs = Vec::new();
    let mut rest = Vec::new();
    for (pos, neg) in by_degree.values() {
        let n = pos.len().min(neg.len());
        pairs.extend(pos.iter().zip(neg).map(|(p, q)| (p.id, q.id)));
        rest.extend(pos[n..].iter().chain(&neg[n..]));
    }
    (pairs, rest)
}

/// Fase de aniquilação, se houver pares; devolve os que sobram.
fn annihilate(script: &mut Script, items: &[Glob]) -> Vec<Glob> {
    let (pairs, rest) = annihilation(items);
    if !pairs.is_empty() {
        script.push(vec![Step::Annihilate { pairs }]);
    }
    rest
}

/// MMC dos tamanhos das peças (1 se só há itens inteiros).
pub fn common_parts<'a>(globs: impl IntoIterator<Item = &'a Glob>) -> u64 {
    globs.into_iter().fold(1, |l, g| {
        let p = u64::from(g.parts);
        let (mut a, mut b) = (l, p);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        l / a * p
    })
}

/// Lupa: uma fase `Refine` que reparte em peças de 1/`parts` os itens de outro tamanho
/// (`parts` é múltiplo de todos). Devolve os itens na ordem, com as peças no lugar de cada um.
pub fn refine(script: &mut Script, globs: &[Glob], parts: u8, next_glob: &mut u64) -> Vec<Glob> {
    let (mut refined, mut created, mut out) = (Vec::new(), Vec::new(), Vec::new());
    for g in globs {
        if g.parts == parts {
            out.push(*g);
            continue;
        }
        let pieces: Vec<Glob> = (0..parts / g.parts)
            .map(|_| Glob {
                id: new_glob_id(next_glob),
                parts,
                ..*g
            })
            .collect();
        refined.push(g.id);
        created.push(ids(&pieces));
        out.extend(pieces);
    }
    if !refined.is_empty() {
        script.push(vec![Step::Refine {
            globs: refined,
            created,
            parts,
            label: None,
            caption: None,
        }]);
    }
    out
}

/// `+` e `−` (soma com o oposto). Com peças, as duas células são antes repartidas no MMC dos
/// tamanhos, uma fase por célula (ESPEC-v2 §10); `assemble` garantiu MMC ≤ 24. Cada fase leva o
/// texto da célula repartida (`4/3` em sextos: `8/6`, ESPEC-v3 §6).
pub fn script_add(mother: CellId, a: &Cell, b: &Cell, subtract: bool, next_glob: &mut u64) -> Built {
    let mut script = vec![vec![Step::Wrap {
        mother,
        children: vec![a.id, b.id],
    }]];
    let parts = common_parts(a.globs.iter().chain(&b.globs)) as u8;
    let a_items = refine(&mut script, &a.globs, parts, next_glob);
    label_refine(&mut script, &a_items, parts);
    let mut moved = refine(&mut script, &b.globs, parts, next_glob);
    label_refine(&mut script, &moved, parts);
    caption_refine(&mut script, a, b, parts);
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
    let all: Vec<Glob> = a_items.into_iter().chain(moved).collect();
    let result = annihilate(&mut script, &all);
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

/// Nome das peças de 1/`parts`, no plural.
/// O resultado no módulo Frações como o desenho mostra (ESPEC-v3 §6, ESPEC-v4 §6): `n/p` sem
/// simplificar quando é só de peças de 1/p (senão, o valor), e o número misto quando passa de um
/// inteiro: `15/12 = 1 e 3/12`. None: nada a acrescentar ao valor.
pub fn shown_text(globs: &[Glob], value: &Poly) -> Option<String> {
    let parts = globs.first().map_or(1, |g| g.parts);
    let uniform = parts > 1 && globs.iter().all(|g| g.parts == parts && g.degree == 0);
    let (n, d) = if uniform {
        let n: i64 = globs.iter().map(|g| if g.sign == Sign::Neg { -1 } else { 1 }).sum();
        (n, u64::from(parts))
    } else {
        let q = value.as_constant()?;
        (q.num, q.den)
    };
    let minus = if n < 0 { "−" } else { "" };
    let text = format!("{minus}{}/{d}", n.unsigned_abs());
    match mixed(n, d) {
        Some(m) => Some(format!("{text} = {m}")),
        None if uniform => Some(text),
        None => None,
    }
}

/// Número misto de `n/d` quando passa de um inteiro e não é inteiro: `3 e 1/2`, `−1 e 3/12`.
pub fn mixed(n: i64, d: u64) -> Option<String> {
    let a = n.unsigned_abs();
    if d < 2 || a <= d || a.is_multiple_of(d) {
        return None;
    }
    let minus = if n < 0 { "−" } else { "" };
    Some(format!("{minus}{} e {}/{d}", a / d, a % d))
}

pub fn piece_name(parts: u8) -> String {
    match parts {
        1 => "inteiros".into(),
        2 => "meios".into(),
        3 => "terços".into(),
        4 => "quartos".into(),
        5 => "quintos".into(),
        6 => "sextos".into(),
        7 => "sétimos".into(),
        8 => "oitavos".into(),
        9 => "nonos".into(),
        10 => "décimos".into(),
        p => format!("{p} avos"),
    }
}

/// Texto da célula recém-repartida, todas as peças de 1/`parts`: `8/6`, `−3/6`. Só se a última
/// fase for a lupa dela.
fn label_refine(script: &mut Script, items: &[Glob], parts: u8) {
    if let Some([Step::Refine { label, .. }]) = script.last_mut().map(Vec::as_mut_slice)
        && label.is_none()
    {
        let n = items.iter().map(|g| if g.sign == Sign::Neg { -1i64 } else { 1 }).sum::<i64>();
        let sign = if n < 0 { "−" } else { "" };
        *label = Some(format!("{sign}{}/{parts}", n.abs()));
    }
}

/// Legenda da primeira lupa de uma soma (ESPEC-v3 §6): `terços e meios não se juntam: tudo vira
/// sextos`. Os tamanhos na ordem em que aparecem, A antes de B.
fn caption_refine(script: &mut Script, a: &Cell, b: &Cell, parts: u8) {
    let mut sizes: Vec<u8> = Vec::new();
    for g in a.globs.iter().chain(&b.globs) {
        if !sizes.contains(&g.parts) {
            sizes.push(g.parts);
        }
    }
    let first = script.iter_mut().flatten().find_map(|st| match st {
        Step::Refine { caption, .. } => Some(caption),
        _ => None,
    });
    let (Some(caption), Some((last, rest))) = (first, sizes.split_last()) else {
        return;
    };
    let names: Vec<String> = rest.iter().map(|&p| piece_name(p)).collect();
    let list = if names.is_empty() {
        piece_name(*last)
    } else {
        format!("{} e {}", names.join(", "), piece_name(*last))
    };
    *caption = Some(format!("{list} não se juntam: tudo vira {}", piece_name(parts)));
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

/// Distributiva dentro da mãe (ESPEC-v2 §5.2): cada item de `by` copia todos os itens de
/// `items`; as cópias de itens negativos viram, as de caixas ganham embrulho; depois juntam
/// na mãe e os opostos do mesmo grau se anulam. Devolve os itens que sobram.
fn distribute(
    script: &mut Script,
    mother: CellId,
    items: &[Glob],
    by: &[Glob],
    next_glob: &mut u64,
) -> Vec<Glob> {
    let mut copies: Vec<(Glob, Vec<Glob>)> = Vec::new();
    if !items.is_empty() {
        for trigger in by {
            // Gatilho de 1/p: cópias p vezes menores (ESPEC-v2 §10.2); `assemble` garantiu ≤ 1/24.
            let created: Vec<Glob> = items
                .iter()
                .map(|g| Glob {
                    id: new_glob_id(next_glob),
                    parts: g.parts * trigger.parts,
                    ..*g
                })
                .collect();
            script.push(vec![Step::Clone {
                trigger: trigger.id,
                source: ids(items),
                created: ids(&created),
            }]);
            copies.push((*trigger, created));
        }
    }
    let used: Vec<GlobId> = items.iter().chain(by).map(|g| g.id).collect();
    if !used.is_empty() {
        script.push(vec![Step::Consume { globs: used }]);
    }
    if copies.is_empty() {
        return vec![];
    }
    let flipped: Vec<GlobId> = copies
        .iter_mut()
        .filter(|(t, _)| t.sign == Sign::Neg)
        .flat_map(|(_, created)| {
            flip_all(created);
            ids(created)
        })
        .collect();
    if !flipped.is_empty() {
        script.push(vec![Step::Flip { globs: flipped }]);
    }
    let mut packs: BTreeMap<Degree, Vec<GlobId>> = BTreeMap::new();
    for (t, created) in copies.iter_mut().filter(|(t, _)| t.degree > 0) {
        for g in created.iter_mut() {
            g.degree += t.degree;
        }
        packs.entry(t.degree).or_default().extend(ids(created));
    }
    if !packs.is_empty() {
        script.push(
            packs
                .into_iter()
                .map(|(by, globs)| Step::Pack { globs, by })
                .collect(),
        );
    }
    let all: Vec<Glob> = copies.into_iter().flat_map(|(_, c)| c).collect();
    script.push(vec![Step::Merge {
        globs: ids(&all),
        into: mother,
    }]);
    annihilate(script, &all)
}

pub fn script_mul(mother: CellId, a: &Cell, b: &Cell, next_glob: &mut u64) -> Built {
    let mut script = vec![vec![Step::Wrap {
        mother,
        children: vec![a.id, b.id],
    }]];
    let result = distribute(&mut script, mother, &a.globs, &b.globs, next_glob);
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

/// aⁿ: cada ponto do expoente além do primeiro faz uma cópia de A; depois o resultado
/// acumulado multiplica cada cópia em sequência (ESPEC-v2 §5.2). `compute` garantiu 1 ≤ n ≤ 9.
pub fn script_pow(mother: CellId, a: &Cell, b: &Cell, next_glob: &mut u64) -> Built {
    let mut script = vec![vec![Step::Wrap {
        mother,
        children: vec![a.id, b.id],
    }]];
    let mut factors = Vec::new();
    if !a.globs.is_empty() {
        for trigger in &b.globs[1..] {
            let created: Vec<Glob> = a
                .globs
                .iter()
                .map(|g| Glob {
                    id: new_glob_id(next_glob),
                    ..*g
                })
                .collect();
            script.push(vec![Step::Clone {
                trigger: trigger.id,
                source: ids(&a.globs),
                created: ids(&created),
            }]);
            factors.push(created);
        }
    }
    script.push(vec![Step::Consume {
        globs: ids(&b.globs),
    }]);
    let mut acc = a.globs.clone();
    for factor in factors {
        acc = distribute(&mut script, mother, &acc, &factor, next_glob);
    }
    script.push(vec![Step::Collapse {
        mother,
        result: ids(&acc),
    }]);
    Built {
        script,
        result: acc,
        remainder: vec![],
    }
}

/// Divisão partitiva; `compute` já garantiu b > 0 e que só sobra resto em divisão de naturais.
/// Reparte do maior grau para o menor; cada rodada leva b itens do mesmo grau e sinal.
/// `rest` é a célula resto, se r > 0.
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
    let mut kinds: BTreeMap<(std::cmp::Reverse<Degree>, bool), Vec<Glob>> = BTreeMap::new();
    for g in &a.globs {
        let key = (std::cmp::Reverse(g.degree), g.sign == Sign::Neg);
        kinds.entry(key).or_default().push(*g);
    }
    let mut groups: Vec<Vec<Glob>> = vec![Vec::new(); k];
    let mut aside = Vec::new();
    for items in kinds.values() {
        let mut rounds = items.chunks_exact(k);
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
        aside.extend_from_slice(rounds.remainder());
    }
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

/// Divisão sem resto do módulo Frações (ESPEC-v2 §10.2): b grupos; cada tamanho, do maior
/// pedaço para o menor, em rodadas de b; a sobra de 1/p passa pela lupa em peças de 1/(p·b) e
/// entra na fila desse tamanho. Nada sobra. `b` só tem pontos inteiros positivos.
pub fn script_share(mother: CellId, a: &Cell, b: &Cell, next_glob: &mut u64) -> Result<Built, String> {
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
    let mut queue: BTreeMap<(Degree, u8, bool), Vec<Glob>> = BTreeMap::new();
    for g in &a.globs {
        queue.entry((g.degree, g.parts, g.sign == Sign::Neg)).or_default().push(*g);
    }
    let mut groups: Vec<Vec<Glob>> = vec![Vec::new(); k];
    let mut alive = a.globs.len() + k;
    while let Some(((degree, parts, neg), items)) = queue.pop_first() {
        let mut rounds = items.chunks_exact(k);
        for round in rounds.by_ref() {
            let moves = round.iter().enumerate().map(|(i, g)| (g.id, i as u32)).collect();
            script.push(vec![Step::Deal { moves }]);
            for (group, g) in groups.iter_mut().zip(round) {
                group.push(*g);
            }
        }
        let left = rounds.remainder();
        if left.is_empty() {
            continue;
        }
        let finer = usize::from(parts) * k;
        if finer > usize::from(MAX_PARTS) {
            return Err(ERR_TOO_SMALL.into());
        }
        alive += left.len() * (k - 1);
        if alive as u64 > MAX_ITEMS {
            return Err(ERR_TOO_BIG.into());
        }
        let pieces = refine(&mut script, left, finer as u8, next_glob);
        queue.entry((degree, finer as u8, neg)).or_default().extend(pieces);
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
    Ok(Built {
        script,
        result,
        remainder: vec![],
    })
}

/// ÷ por fração (ESPEC-v4 §6): A e B viram peças de 1/d (lupa, com legenda); as M peças de B são a
/// régua: cada M peças de A viram um inteiro do resultado; a sobra r < M, r peças de 1/M.
/// `assemble` garantiu d ≤ 24 e B positivo e não vazio.
pub fn script_measure(mother: CellId, a: &Cell, b: &Cell, next_glob: &mut u64) -> Result<Built, String> {
    let mut script = vec![vec![Step::Wrap {
        mother,
        children: vec![a.id, b.id],
    }]];
    let d = u8::try_from(common_parts(a.globs.iter().chain(&b.globs))).map_err(|_| ERR_TOO_SMALL)?;
    let items = refine(&mut script, &a.globs, d, next_glob);
    label_refine(&mut script, &items, d);
    let ruler = refine(&mut script, &b.globs, d, next_glob);
    label_refine(&mut script, &ruler, d);
    if let Some(caption) = script.iter_mut().flatten().find_map(|st| match st {
        Step::Refine { caption, .. } => Some(caption),
        _ => None,
    }) {
        *caption = Some(format!("para ver quantas vezes cabe, tudo vira {}", piece_name(d)));
    }
    let m = ruler.len();
    let (mut groups, mut result) = (Vec::new(), Vec::new());
    let mut chunks = items.chunks_exact(m);
    for chunk in chunks.by_ref() {
        let whole = Glob {
            id: new_glob_id(next_glob),
            parts: 1,
            ..chunk[0]
        };
        groups.push((ids(chunk), vec![whole.id], 1));
        result.push(whole);
    }
    let rest = chunks.remainder();
    if !rest.is_empty() {
        let parts = u8::try_from(m).ok().filter(|&p| p <= MAX_PARTS).ok_or(ERR_TOO_SMALL)?;
        let pieces: Vec<Glob> = rest
            .iter()
            .map(|g| Glob {
                id: new_glob_id(next_glob),
                parts,
                ..*g
            })
            .collect();
        groups.push((ids(rest), ids(&pieces), parts));
        result.extend(pieces);
    }
    if !groups.is_empty() {
        script.push(vec![Step::Measure {
            into: mother,
            ruler: ids(&ruler),
            groups,
        }]);
    }
    script.push(vec![Step::Consume { globs: ids(&ruler) }]);
    script.push(vec![Step::Collapse {
        mother,
        result: ids(&result),
    }]);
    Ok(Built {
        script,
        result,
        remainder: vec![],
    })
}

/// a [x = n]: B some (vira a informação "x = n"); as caixas abrem do maior grau para o menor,
/// cada uma em |n| itens de um grau abaixo, e os opostos do grau novo se anulam a cada abertura.
pub fn script_subst(mother: CellId, a: &Cell, b: &Cell, next_glob: &mut u64) -> Built {
    let n = b.value.coef(0).num;
    let mut script = vec![vec![Step::Wrap {
        mother,
        children: vec![a.id, b.id],
    }]];
    if !b.globs.is_empty() {
        script.push(vec![Step::Consume {
            globs: ids(&b.globs),
        }]);
    }
    let mut items = a.globs.clone();
    for d in (1..=a.value.degree()).rev() {
        let (boxes, mut kept): (Vec<Glob>, Vec<Glob>) =
            items.into_iter().partition(|g| g.degree == d);
        let mut unpacked = Vec::new();
        for g in &boxes {
            let sign = if n < 0 { g.sign.flipped() } else { g.sign };
            let created: Vec<Glob> = (0..n.unsigned_abs())
                .map(|_| Glob {
                    id: new_glob_id(next_glob),
                    sign,
                    degree: d - 1,
                    parts: 1,
                })
                .collect();
            unpacked.push((g.id, ids(&created)));
            kept.extend(created);
        }
        if !unpacked.is_empty() {
            script.push(vec![Step::Unpack {
                boxes: unpacked,
                flip: n < 0,
            }]);
        }
        items = annihilate(&mut script, &kept);
    }
    script.push(vec![Step::Collapse {
        mother,
        result: ids(&items),
    }]);
    Built {
        script,
        result: items,
        remainder: vec![],
    }
}
