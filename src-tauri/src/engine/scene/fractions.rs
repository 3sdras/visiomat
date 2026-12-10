//! Frações (ESPEC-v2 §10): peças, lupa (`Refine`), Juntar e Simplificar (`Coarsen`) e as regras das
//! operações.

use super::*;
use crate::engine::cell::GlobId;

pub const ERR_PARTS: &str = "pedaço pequeno demais (máximo 1/24)";
pub const ERR_LCD: &str = "o denominador comum passa de 24";
pub const ERR_SIMPLE: &str = "já está simplificada";
pub const ERR_NOTHING_TO_SPLIT: &str = "nada para repartir";
pub const ERR_NOTHING_TO_JOIN: &str = "não há peças para formar um inteiro";

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn ids(globs: &[Glob]) -> Vec<GlobId> {
    globs.iter().map(|g| g.id).collect()
}

impl Scene {
    /// `count` peças de 1/`parts` (`parts` = 1: a célula inteira de sempre).
    pub fn create_pieces(&mut self, count: i64, parts: u8, x: f64, y: f64) -> Result<CellId, String> {
        if parts == 1 {
            return self.create_cell(count, x, y);
        }
        if self.module != Module::Fractions {
            return Err(ops::ERR_MODULE.into());
        }
        if !(2..=ops::MAX_PARTS).contains(&parts) {
            return Err(ERR_PARTS.into());
        }
        let n = ops::check_limit(Q::int(count))?;
        let value = n
            .checked_mul(Q {
                num: 1,
                den: u64::from(parts),
            })
            .ok_or(ops::ERR_TOO_BIG)?;
        let id = self.create_cell(count, x, y)?;
        let cell = self.cells.get_mut(&id).expect("célula recém-criada");
        cell.value = value.into();
        cell.expr = Expr::Pieces(count, parts);
        for g in &mut cell.globs {
            g.parts = parts;
        }
        Ok(id)
    }

    /// Lupa: reparte cada item da célula em peças de 1/`parts`. Devolve o roteiro da própria célula.
    pub fn refine(&mut self, id: CellId, parts: u8) -> Result<Script, String> {
        if self.module != Module::Fractions {
            return Err(ops::ERR_MODULE.into());
        }
        if !(2..=ops::MAX_PARTS).contains(&parts) {
            return Err(ERR_PARTS.into());
        }
        let globs = self.operand(id)?.globs.clone();
        if globs.is_empty() {
            return Err(ERR_NOTHING_TO_SPLIT.into());
        }
        if let Some(g) = globs.iter().find(|g| !parts.is_multiple_of(g.parts)) {
            return Err(format!("{} não se repartem em {}", ops::piece_name(g.parts), ops::piece_name(parts)));
        }
        if globs.iter().all(|g| g.parts == parts) {
            return Err(format!("a célula já está em {}", ops::piece_name(parts)));
        }
        let count: u64 = globs.iter().map(|g| u64::from(parts / g.parts)).sum();
        if count > ops::MAX_ITEMS {
            return Err(ops::ERR_TOO_BIG.into());
        }
        let mut script = Script::new();
        let result = ops::refine(&mut script, &globs, parts, &mut self.next_glob);
        Ok(self.finish_transform(id, script, result))
    }

    /// Juntar: cada grupo completo de peças iguais vira um ponto inteiro; o resto fica.
    pub fn coarsen(&mut self, id: CellId) -> Result<Script, String> {
        if self.module != Module::Fractions {
            return Err(ops::ERR_MODULE.into());
        }
        let globs = self.operand(id)?.globs.clone();
        let (mut wholes, pieces): (Vec<Glob>, Vec<Glob>) = globs.into_iter().partition(|g| g.parts == 1);
        // Do maior pedaço ao menor; azuis antes de vermelhos.
        let mut kinds: BTreeMap<(u8, bool), Vec<Glob>> = BTreeMap::new();
        for g in pieces {
            kinds.entry((g.parts, g.sign == Sign::Neg)).or_default().push(g);
        }
        let (mut groups, mut left) = (Vec::new(), Vec::new());
        for ((parts, _), items) in kinds {
            let mut chunks = items.chunks_exact(usize::from(parts));
            for chunk in chunks.by_ref() {
                let whole = Glob {
                    id: ops::new_glob_id(&mut self.next_glob),
                    parts: 1,
                    ..chunk[0]
                };
                groups.push((ids(chunk), whole.id));
                wholes.push(whole);
            }
            left.extend_from_slice(chunks.remainder());
        }
        if groups.is_empty() {
            return Err(ERR_NOTHING_TO_JOIN.into());
        }
        let script = vec![vec![Step::Coarsen { groups }]];
        wholes.extend(left);
        Ok(self.finish_transform(id, script, wholes))
    }

    /// Simplificar (ESPEC-v2 §10.2): em cada grupo de n peças iguais de 1/p, g = MDC(n, p); cada g
    /// peças viram uma peça de 1/(p/g). Os inteiros ficam.
    pub fn simplify(&mut self, id: CellId) -> Result<Script, String> {
        if self.module != Module::Fractions {
            return Err(ops::ERR_MODULE.into());
        }
        let globs = self.operand(id)?.globs.clone();
        let (mut result, pieces): (Vec<Glob>, Vec<Glob>) = globs.into_iter().partition(|g| g.parts == 1);
        let mut kinds: BTreeMap<(u8, bool), Vec<Glob>> = BTreeMap::new();
        for g in pieces {
            kinds.entry((g.parts, g.sign == Sign::Neg)).or_default().push(g);
        }
        let mut groups = Vec::new();
        for ((parts, _), items) in kinds {
            let g = gcd(items.len(), usize::from(parts));
            if g == 1 {
                result.extend(items);
                continue;
            }
            for chunk in items.chunks_exact(g) {
                let bigger = Glob {
                    id: ops::new_glob_id(&mut self.next_glob),
                    parts: parts / g as u8,
                    ..chunk[0]
                };
                groups.push((ids(chunk), bigger.id));
                result.push(bigger);
            }
        }
        if groups.is_empty() {
            return Err(ERR_SIMPLE.into());
        }
        let script = vec![vec![Step::Coarsen { groups }]];
        Ok(self.finish_transform(id, script, result))
    }

    /// Fecha o roteiro de lupa ou Juntar (Collapse na própria célula) e troca os itens dela.
    fn finish_transform(&mut self, id: CellId, mut script: Script, result: Vec<Glob>) -> Script {
        script.push(vec![Step::Collapse {
            mother: id,
            result: ids(&result),
        }]);
        self.cells.get_mut(&id).expect("operando").globs = result;
        script
    }

    /// Regras das peças nas operações (ESPEC-v2 §10.1); fora do módulo Frações não há peças.
    pub(super) fn check_pieces(&self, op: Op, a: &Cell, b: &Cell) -> Result<(), String> {
        if self.module != Module::Fractions {
            return Ok(());
        }
        let pieces = |c: &Cell| c.globs.iter().any(|g| g.parts > 1);
        match op {
            Op::Add | Op::Sub => {
                let parts = ops::common_parts(a.globs.iter().chain(&b.globs));
                if parts > u64::from(ops::MAX_PARTS) {
                    return Err(ERR_LCD.into());
                }
                let count: u64 = a.globs.iter().chain(&b.globs).map(|g| parts / u64::from(g.parts)).sum();
                if count > ops::MAX_ITEMS {
                    return Err(ops::ERR_TOO_BIG.into());
                }
            }
            Op::Mul => {
                // Gatilho de 1/p copia em peças p vezes menores (ESPEC-v2 §10.2).
                let max = |c: &Cell| c.globs.iter().map(|g| u64::from(g.parts)).max().unwrap_or(1);
                if max(a) * max(b) > u64::from(ops::MAX_PARTS) {
                    return Err(ops::ERR_TOO_SMALL.into());
                }
                if (a.globs.len() as u64).saturating_mul(b.globs.len() as u64) > ops::MAX_ITEMS {
                    return Err(ops::ERR_TOO_BIG.into());
                }
            }
            // ÷ por fração (ESPEC-v4 §6): mesmo denominador comum da soma; ensaia a medida
            // (sobra em peças menores que 1/24). Zero e negativo ficam para `compute`.
            Op::Div if pieces(b) => {
                let parts = ops::common_parts(a.globs.iter().chain(&b.globs));
                if parts > u64::from(ops::MAX_PARTS) {
                    return Err(ERR_LCD.into());
                }
                let count: u64 = a.globs.iter().map(|g| parts / u64::from(g.parts)).sum();
                if count > ops::MAX_ITEMS {
                    return Err(ops::ERR_TOO_BIG.into());
                }
                if b.globs.iter().all(|g| g.sign == Sign::Pos) {
                    let mut scratch = self.next_glob;
                    ops::script_measure(a.id, a, b, &mut scratch)?;
                }
            }
            // Divisor positivo: ensaia a repartição (peça menor que 1/24, itens demais). Zero e
            // negativo ficam para `compute`.
            Op::Div if !b.globs.is_empty() && b.globs.iter().all(|g| g.sign == Sign::Pos) => {
                let mut scratch = self.next_glob;
                ops::script_share(a.id, a, b, &mut scratch)?;
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::simulate::simulate;

    fn frac() -> Scene {
        Scene::new(Module::Fractions)
    }

    fn pieces(s: &mut Scene, count: i64, parts: u8) -> CellId {
        s.create_pieces(count, parts, 0.0, 0.0).unwrap()
    }

    fn q(num: i64, den: u64) -> Q {
        Q::int(num).checked_mul(Q { num: 1, den }).unwrap()
    }

    /// Soma dos itens (sinal / tamanho).
    fn total(globs: &[Glob]) -> Q {
        globs.iter().fold(Q::ZERO, |acc, g| {
            let one = if g.sign == Sign::Pos { 1 } else { -1 };
            acc.checked_add(q(one, u64::from(g.parts))).unwrap()
        })
    }

    fn sorted(mut globs: Vec<Glob>) -> Vec<Glob> {
        globs.sort_by_key(|g| g.id);
        globs
    }

    /// Monta, avalia, simula e confere os itens da mãe com o roteiro e com o valor.
    fn run(s: &mut Scene, a: CellId, op: Op, b: CellId) -> (CellId, Script) {
        let mut initial = s.cell(a).unwrap().globs.clone();
        initial.extend(&s.cell(b).unwrap().globs);
        let m = s.assemble(a, op, b).unwrap();
        let script = s.evaluate(m).unwrap();
        let out = simulate(&initial, &script).unwrap();
        let mother = s.cell(m).unwrap();
        assert_eq!(sorted(out.result), sorted(mother.globs.clone()));
        assert_eq!(Poly::from(total(&mother.globs)), mother.value);
        (m, script)
    }

    /// Lupa ou Juntar: simula o roteiro da célula e confere que o valor não mudou.
    fn transform(s: &mut Scene, id: CellId, f: impl FnOnce(&mut Scene) -> Result<Script, String>) -> Script {
        let before = s.cell(id).unwrap().clone();
        let script = f(s).unwrap();
        let out = simulate(&before.globs, &script).unwrap();
        let after = s.cell(id).unwrap();
        assert_eq!(sorted(out.result), sorted(after.globs.clone()));
        assert_eq!((&after.value, &after.expr, &after.state), (&before.value, &before.expr, &before.state));
        assert_eq!(Poly::from(total(&after.globs)), after.value);
        script
    }

    fn sizes(s: &Scene, id: CellId) -> Vec<(u8, Sign)> {
        let mut v: Vec<_> = s.cell(id).unwrap().globs.iter().map(|g| (g.parts, g.sign)).collect();
        v.sort_by_key(|&(p, sign)| (p, sign == Sign::Neg));
        v
    }

    #[test]
    fn half_plus_third_refines_to_sixths() {
        let mut s = frac();
        let (a, b) = (pieces(&mut s, 1, 2), pieces(&mut s, 1, 3));
        let (m, script) = run(&mut s, a, Op::Add, b);
        let kinds: Vec<&str> = script
            .iter()
            .map(|p| match &p[0] {
                Step::Wrap { .. } => "wrap",
                Step::Refine { parts: 6, .. } => "refine6",
                Step::Merge { .. } => "merge",
                Step::Collapse { .. } => "collapse",
                other => panic!("passo inesperado {other:?}"),
            })
            .collect();
        assert_eq!(kinds, ["wrap", "refine6", "refine6", "merge", "collapse"]);
        assert_eq!(sizes(&s, m), vec![(6, Sign::Pos); 5]);
        assert_eq!(s.cell(m).unwrap().value, Poly::from(q(5, 6)));
        assert_eq!(s.cell(m).unwrap().label(), "1/2 + 1/3 = 5/6");
    }

    /// Rótulos e legenda da lupa na soma (ESPEC-v3 §6), e o denominador comum até 24.
    #[test]
    fn common_denominator_labels_and_caption() {
        let texts = |script: &Script| -> Vec<(Option<String>, Option<String>)> {
            script
                .iter()
                .flatten()
                .filter_map(|st| match st {
                    Step::Refine { label, caption, .. } => Some((label.clone(), caption.clone())),
                    _ => None,
                })
                .collect()
        };
        let some = |t: &str| Some(t.to_string());
        let mut s = frac();
        let (a, b) = (pieces(&mut s, 4, 3), pieces(&mut s, 1, 2));
        let (m, script) = run(&mut s, a, Op::Sub, b);
        assert_eq!(
            texts(&script),
            [
                (some("8/6"), some("terços e meios não se juntam: tudo vira sextos")),
                (some("3/6"), None)
            ]
        );
        assert_eq!(s.cell(m).unwrap().label(), "4/3 − 1/2 = 5/6");

        let (a, b) = (pieces(&mut s, 1, 8), pieces(&mut s, 1, 6));
        let (m, script) = run(&mut s, a, Op::Add, b);
        assert_eq!(texts(&script)[1].0, some("4/24"));
        assert_eq!(sizes(&s, m), vec![(24, Sign::Pos); 7]);
        assert_eq!(s.cell(m).unwrap().label(), "1/8 + 1/6 = 7/24");

        // Só um lado reparte; negativo e inteiro.
        let (a, b) = (pieces(&mut s, -1, 2), s.create_cell(1, 0.0, 0.0).unwrap());
        let (_, script) = run(&mut s, a, Op::Add, b);
        assert_eq!(texts(&script), [(some("2/2"), some("meios e inteiros não se juntam: tudo vira meios"))]);
    }

    #[test]
    fn subtraction_and_multiplication_with_pieces() {
        let mut s = frac();
        let (a, b) = (pieces(&mut s, 5, 6), pieces(&mut s, 1, 2));
        let (m, _) = run(&mut s, a, Op::Sub, b);
        assert_eq!(sizes(&s, m), vec![(6, Sign::Pos); 2]);
        assert_eq!(s.cell(m).unwrap().label(), "5/6 − 1/2 = 2/6", "o rótulo diz o que as peças mostram");

        let (a, b) = (pieces(&mut s, 3, 4), s.create_cell(1, 0.0, 0.0).unwrap());
        let (m, _) = run(&mut s, a, Op::Sub, b);
        assert_eq!(sizes(&s, m), vec![(4, Sign::Neg)]);
        assert_eq!(s.cell(m).unwrap().value, Poly::from(q(-1, 4)));

        let (a, b) = (pieces(&mut s, 1, 2), s.create_cell(3, 0.0, 0.0).unwrap());
        let (m, _) = run(&mut s, a, Op::Mul, b);
        assert_eq!(sizes(&s, m), vec![(2, Sign::Pos); 3]);
        assert_eq!(s.cell(m).unwrap().value, Poly::from(q(3, 2)));

        // Mesmo tamanho: sem lupa, como na v1.
        let (a, b) = (pieces(&mut s, 1, 4), pieces(&mut s, 2, 4));
        let (m, script) = run(&mut s, a, Op::Add, b);
        assert!(!script.iter().flatten().any(|st| matches!(st, Step::Refine { .. })));
        assert_eq!(s.cell(m).unwrap().label(), "1/4 + 2/4 = 3/4");
    }

    #[test]
    fn lupa_and_join() {
        let mut s = frac();
        let half = pieces(&mut s, 1, 2);
        assert_eq!(s.cell(half).unwrap().label(), "1/2");
        transform(&mut s, half, |s| s.refine(half, 6));
        assert_eq!(sizes(&s, half), vec![(6, Sign::Pos); 3]);
        assert_eq!(s.cell(half).unwrap().label(), "1/2", "o rótulo não muda");

        let one = s.create_cell(1, 0.0, 0.0).unwrap();
        transform(&mut s, one, |s| s.refine(one, 4));
        assert_eq!(sizes(&s, one), vec![(4, Sign::Pos); 4]);
        transform(&mut s, one, |s| s.coarsen(one));
        assert_eq!(sizes(&s, one), vec![(1, Sign::Pos)]);

        let seven = pieces(&mut s, 7, 6);
        transform(&mut s, seven, |s| s.coarsen(seven));
        assert_eq!(sizes(&s, seven), vec![(1, Sign::Pos), (6, Sign::Pos)]);
        // 1 + 1/6 + 1/2: o inteiro vira 6 sextos e o meio, 3.
        let half = pieces(&mut s, 1, 2);
        let (m, _) = run(&mut s, seven, Op::Add, half);
        assert_eq!(sizes(&s, m), vec![(6, Sign::Pos); 10]);
        assert_eq!(s.cell(m).unwrap().value, Poly::from(q(5, 3)));
        // Compacta também passa pela lupa; a história fica.
        transform(&mut s, m, |s| s.coarsen(m));
        assert_eq!(sizes(&s, m), [vec![(1, Sign::Pos)], vec![(6, Sign::Pos); 4]].concat());

        // Negativos juntam com negativos.
        let neg = pieces(&mut s, 3, 2);
        let opp = s.assemble_neg(neg).unwrap();
        s.evaluate(opp).unwrap();
        transform(&mut s, opp, |s| s.coarsen(opp));
        assert_eq!(sizes(&s, opp), vec![(1, Sign::Neg), (2, Sign::Neg)]);
    }

    #[test]
    fn rule_errors_leave_scene_unchanged() {
        let mut s = frac();
        let quarter = pieces(&mut s, 1, 4);
        let fifth = pieces(&mut s, 1, 5);
        let half = pieces(&mut s, 1, 2);
        let three = s.create_cell(3, 0.0, 0.0).unwrap();
        let third = pieces(&mut s, 1, 3);
        let zero = s.create_cell(0, 0.0, 0.0).unwrap();
        let big = s.create_cell(999, 0.0, 0.0).unwrap();
        let seventh = pieces(&mut s, 1, 7);
        let fifth2 = pieces(&mut s, 1, 5);
        let five = s.create_cell(5, 0.0, 0.0).unwrap();
        let ninth = pieces(&mut s, 1, 9);
        // 1/2 ÷ 25/12: a sobra viraria peças de 1/25.
        let big_twelfths = pieces(&mut s, 25, 12);
        let before = s.clone();
        let err = |r: Result<CellId, String>| r.unwrap_err();
        // Limite 1/24 (ESPEC-v3 §6): ¼ + ⅕ (vinte avos) e ⅕ × ⅓ valem; ⅕ + 1/7 e ⅕ × ⅕ não.
        assert_eq!(err(s.assemble(seventh, Op::Add, fifth)), ERR_LCD);
        assert_eq!(err(s.assemble(fifth, Op::Mul, fifth2)), ops::ERR_TOO_SMALL);
        assert_eq!(err(s.assemble(seventh, Op::Div, ninth)), ERR_LCD);
        assert_eq!(err(s.assemble(half, Op::Div, big_twelfths)), ops::ERR_TOO_SMALL);
        assert_eq!(err(s.assemble(fifth, Op::Div, five)), ops::ERR_TOO_SMALL);
        assert_eq!(err(s.assemble(three, Op::Div, zero)), ops::ERR_DIV_ZERO);
        assert_eq!(err(s.assemble(big, Op::Add, half)), ops::ERR_TOO_BIG);
        assert_eq!(err(s.create_pieces(1, 25, 0.0, 0.0)), ERR_PARTS);
        assert_eq!(s.refine(half, 3).unwrap_err(), "meios não se repartem em terços");
        assert_eq!(s.refine(half, 2).unwrap_err(), "a célula já está em meios");
        assert_eq!(s.refine(zero, 2).unwrap_err(), ERR_NOTHING_TO_SPLIT);
        assert_eq!(s.refine(big, 2).unwrap_err(), ops::ERR_TOO_BIG);
        assert_eq!(s.refine(half, 25).unwrap_err(), ERR_PARTS);
        assert_eq!(s.coarsen(half).unwrap_err(), ERR_NOTHING_TO_JOIN);
        assert_eq!(s.coarsen(three).unwrap_err(), ERR_NOTHING_TO_JOIN);
        assert_eq!(s.simplify(third).unwrap_err(), ERR_SIMPLE);
        assert_eq!(s.simplify(three).unwrap_err(), ERR_SIMPLE);
        assert_eq!(s, before);

        // Filho de mãe montada não passa pela lupa.
        let m = s.assemble(half, Op::Add, quarter).unwrap();
        assert_eq!(s.refine(half, 4).unwrap_err(), ERR_NOT_OPERAND);
        assert_eq!(s.coarsen(m).unwrap_err(), ERR_NOT_OPERAND);

        // Fora do módulo: nada de peças.
        let mut s = Scene::new(Module::Integers);
        let one = s.create_cell(1, 0.0, 0.0).unwrap();
        assert_eq!(s.create_pieces(1, 2, 0.0, 0.0).unwrap_err(), ops::ERR_MODULE);
        assert_eq!(s.refine(one, 2).unwrap_err(), ops::ERR_MODULE);
        assert_eq!(s.coarsen(one).unwrap_err(), ops::ERR_MODULE);
        assert_eq!(s.simplify(one).unwrap_err(), ops::ERR_MODULE);
        assert_eq!(s.create_pieces(4, 1, 0.0, 0.0).map(|id| s.cell(id).unwrap().globs.len()), Ok(4));
    }

    #[test]
    fn seven_divided_by_two_is_three_and_a_half() {
        let mut s = frac();
        let (a, b) = (s.create_cell(7, 0.0, 0.0).unwrap(), s.create_cell(2, 0.0, 0.0).unwrap());
        let (m, script) = run(&mut s, a, Op::Div, b);
        assert_eq!(sizes(&s, m), vec![(1, Sign::Pos), (1, Sign::Pos), (1, Sign::Pos), (2, Sign::Pos)]);
        assert_eq!(s.cell(m).unwrap().label(), "7 ÷ 2 = 7/2 = 3 e 1/2");
        assert!(script.iter().flatten().any(|st| matches!(st, Step::Refine { parts: 2, globs, .. } if globs.len() == 1)));
        assert_eq!(s.top_level(), vec![m], "sem célula resto");

        // ½ ÷ 2: o meio passa pela lupa em quartos.
        let (a, b) = (pieces(&mut s, 1, 2), s.create_cell(2, 0.0, 0.0).unwrap());
        let (m, _) = run(&mut s, a, Op::Div, b);
        assert_eq!(sizes(&s, m), vec![(4, Sign::Pos)]);
        // −3 ÷ 2 reparte vermelhos.
        let (a, b) = (s.create_cell(-3, 0.0, 0.0).unwrap(), s.create_cell(2, 0.0, 0.0).unwrap());
        let (m, _) = run(&mut s, a, Op::Div, b);
        assert_eq!(sizes(&s, m), vec![(1, Sign::Neg), (2, Sign::Neg)]);
    }

    /// Dividendos com peças, mistos e negativos por 1..=6: nada sobra e o valor confere; o único
    /// erro possível é a peça menor que 1/24.
    #[test]
    fn division_sweep() {
        let cases: &[(i64, u8)] = &[(7, 1), (1, 2), (3, 4), (5, 6), (2, 3), (-3, 1), (-5, 4), (3, 2), (9, 1)];
        let mut ok = 0;
        for &(n, p) in cases {
            for k in 1..=6 {
                for mixed in [false, true] {
                    let mut s = frac();
                    let a = pieces(&mut s, n, p);
                    if mixed && s.coarsen(a).is_err() {
                        continue;
                    }
                    let value = s.cell(a).unwrap().value.coef(0);
                    let b = s.create_cell(k, 0.0, 0.0).unwrap();
                    match s.assemble(a, Op::Div, b) {
                        Err(e) => assert_eq!(e, ops::ERR_TOO_SMALL, "{n}/{p} ÷ {k}"),
                        Ok(m) => {
                            s.cancel_assembly(m).unwrap();
                            let (m, _) = run(&mut s, a, Op::Div, b);
                            let expected = value.checked_mul(Q { num: 1, den: k as u64 }).unwrap();
                            assert_eq!(s.cell(m).unwrap().value, Poly::from(expected), "{n}/{p} ÷ {k}");
                            ok += 1;
                        }
                    }
                }
            }
        }
        assert!(ok > 40, "{ok} divisões");
    }

    #[test]
    fn simplify_groups_by_gcd() {
        let mut s = frac();
        for ((n, p), expected) in [
            ((6, 8), vec![(4, Sign::Pos); 3]),
            ((4, 6), vec![(3, Sign::Pos); 2]),
            ((6, 6), vec![(1, Sign::Pos)]),
            ((-2, 4), vec![(2, Sign::Neg)]),
        ] {
            let c = pieces(&mut s, n, p);
            transform(&mut s, c, |s| s.simplify(c));
            assert_eq!(sizes(&s, c), expected, "{n}/{p}");
        }
        // Misto: 6/4 → Juntar → 1 + 2/4 → Simplificar → 1 + 1/2.
        let c = pieces(&mut s, 6, 4);
        transform(&mut s, c, |s| s.coarsen(c));
        transform(&mut s, c, |s| s.simplify(c));
        assert_eq!(sizes(&s, c), vec![(1, Sign::Pos), (2, Sign::Pos)]);
        assert_eq!(s.cell(c).unwrap().label(), "6/4 = 1 e 2/4");
    }

    /// ESPEC-v4 §6: quantas vezes B cabe em A; inteiros para cada vez, peças de 1/M para a sobra.
    #[test]
    fn division_by_a_fraction() {
        let mut s = frac();
        let (a, b) = (pieces(&mut s, 3, 4), pieces(&mut s, 1, 2));
        let (m, script) = run(&mut s, a, Op::Div, b);
        assert_eq!(sizes(&s, m), vec![(1, Sign::Pos), (2, Sign::Pos)]);
        assert_eq!(s.cell(m).unwrap().value, Poly::from(q(3, 2)));
        assert_eq!(s.cell(m).unwrap().label(), "3/4 ÷ 1/2 = 3/2 = 1 e 1/2");
        let caption = script.iter().flatten().find_map(|st| match st {
            Step::Refine { caption, .. } => caption.clone(),
            _ => None,
        });
        assert_eq!(caption.as_deref(), Some("para ver quantas vezes cabe, tudo vira quartos"));

        let (a, b) = (s.create_cell(3, 0.0, 0.0).unwrap(), pieces(&mut s, 1, 2));
        let (m, _) = run(&mut s, a, Op::Div, b);
        assert_eq!(sizes(&s, m), vec![(1, Sign::Pos); 6]);

        let (a, b) = (pieces(&mut s, 1, 4), pieces(&mut s, 3, 4));
        let (m, script) = run(&mut s, a, Op::Div, b);
        assert_eq!(sizes(&s, m), vec![(3, Sign::Pos)]);
        assert!(!script.iter().flatten().any(|st| matches!(st, Step::Refine { .. })), "mesmo tamanho: sem lupa");

        let (a, b) = (pieces(&mut s, -3, 4), pieces(&mut s, 1, 2));
        let (m, _) = run(&mut s, a, Op::Div, b);
        assert_eq!(sizes(&s, m), vec![(1, Sign::Neg), (2, Sign::Neg)]);

        let (a, b) = (pieces(&mut s, 3, 4), pieces(&mut s, -1, 2));
        assert_eq!(s.assemble(a, Op::Div, b).unwrap_err(), ops::ERR_DIV_POSITIVE);
    }

    /// Amostragem: todo par n/p ÷ m/q permitido simula e dá o valor certo.
    #[test]
    fn division_by_a_fraction_sampled() {
        for p in 1..=8u8 {
            for k in 2..=8u8 {
                for n in [-5i64, 1, 3, 7] {
                    for m in [1i64, 2, 5] {
                        let mut s = frac();
                        let (a, b) = (pieces(&mut s, n, p), pieces(&mut s, m, k));
                        let lcd = u64::from(p) * u64::from(k) / gcd(p.into(), k.into()) as u64;
                        if lcd > 24 {
                            assert_eq!(s.assemble(a, Op::Div, b).unwrap_err(), ERR_LCD);
                            continue;
                        }
                        let Ok(m_id) = s.assemble(a, Op::Div, b) else { continue };
                        let mut initial = s.cell(a).unwrap().globs.clone();
                        initial.extend(&s.cell(b).unwrap().globs);
                        let script = s.evaluate(m_id).unwrap();
                        let out = simulate(&initial, &script).unwrap();
                        let cell = s.cell(m_id).unwrap();
                        assert_eq!(sorted(out.result), sorted(cell.globs.clone()));
                        let want = q(n, u64::from(p)).checked_mul(Q { num: i64::from(k), den: m as u64 }).unwrap();
                        assert_eq!(cell.value, Poly::from(want), "{n}/{p} ÷ {m}/{k}");
                        assert_eq!(Poly::from(total(&cell.globs)), cell.value);
                    }
                }
            }
        }
    }

    #[test]
    fn multiplication_by_a_fraction() {
        let mut s = frac();
        let (a, b) = (s.create_cell(3, 0.0, 0.0).unwrap(), pieces(&mut s, 1, 2));
        let (m, _) = run(&mut s, a, Op::Mul, b);
        assert_eq!(sizes(&s, m), vec![(2, Sign::Pos); 3]);
        assert_eq!(s.cell(m).unwrap().label(), "3 × 1/2 = 3/2 = 1 e 1/2");

        let (a, b) = (pieces(&mut s, 3, 4), pieces(&mut s, 5, 3));
        let (m, _) = run(&mut s, a, Op::Mul, b);
        assert_eq!(sizes(&s, m), vec![(12, Sign::Pos); 15]);
        assert_eq!(s.cell(m).unwrap().label(), "3/4 × 5/3 = 15/12 = 1 e 3/12");
        assert_eq!(s.cell(m).unwrap().value, Poly::from(q(5, 4)));
        transform(&mut s, m, |s| s.simplify(m));
        assert_eq!(s.cell(m).unwrap().label(), "3/4 × 5/3 = 15/12 = 1 e 3/12", "Simplificar não muda o rótulo");

        let (a, b) = (pieces(&mut s, 1, 2), pieces(&mut s, 1, 3));
        let (m, _) = run(&mut s, a, Op::Mul, b);
        assert_eq!(sizes(&s, m), vec![(6, Sign::Pos)]);

        let (a, b) = (pieces(&mut s, 3, 4), pieces(&mut s, 2, 3));
        let (m, _) = run(&mut s, a, Op::Mul, b);
        assert_eq!(sizes(&s, m), vec![(12, Sign::Pos); 6]);
        assert_eq!(s.cell(m).unwrap().value, Poly::from(q(1, 2)));

        // 1½ × ½: o inteiro vira um meio e o meio, um quarto.
        let a = pieces(&mut s, 3, 2);
        s.coarsen(a).unwrap();
        let b = pieces(&mut s, 1, 2);
        let (m, _) = run(&mut s, a, Op::Mul, b);
        assert_eq!(sizes(&s, m), vec![(2, Sign::Pos), (4, Sign::Pos)]);

        // Vermelho vezes fração.
        let (a, b) = (pieces(&mut s, 1, 2), s.create_cell(1, 0.0, 0.0).unwrap());
        let neg = s.assemble_neg(b).unwrap();
        s.evaluate(neg).unwrap();
        let (m, _) = run(&mut s, a, Op::Mul, neg);
        assert_eq!(sizes(&s, m), vec![(2, Sign::Neg)]);
    }

    #[test]
    fn simulator_rejects_bad_piece_steps() {
        let g = |id: u64, sign: Sign, parts: u8| Glob {
            id: GlobId(id),
            sign,
            degree: 0,
            parts,
        };
        let collapse = |ids: &[u64]| Step::Collapse {
            mother: CellId(99),
            result: ids.iter().map(|&i| GlobId(i)).collect(),
        };
        let refine = |created: &[u64], parts| Step::Refine {
            globs: vec![GlobId(1)],
            created: vec![created.iter().map(|&i| GlobId(i)).collect()],
            parts,
            label: None,
            caption: None,
        };
        let half = [g(1, Sign::Pos, 2)];
        assert!(simulate(&half, &vec![vec![refine(&[2, 3, 4], 6)], vec![collapse(&[2, 3, 4])]]).is_ok());
        assert!(simulate(&half, &vec![vec![refine(&[2, 3], 6)], vec![collapse(&[2, 3])]]).is_err());
        assert!(simulate(&half, &vec![vec![refine(&[2, 3, 4], 3)], vec![collapse(&[2, 3, 4])]]).is_err());

        let join = |pieces: &[u64]| Step::Coarsen {
            groups: vec![(pieces.iter().map(|&i| GlobId(i)).collect(), GlobId(9))],
        };
        let mixed = [g(1, Sign::Pos, 2), g(2, Sign::Pos, 3)];
        assert!(simulate(&mixed, &vec![vec![join(&[1, 2])], vec![collapse(&[9])]]).is_err());
        let signs = [g(1, Sign::Pos, 2), g(2, Sign::Neg, 2)];
        assert!(simulate(&signs, &vec![vec![join(&[1, 2])], vec![collapse(&[9])]]).is_err());
        let two = [g(1, Sign::Pos, 2), g(2, Sign::Pos, 2)];
        assert!(simulate(&two, &vec![vec![join(&[1, 2])], vec![collapse(&[9])]]).is_ok());
        let quarters = [g(1, Sign::Pos, 4), g(2, Sign::Pos, 4), g(3, Sign::Pos, 4)];
        assert!(simulate(&quarters, &vec![vec![join(&[1, 2, 3])], vec![collapse(&[9])]]).is_err());
        let fourths2 = &quarters[..2];
        let out = simulate(fourths2, &vec![vec![join(&[1, 2])], vec![collapse(&[9])]]).unwrap();
        assert_eq!(out.result[0].parts, 2);

        // Clone por fração: cópia menor que 1/24 não vale.
        let clone = Step::Clone {
            trigger: GlobId(2),
            source: vec![GlobId(1)],
            created: vec![GlobId(3)],
        };
        let small = [g(1, Sign::Pos, 4), g(2, Sign::Pos, 8)];
        assert!(simulate(&small, &vec![vec![clone.clone()], vec![collapse(&[1, 2, 3])]]).is_err());
        let fine = [g(1, Sign::Pos, 4), g(2, Sign::Pos, 3)];
        let out = simulate(&fine, &vec![vec![clone], vec![collapse(&[1, 2, 3])]]).unwrap();
        assert_eq!(out.result[2].parts, 12);

        let pair = Step::Annihilate {
            pairs: vec![(GlobId(1), GlobId(2))],
        };
        let sizes = [g(1, Sign::Pos, 2), g(2, Sign::Neg, 4)];
        assert!(simulate(&sizes, &vec![vec![pair], vec![collapse(&[])]]).is_err());
    }
}
