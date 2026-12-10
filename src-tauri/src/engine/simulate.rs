//! Simulação de roteiros em Rust puro (ESPEC §4.3): é o contrato que a animação segue.

use std::collections::{BTreeMap, BTreeSet};

use super::cell::{Glob, GlobId, Sign};
use super::ops::{MAX_DEGREE, MAX_PARTS};
use super::poly::Degree;
use super::script::{Script, Step};

/// Glóbulos finais da mãe (Collapse) e da célula resto (Spawn).
#[derive(Debug, PartialEq)]
pub struct SimOutcome {
    pub result: Vec<Glob>,
    pub spawned: Vec<Glob>,
}

pub fn simulate(initial: &[Glob], script: &Script) -> Result<SimOutcome, String> {
    let mut sim = Sim::default();
    for g in initial {
        if sim.alive.insert(g.id, (g.sign, g.degree, g.parts)).is_some() {
            return Err(format!("glóbulo {:?} repetido no estado inicial", g.id));
        }
    }
    for (i, phase) in script.iter().enumerate() {
        let mut seen = BTreeSet::new();
        for id in phase.iter().flat_map(referenced) {
            if !seen.insert(id) {
                return Err(format!("fase {i}: glóbulo {id:?} em dois passos"));
            }
        }
        for step in phase {
            sim.apply(step).map_err(|e| format!("fase {i}: {e}"))?;
        }
    }
    sim.finish()
}

fn referenced(step: &Step) -> Vec<GlobId> {
    match step {
        Step::Wrap { .. } | Step::Spawn { .. } => vec![],
        Step::Flip { globs }
        | Step::Pack { globs, .. }
        | Step::Merge { globs, .. }
        | Step::Consume { globs }
        | Step::SetAside { globs } => globs.clone(),
        Step::Collapse { result, .. } => result.clone(),
        Step::MakeGroups { markers } => markers.clone(),
        Step::Annihilate { pairs } => pairs.iter().flat_map(|&(p, n)| [p, n]).collect(),
        Step::Clone {
            trigger,
            source,
            created,
        } => std::iter::once(*trigger)
            .chain(source.iter().copied())
            .chain(created.iter().copied())
            .collect(),
        Step::Deal { moves } => moves.iter().map(|&(id, _)| id).collect(),
        Step::Unpack { boxes, .. } => boxes
            .iter()
            .flat_map(|(b, created)| std::iter::once(*b).chain(created.iter().copied()))
            .collect(),
        Step::Refine { globs, created, .. } => globs
            .iter()
            .copied()
            .chain(created.iter().flatten().copied())
            .collect(),
        Step::Coarsen { groups } => groups
            .iter()
            .flat_map(|(pieces, whole)| pieces.iter().copied().chain([*whole]))
            .collect(),
        Step::Measure { ruler, groups, .. } => ruler
            .iter()
            .copied()
            .chain(groups.iter().flat_map(|(p, c, _)| p.iter().chain(c).copied()))
            .collect(),
    }
}

#[derive(Default)]
struct Sim {
    /// Sinal, grau e tamanho da peça de cada glóbulo vivo.
    alive: BTreeMap<GlobId, (Sign, Degree, u8)>,
    gone: BTreeSet<GlobId>,
    groups: u32,
    aside: Vec<GlobId>,
    result: Option<Vec<GlobId>>,
    spawned: Vec<GlobId>,
}

impl Sim {
    fn live(&self, id: GlobId) -> Result<(Sign, Degree, u8), String> {
        if self.gone.contains(&id) {
            return Err(format!("glóbulo {id:?} usado depois de sumir"));
        }
        self.alive
            .get(&id)
            .copied()
            .ok_or_else(|| format!("glóbulo {id:?} inexistente"))
    }

    fn live_all(&self, ids: &[GlobId]) -> Result<(), String> {
        ids.iter().try_for_each(|&id| self.live(id).map(|_| ()))
    }

    fn create(&mut self, id: GlobId, item: (Sign, Degree, u8)) -> Result<(), String> {
        if self.alive.contains_key(&id) || self.gone.contains(&id) {
            return Err(format!("glóbulo {id:?} criado sobre um id já usado"));
        }
        self.alive.insert(id, item);
        Ok(())
    }

    fn remove(&mut self, id: GlobId) {
        self.alive.remove(&id);
        self.gone.insert(id);
    }

    fn apply(&mut self, step: &Step) -> Result<(), String> {
        match step {
            Step::Wrap { .. } => {}
            Step::Flip { globs } => {
                self.live_all(globs)?;
                for id in globs {
                    if let Some((sign, ..)) = self.alive.get_mut(id) {
                        *sign = sign.flipped();
                    }
                }
            }
            Step::Merge { globs, .. } => self.live_all(globs)?,
            Step::Annihilate { pairs } => {
                for &(p, n) in pairs {
                    let ((sp, dp, pp), (sn, dn, pn)) = (self.live(p)?, self.live(n)?);
                    if sp == sn {
                        return Err(format!("{p:?} e {n:?} têm o mesmo sinal"));
                    }
                    if dp != dn {
                        return Err(format!("{p:?} e {n:?} têm graus diferentes"));
                    }
                    if pp != pn {
                        return Err(format!("{p:?} e {n:?} são peças de tamanhos diferentes"));
                    }
                    self.remove(p);
                    self.remove(n);
                }
            }
            Step::Clone {
                trigger,
                source,
                created,
            } => {
                self.live(*trigger)?;
                if source.len() != created.len() {
                    return Err("Clone com origem e cópias de tamanhos diferentes".into());
                }
                // Gatilho de 1/p: cópias p vezes menores (ESPEC-v2 §10.2).
                let (_, _, by) = self.live(*trigger)?;
                for (&s, &c) in source.iter().zip(created) {
                    let (sign, degree, parts) = self.live(s)?;
                    let parts = parts
                        .checked_mul(by)
                        .filter(|&p| p <= MAX_PARTS)
                        .ok_or_else(|| format!("cópia de {s:?} menor que 1/{MAX_PARTS}"))?;
                    self.create(c, (sign, degree, parts))?;
                }
            }
            Step::Consume { globs } => {
                self.live_all(globs)?;
                for &id in globs {
                    self.remove(id);
                }
            }
            Step::MakeGroups { markers } => {
                self.live_all(markers)?;
                self.groups = markers.len() as u32;
            }
            Step::Deal { moves } => {
                for &(id, group) in moves {
                    self.live(id)?;
                    if group >= self.groups {
                        return Err(format!("grupo {group} inexistente"));
                    }
                }
            }
            Step::SetAside { globs } => {
                self.live_all(globs)?;
                self.aside.extend(globs);
            }
            Step::Collapse { result, .. } => {
                self.live_all(result)?;
                self.result = Some(result.clone());
            }
            Step::Spawn { .. } => self.spawned.append(&mut self.aside),
            Step::Pack { globs, by } => {
                self.live_all(globs)?;
                for id in globs {
                    if let Some((_, degree, _)) = self.alive.get_mut(id) {
                        *degree += by;
                        if *degree > MAX_DEGREE {
                            return Err(format!("glóbulo {id:?} passou do grau {MAX_DEGREE}"));
                        }
                    }
                }
            }
            Step::Unpack { boxes, flip } => {
                // Mesmo x para todas as caixas: todas abrem na mesma quantidade.
                if let Some((_, first)) = boxes.first()
                    && boxes.iter().any(|(_, c)| c.len() != first.len())
                {
                    return Err("Unpack com caixas abrindo em quantidades diferentes".into());
                }
                for (b, created) in boxes {
                    let (sign, degree, _) = self.live(*b)?;
                    if degree == 0 {
                        return Err(format!("{b:?} é um ponto, não uma caixa"));
                    }
                    self.remove(*b);
                    let sign = if *flip { sign.flipped() } else { sign };
                    for &c in created {
                        self.create(c, (sign, degree - 1, 1))?;
                    }
                }
            }
            Step::Refine {
                globs,
                created,
                parts,
                ..
            } => {
                if globs.len() != created.len() {
                    return Err("Refine com itens e peças de tamanhos diferentes".into());
                }
                if *parts > MAX_PARTS {
                    return Err(format!("peça de 1/{parts}: menor que 1/{MAX_PARTS}"));
                }
                for (&g, pieces) in globs.iter().zip(created) {
                    let (sign, degree, p) = self.live(g)?;
                    if *parts <= p || !parts.is_multiple_of(p) || pieces.len() != usize::from(parts / p) {
                        return Err(format!(
                            "{g:?} (1/{p}) não se reparte em {} peças de 1/{parts}",
                            pieces.len()
                        ));
                    }
                    self.remove(g);
                    for &c in pieces {
                        self.create(c, (sign, degree, *parts))?;
                    }
                }
            }
            Step::Measure { ruler, groups, .. } => {
                // A régua: M peças de 1/d; cada grupo é medido por ela (o valor muda: é a divisão).
                let (_, _, d) = self.live(*ruler.first().ok_or("Measure sem régua")?)?;
                for &id in ruler {
                    let (sign, degree, p) = self.live(id)?;
                    if (sign, degree, p) != (Sign::Pos, 0, d) {
                        return Err(format!("{id:?} não serve de régua"));
                    }
                }
                let m = ruler.len();
                for (pieces, created, parts) in groups {
                    let (sign, ..) = self.live(*pieces.first().ok_or("Measure com grupo vazio")?)?;
                    for &id in pieces {
                        if self.live(id)? != (sign, 0, d) {
                            return Err(format!("{id:?} não tem o tamanho da régua"));
                        }
                    }
                    let fits = pieces.len() == m && created.len() == 1 && *parts == 1;
                    let rest = pieces.len() < m
                        && created.len() == pieces.len()
                        && usize::from(*parts) == m
                        && *parts <= MAX_PARTS;
                    if !fits && !rest {
                        return Err(format!("{} peças medidas por {m} não dão {} itens de 1/{parts}", pieces.len(), created.len()));
                    }
                    for &id in pieces {
                        self.remove(id);
                    }
                    for &id in created {
                        self.create(id, (sign, 0, *parts))?;
                    }
                }
            }
            Step::Coarsen { groups } => {
                for (pieces, whole) in groups {
                    let first = self.live(*pieces.first().ok_or("Coarsen com grupo vazio")?)?;
                    for &id in pieces {
                        if self.live(id)? != first {
                            return Err(format!("{id:?} não é igual às outras peças do grupo"));
                        }
                    }
                    // k peças de 1/p (k divisor de p) viram uma de 1/(p/k); k = p: o inteiro.
                    let (sign, degree, p) = first;
                    let k = pieces.len();
                    if k < 2 || !usize::from(p).is_multiple_of(k) {
                        return Err(format!("{k} peças de 1/{p} não formam uma peça maior"));
                    }
                    for &id in pieces {
                        self.remove(id);
                    }
                    self.create(*whole, (sign, degree, p / k as u8))?;
                }
            }
        }
        Ok(())
    }

    /// Todo glóbulo vivo termina no resultado ou na célula resto, e em só um deles.
    fn finish(self) -> Result<SimOutcome, String> {
        let result = self.result.ok_or("roteiro sem Collapse")?;
        let mut accounted = BTreeSet::new();
        for &id in result.iter().chain(&self.spawned) {
            if !self.alive.contains_key(&id) {
                return Err(format!("glóbulo {id:?} do resultado sumiu"));
            }
            if !accounted.insert(id) {
                return Err(format!("glóbulo {id:?} no resultado e no resto"));
            }
        }
        if accounted.len() != self.alive.len() {
            return Err("glóbulos sobrando fora do resultado".into());
        }
        let glob = |id: &GlobId| Glob {
            id: *id,
            sign: self.alive[id].0,
            degree: self.alive[id].1,
            parts: self.alive[id].2,
        };
        Ok(SimOutcome {
            result: result.iter().map(glob).collect(),
            spawned: self.spawned.iter().map(glob).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cell::{CellId, REMAINDER_TAG};
    use crate::engine::expr::Op;
    use crate::engine::q::Q;
    use crate::engine::scene::Scene;

    fn sorted(mut globs: Vec<Glob>) -> Vec<Glob> {
        globs.sort_by_key(|g| g.id);
        globs
    }

    fn assert_simplified(globs: &[Glob], v: i64) {
        assert_eq!(globs.len() as u64, v.unsigned_abs());
        let sign = if v < 0 { Sign::Neg } else { Sign::Pos };
        assert!(globs.iter().all(|g| g.sign == sign));
    }

    /// Avalia `op(a, b)` (None = oposto de a), simula o roteiro e confere com a cena.
    fn check(op: Option<Op>, a: i64, b: i64) {
        let ctx = format!("{op:?} {a} {b}");
        let mut s = Scene::default();
        let ca = s.create_cell(a, 0.0, 0.0).unwrap();
        let mut initial = s.cell(ca).unwrap().globs.clone();
        let (m, q, r) = match op {
            None => (s.assemble_neg(ca).unwrap(), -a, 0),
            Some(op) => {
                let cb = s.create_cell(b, 0.0, 0.0).unwrap();
                initial.extend(&s.cell(cb).unwrap().globs);
                let (q, r) = match op {
                    Op::Add => (a + b, 0),
                    Op::Sub => (a - b, 0),
                    Op::Mul => (a * b, 0),
                    Op::Div => (a.div_euclid(b), a.rem_euclid(b)),
                    Op::Pow | Op::Subst => unreachable!("fora do módulo Inteiros"),
                };
                (s.assemble(ca, op, cb).unwrap(), q, r)
            }
        };
        let script = s.evaluate(m).unwrap();
        let out = simulate(&initial, &script).unwrap_or_else(|e| panic!("{ctx}: {e}"));

        let mother = s.cell(m).unwrap();
        assert_eq!(mother.value, Q::int(q), "{ctx}");
        assert_simplified(&out.result, q);
        assert_eq!(sorted(out.result), sorted(mother.globs.clone()), "{ctx}");

        let rest = s
            .top_level()
            .into_iter()
            .map(|id| s.cell(id).unwrap())
            .find(|c| c.tag.as_deref() == Some(REMAINDER_TAG));
        match rest {
            Some(rest) => {
                assert_eq!(rest.value, Q::int(r), "{ctx}");
                assert_simplified(&out.spawned, r);
                assert_eq!(sorted(out.spawned), sorted(rest.globs.clone()), "{ctx}");
            }
            None => {
                assert_eq!(r, 0, "{ctx}");
                assert!(out.spawned.is_empty(), "{ctx}");
            }
        }
    }

    #[test]
    fn all_pairs_from_minus_9_to_9() {
        for a in -9..=9 {
            check(None, a, 0);
            for b in -9..=9 {
                for op in [Op::Add, Op::Sub, Op::Mul] {
                    check(Some(op), a, b);
                }
                if a >= 0 && b > 0 {
                    check(Some(Op::Div), a, b);
                }
            }
        }
    }

    #[test]
    fn invalid_divisions_are_rejected() {
        for a in -9..=9 {
            for b in -9..=9 {
                if a >= 0 && b > 0 {
                    continue;
                }
                let mut s = Scene::default();
                let (ca, cb) = (
                    s.create_cell(a, 0.0, 0.0).unwrap(),
                    s.create_cell(b, 0.0, 0.0).unwrap(),
                );
                let before = s.clone();
                assert!(s.assemble(ca, Op::Div, cb).is_err(), "{a} ÷ {b}");
                assert_eq!(s, before);
            }
        }
    }

    fn g(id: u64, sign: Sign) -> Glob {
        Glob {
            id: GlobId(id),
            sign,
            degree: 0,
            parts: 1,
        }
    }

    fn collapse(ids: &[u64]) -> Step {
        Step::Collapse {
            mother: CellId(0),
            result: ids.iter().map(|&i| GlobId(i)).collect(),
        }
    }

    #[test]
    fn rejects_use_after_consume() {
        let script = vec![
            vec![Step::Consume {
                globs: vec![GlobId(1)],
            }],
            vec![Step::Flip {
                globs: vec![GlobId(1)],
            }],
            vec![collapse(&[])],
        ];
        assert!(
            simulate(&[g(1, Sign::Pos)], &script)
                .unwrap_err()
                .contains("depois de sumir")
        );
    }

    #[test]
    fn rejects_unknown_glob() {
        let script = vec![vec![collapse(&[7])]];
        assert!(simulate(&[], &script).unwrap_err().contains("inexistente"));
    }

    #[test]
    fn rejects_glob_in_two_steps_of_a_phase() {
        let script = vec![vec![
            Step::Flip {
                globs: vec![GlobId(1)],
            },
            collapse(&[1]),
        ]];
        assert!(
            simulate(&[g(1, Sign::Pos)], &script)
                .unwrap_err()
                .contains("dois passos")
        );
    }

    #[test]
    fn rejects_annihilating_same_sign() {
        let script = vec![vec![Step::Annihilate {
            pairs: vec![(GlobId(1), GlobId(2))],
        }]];
        let initial = [g(1, Sign::Pos), g(2, Sign::Pos)];
        assert!(
            simulate(&initial, &script)
                .unwrap_err()
                .contains("mesmo sinal")
        );
    }

    /// O roteiro de × como estava na ESPEC original (só consumia B) deixa A sobrando.
    #[test]
    fn rejects_leftover_globs() {
        let script = vec![
            vec![Step::Clone {
                trigger: GlobId(2),
                source: vec![GlobId(1)],
                created: vec![GlobId(10)],
            }],
            vec![Step::Clone {
                trigger: GlobId(3),
                source: vec![GlobId(1)],
                created: vec![GlobId(11)],
            }],
            vec![Step::Consume {
                globs: vec![GlobId(2), GlobId(3)],
            }],
            vec![collapse(&[10, 11])],
        ];
        let initial = [g(1, Sign::Pos), g(2, Sign::Pos), g(3, Sign::Pos)];
        assert!(
            simulate(&initial, &script)
                .unwrap_err()
                .contains("sobrando")
        );
    }
}
