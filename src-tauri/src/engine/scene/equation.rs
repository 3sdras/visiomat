//! Balança (ESPEC-v2 §8): dois lados, a mesma operação dos dois lados, veredito e Conferir.

use super::*;

pub const ERR_EQ_OP: &str = "na balança: só + − × ÷";
pub const ERR_EQ_ZERO: &str = "multiplicar por 0 apaga a equação";
pub const ERR_EQ_BUSY: &str = "termine a conta da balança com = ou Esc";
pub const ERR_NOT_SOLVED: &str = "a balança ainda não está resolvida";

/// Balança: `left` e `right` são células (compactas, ou mães montadas durante uma operação).
#[derive(Clone, Debug, PartialEq)]
pub struct Equation {
    pub id: CellId,
    pub left: CellId,
    pub right: CellId,
    pub x: f64,
    pub y: f64,
    /// Lados como estavam ao montar a balança: Conferir substitui x neles.
    pub original: [Cell; 2],
    /// Balança criada por Conferir: o valor de x que está sendo conferido.
    pub checked: Option<Q>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Um lado é x e o outro só pontos.
    Solved(Q),
    /// Conferência terminada com os dois lados iguais.
    Checked(Q),
    /// Sem caixas e lados iguais.
    Every,
    /// Sem caixas e lados diferentes.
    Nothing,
}

impl Verdict {
    pub fn status(&self) -> Status {
        let (level, message) = match self {
            Verdict::Solved(n) => (Level::Ok, format!("x = {n}")),
            Verdict::Checked(n) => (Level::Ok, format!("x = {n} confere")),
            Verdict::Every => (Level::Ok, "toda x serve".to_string()),
            Verdict::Nothing => (Level::Warning, "nenhum x serve".to_string()),
        };
        Status { level, message }
    }
}

impl Scene {
    pub fn equation(&self, id: CellId) -> Option<&Equation> {
        self.equations.get(&id)
    }

    pub fn equations(&self) -> impl Iterator<Item = &Equation> {
        self.equations.values()
    }

    /// A e B viram os lados de uma balança nova, no lugar de A.
    pub fn assemble_equation(&mut self, a: CellId, b: CellId) -> Result<CellId, String> {
        if !self.module.has_boxes() {
            return Err(ops::ERR_MODULE.into());
        }
        if a == b {
            return Err(ERR_SAME_CELL.into());
        }
        let (ca, cb) = (self.operand(a)?.clone(), self.operand(b)?.clone());
        let id = self.new_cell_id();
        let (x, y) = (ca.x, ca.y);
        self.equations.insert(
            id,
            Equation {
                id,
                left: a,
                right: b,
                x,
                y,
                original: [ca, cb],
                checked: None,
            },
        );
        Ok(id)
    }

    /// `lado op c` dos dois lados: c entra no esquerdo e uma cópia dela no direito.
    pub(super) fn assemble_sides(&mut self, eq: CellId, op: Op, c: CellId) -> Result<CellId, String> {
        if !matches!(op, Op::Add | Op::Sub | Op::Mul | Op::Div) {
            return Err(ERR_EQ_OP.into());
        }
        let (l, r) = {
            let e = &self.equations[&eq];
            (e.left, e.right)
        };
        if self.is_assembled(l) || self.is_assembled(r) {
            return Err(ERR_EQ_BUSY.into());
        }
        let cc = self.operand(c)?.clone();
        if op == Op::Mul && cc.value == Poly::default() {
            return Err(ERR_EQ_ZERO.into());
        }
        for side in [l, r] {
            let out = ops::compute(self.module, op, &self.cells[&side].value, &cc.value).map_err(|e| {
                if e == ops::ERR_DIV_REMAINDER {
                    ops::ERR_DIV_UNEVEN.to_string()
                } else {
                    e
                }
            })?;
            if out.remainder.is_some() {
                return Err(ops::ERR_DIV_UNEVEN.into());
            }
        }
        let c2 = self.copy_cell(&cc);
        let lm = self.mother_over(op, l, c);
        let rm = self.mother_over(op, r, c2);
        let e = self.equations.get_mut(&eq).expect("balança verificada acima");
        (e.left, e.right) = (lm, rm);
        Ok(eq)
    }

    /// Esc antes do `=`: os lados voltam e c volta à cena; a cópia some.
    pub(super) fn cancel_sides(&mut self, eq: CellId) -> Result<(), String> {
        let (lm, rm) = {
            let e = &self.equations[&eq];
            (e.left, e.right)
        };
        let (Ok((_, lk)), Ok((_, rk))) = (self.assembled(lm), self.assembled(rm)) else {
            return Err(ERR_NOT_ASSEMBLED.into());
        };
        self.cells.remove(&lm);
        self.cells.remove(&rm);
        self.cells.remove(&rk[1]);
        let e = self.equations.get_mut(&eq).expect("balança verificada acima");
        (e.left, e.right) = (lk[0], rk[0]);
        Ok(())
    }

    /// Avalia os lados montados; tudo ou nada. Devolve (lado, roteiro) na ordem esquerdo, direito.
    pub fn evaluate_equation(&mut self, eq: CellId) -> Result<Vec<(CellId, Script)>, String> {
        let e = self.equations.get(&eq).ok_or(ERR_NO_CELL)?;
        let sides: Vec<CellId> = [e.left, e.right]
            .into_iter()
            .filter(|&s| self.is_assembled(s))
            .collect();
        if sides.is_empty() {
            return Err(ERR_NOT_ASSEMBLED.into());
        }
        let saved = self.clone();
        let mut out = Vec::new();
        for side in sides {
            match self.evaluate(side) {
                Ok(script) => out.push((side, script)),
                Err(err) => {
                    *self = saved;
                    return Err(err);
                }
            }
        }
        Ok(out)
    }

    /// Veredito da balança; nenhum enquanto um lado estiver montado.
    pub fn verdict(&self, eq: CellId) -> Option<Verdict> {
        let e = self.equations.get(&eq)?;
        if self.is_assembled(e.left) || self.is_assembled(e.right) {
            return None;
        }
        let (l, r) = (&self.cells[&e.left].value, &self.cells[&e.right].value);
        if let Some(n) = e.checked {
            return (l == r).then_some(Verdict::Checked(n));
        }
        let x = Poly::x();
        match (l.as_constant(), r.as_constant()) {
            (Some(a), Some(b)) if a == b => Some(Verdict::Every),
            (Some(_), Some(_)) => Some(Verdict::Nothing),
            (None, Some(b)) if *l == x => Some(Verdict::Solved(b)),
            (Some(a), None) if *r == x => Some(Verdict::Solved(a)),
            _ => None,
        }
    }

    /// Conferir: balança nova com cópias dos lados originais, cada lado com caixas montado como
    /// `[x = n]`. O front avalia em seguida (`evaluate_equation`).
    pub fn check_equation(&mut self, eq: CellId) -> Result<CellId, String> {
        let Some(Verdict::Solved(n)) = self.verdict(eq) else {
            return Err(ERR_NOT_SOLVED.into());
        };
        let e = self.equations[&eq].clone();
        for side in &e.original {
            if side.value.has_boxes() {
                ops::compute(self.module, Op::Subst, &side.value, &n.into())?;
            }
        }
        let mut sides = Vec::new();
        let mut original = Vec::new();
        for side in &e.original {
            let copy = self.copy_cell(side);
            original.push(self.cells[&copy].clone());
            sides.push(if side.value.has_boxes() {
                let value = self.create_cell(n.num, e.x, e.y)?;
                self.mother_over(Op::Subst, copy, value)
            } else {
                copy
            });
        }
        let id = self.new_cell_id();
        let original: [Cell; 2] = original.try_into().expect("dois lados");
        self.equations.insert(
            id,
            Equation {
                id,
                left: sides[0],
                right: sides[1],
                x: e.x,
                y: e.y,
                original,
                checked: Some(n),
            },
        );
        Ok(id)
    }

    /// Pílula da balança: valores dos lados; um lado montado mostra a operação.
    pub fn equation_label(&self, eq: CellId) -> String {
        let e = &self.equations[&eq];
        format!("{} = {}", self.side_text(e.left), self.side_text(e.right))
    }

    fn side_text(&self, id: CellId) -> String {
        let cell = &self.cells[&id];
        let CellState::Assembled {
            op: Some(op),
            children,
        } = &cell.state
        else {
            return cell.value.to_string();
        };
        let (a, b) = (&self.cells[&children[0]].value, &self.cells[&children[1]].value);
        if *op == Op::Subst {
            return format!("{a} [x = {b}]");
        }
        format!("{} {} {}", wrap(a, *op, false), op.symbol(), wrap(b, *op, true))
    }

    /// O id é um lado (não montado) de alguma balança.
    pub(super) fn is_side(&self, id: CellId) -> bool {
        !self.is_assembled(id)
            && self
                .equations
                .values()
                .any(|e| e.left == id || e.right == id)
    }

    pub(super) fn is_assembled(&self, id: CellId) -> bool {
        matches!(
            self.cells.get(&id).map(|c| &c.state),
            Some(CellState::Assembled { .. })
        )
    }

    /// Mãe montada `a op b` no lugar de `a`.
    pub(super) fn mother_over(&mut self, op: Op, a: CellId, b: CellId) -> CellId {
        let (ca, cb) = (&self.cells[&a], &self.cells[&b]);
        let expr = compose(Some(op), ca, Some(cb));
        let (x, y) = (ca.x, ca.y);
        self.insert_mother(Some(op), vec![a, b], expr, Poly::default(), x, y)
    }

    /// Cópia com id e glóbulos novos; a história vai junto.
    fn copy_cell(&mut self, cell: &Cell) -> CellId {
        let id = self.new_cell_id();
        let mut copy = cell.clone();
        copy.id = id;
        for g in &mut copy.globs {
            g.id = ops::new_glob_id(&mut self.next_glob);
        }
        self.cells.insert(id, copy);
        id
    }
}

/// Valor como operando na pílula: parênteses em soma dentro de × e ÷, à direita de −, e em
/// número negativo à direita.
fn wrap(p: &Poly, op: Op, right: bool) -> String {
    let s = p.to_string();
    let many = p.terms().count() > 1;
    let wrap = if many {
        matches!(op, Op::Mul | Op::Div) || (op == Op::Sub && right)
    } else {
        right && s.starts_with('−')
    };
    if wrap { format!("({s})") } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::simulate::simulate;

    fn algebra() -> Scene {
        Scene::new(Module::Algebra)
    }

    fn num(s: &mut Scene, v: i64) -> CellId {
        s.create_cell(v, 0.0, 0.0).unwrap()
    }

    /// a·x + b, montado com as próprias operações da cena.
    fn linear(s: &mut Scene, a: i64, b: i64) -> CellId {
        let x = s.create_var(0.0, 0.0).unwrap();
        let k = num(s, a);
        let m = s.assemble(k, Op::Mul, x).unwrap();
        s.evaluate(m).unwrap();
        if b == 0 {
            return m;
        }
        let n = num(s, b);
        let sum = s.assemble(m, Op::Add, n).unwrap();
        s.evaluate(sum).unwrap();
        sum
    }

    fn balance(s: &mut Scene, l: CellId, r: CellId) -> CellId {
        s.assemble_equation(l, r).unwrap()
    }

    fn sides(s: &Scene, eq: CellId) -> (CellId, CellId) {
        let e = s.equation(eq).unwrap();
        (e.left, e.right)
    }

    /// Glóbulos dos filhos da mãe montada (estado inicial do roteiro).
    fn initial(s: &Scene, mother: CellId) -> Vec<Glob> {
        let CellState::Assembled { children, .. } = &s.cell(mother).unwrap().state else {
            panic!("lado deveria estar montado");
        };
        children
            .iter()
            .flat_map(|c| s.cell(*c).unwrap().globs.clone())
            .collect()
    }

    /// Monta `op v` dos dois lados, avalia e simula o roteiro de cada lado.
    fn both(s: &mut Scene, eq: CellId, op: Op, v: i64) {
        let c = num(s, v);
        s.assemble(eq, op, c).unwrap();
        assert!(s.top_level().contains(&eq) && !s.top_level().contains(&c));
        assert_eq!(s.verdict(eq), None, "sem veredito durante a montagem");
        let (l, r) = sides(s, eq);
        let starts = [initial(s, l), initial(s, r)];
        let scripts = s.evaluate_equation(eq).unwrap();
        assert_eq!(scripts.iter().map(|(m, _)| *m).collect::<Vec<_>>(), vec![l, r]);
        for ((side, script), start) in scripts.iter().zip(starts) {
            let out = simulate(&start, script).unwrap();
            let mut got = out.result;
            let mut want = s.cell(*side).unwrap().globs.clone();
            got.sort_by_key(|g| g.id);
            want.sort_by_key(|g| g.id);
            assert_eq!(got, want);
        }
    }

    fn value(s: &Scene, id: CellId) -> String {
        s.cell(id).unwrap().value.to_string()
    }

    #[test]
    fn solving_two_x_plus_six_equals_fourteen() {
        let mut s = algebra();
        let l = linear(&mut s, 2, 6);
        let r = num(&mut s, 14);
        let eq = balance(&mut s, l, r);
        assert_eq!(s.top_level(), vec![eq]);
        assert_eq!(s.equation_label(eq), "2x + 6 = 14");
        assert_eq!(s.verdict(eq), None);
        assert_eq!(s.status().message, "");

        let six = num(&mut s, 6);
        s.assemble(eq, Op::Sub, six).unwrap();
        assert_eq!(s.equation_label(eq), "2x + 6 − 6 = 14 − 6");
        s.cancel_assembly(eq).unwrap();
        assert_eq!(sides(&s, eq), (l, r));
        assert_eq!(s.top_level(), vec![six, eq]);
        s.delete_cells(&[six]).unwrap();

        both(&mut s, eq, Op::Sub, 6);
        assert_eq!(s.equation_label(eq), "2x = 8");
        both(&mut s, eq, Op::Div, 2);
        assert_eq!(s.equation_label(eq), "x = 4");
        assert_eq!(s.verdict(eq), Some(Verdict::Solved(Q::int(4))));
        assert_eq!(s.status(), Verdict::Solved(Q::int(4)).status());
        assert_eq!(s.status().message, "x = 4");

        // Um lado abre a sua história.
        let (left, _) = sides(&s, eq);
        let opened = s.open(&[left]).unwrap();
        assert_eq!(opened.children.len(), 2);
        assert_eq!(opened.children[0].value.to_string(), "2x");

        let check = s.check_equation(eq).unwrap();
        assert_eq!(s.equation_label(check), "2x + 6 [x = 4] = 14");
        let (cl, cr) = sides(&s, check);
        let start = initial(&s, cl);
        let scripts = s.evaluate_equation(check).unwrap();
        assert_eq!(scripts.len(), 1, "o lado sem caixas entra como está");
        assert_eq!(scripts[0].0, cl);
        simulate(&start, &scripts[0].1).unwrap();
        assert_eq!((value(&s, cl), value(&s, cr)), ("14".into(), "14".into()));
        assert_eq!(s.verdict(check), Some(Verdict::Checked(Q::int(4))));
        assert_eq!(s.verdict(check).unwrap().status().message, "x = 4 confere");
        assert_eq!(s.status().level, Level::Warning, "duas balanças na cena");
        assert_eq!(s.check_equation(check), Err(ERR_NOT_SOLVED.to_string()));
    }

    #[test]
    fn x_on_both_sides_and_on_the_right() {
        let mut s = algebra();
        let l = linear(&mut s, 3, 2);
        let r = linear(&mut s, 1, 10);
        let eq = balance(&mut s, l, r);
        assert_eq!(s.equation_label(eq), "3x + 2 = x + 10");
        let x = s.create_var(0.0, 0.0).unwrap();
        s.assemble(eq, Op::Sub, x).unwrap();
        assert_eq!(s.equation_label(eq), "3x + 2 − x = x + 10 − x");
        s.evaluate_equation(eq).unwrap();
        both(&mut s, eq, Op::Sub, 2);
        both(&mut s, eq, Op::Div, 2);
        assert_eq!(s.verdict(eq), Some(Verdict::Solved(Q::int(4))));

        // 4 = x também está resolvida; Conferir abre caixas dos dois lados.
        let mut s = algebra();
        let l = num(&mut s, -3);
        let r = s.create_var(0.0, 0.0).unwrap();
        let eq = balance(&mut s, l, r);
        assert_eq!(s.verdict(eq), Some(Verdict::Solved(Q::int(-3))));
        let check = s.check_equation(eq).unwrap();
        assert_eq!(s.equation_label(check), "−3 = x [x = −3]");
        s.evaluate_equation(check).unwrap();
        assert_eq!(s.verdict(check), Some(Verdict::Checked(Q::int(-3))));
    }

    #[test]
    fn special_cases_and_degree_two() {
        let mut s = algebra();
        let l = linear(&mut s, 1, 1);
        let r = linear(&mut s, 1, 3);
        let eq = balance(&mut s, l, r);
        assert_eq!(s.verdict(eq), None);
        let x = s.create_var(0.0, 0.0).unwrap();
        s.assemble(eq, Op::Sub, x).unwrap();
        s.evaluate_equation(eq).unwrap();
        assert_eq!(s.equation_label(eq), "1 = 3");
        assert_eq!(s.verdict(eq), Some(Verdict::Nothing));
        assert_eq!(s.status().message, "nenhum x serve");
        assert_eq!(s.status().level, Level::Warning);

        let mut s = algebra();
        let l = linear(&mut s, 2, 0);
        let r = linear(&mut s, 2, 0);
        let eq = balance(&mut s, l, r);
        let x = s.create_var(0.0, 0.0).unwrap();
        let two = num(&mut s, 2);
        let tx = s.assemble(two, Op::Mul, x).unwrap();
        s.evaluate(tx).unwrap();
        s.assemble(eq, Op::Sub, tx).unwrap();
        s.evaluate_equation(eq).unwrap();
        assert_eq!(s.equation_label(eq), "0 = 0");
        assert_eq!(s.verdict(eq), Some(Verdict::Every));
        assert_eq!(s.status().message, "toda x serve");

        // Grau 2: opera, mas sem veredito.
        let mut s = algebra();
        let x = s.create_var(0.0, 0.0).unwrap();
        let r = num(&mut s, 9);
        let eq = balance(&mut s, x, r);
        let y = s.create_var(0.0, 0.0).unwrap();
        s.assemble(eq, Op::Mul, y).unwrap();
        assert_eq!(s.equation_label(eq), "x × x = 9 × x");
        s.evaluate_equation(eq).unwrap();
        assert_eq!(s.equation_label(eq), "x² = 9x");
        assert_eq!(s.verdict(eq), None);
    }

    #[test]
    fn rule_errors_leave_scene_unchanged() {
        let mut s = algebra();
        let l = linear(&mut s, 2, 0);
        let r = num(&mut s, 7);
        let eq = balance(&mut s, l, r);
        let (zero, two, minus) = (num(&mut s, 0), num(&mut s, 2), num(&mut s, -2));
        let x = s.create_var(0.0, 0.0).unwrap();
        let cases = [
            (Op::Mul, zero, ERR_EQ_ZERO),
            (Op::Div, two, ops::ERR_DIV_UNEVEN),
            (Op::Div, minus, ops::ERR_DIV_POSITIVE),
            (Op::Div, x, ops::ERR_DIV_BY_NUMBER),
            (Op::Pow, two, ERR_EQ_OP),
            (Op::Subst, two, ERR_EQ_OP),
            (Op::Add, eq, ERR_NOT_OPERAND),
        ];
        for (op, c, msg) in cases {
            let before = s.clone();
            assert_eq!(s.assemble(eq, op, c), Err(msg.to_string()), "{op:?}");
            assert_eq!(s, before);
        }
        let before = s.clone();
        assert_eq!(s.assemble_neg(eq), Err(ERR_EQ_OP.to_string()));
        assert_eq!(s.assemble(two, Op::Add, eq), Err(ERR_NOT_OPERAND.to_string()));
        assert_eq!(s.assemble_equation(eq, two), Err(ERR_NOT_OPERAND.to_string()));
        assert_eq!(s.check_equation(eq), Err(ERR_NOT_SOLVED.to_string()));
        assert_eq!(s, before);

        // −2x = −7 (÷ 2): o lado negativo também não reparte igualmente.
        let mut s = algebra();
        let l = linear(&mut s, -2, 0);
        let r = num(&mut s, -7);
        let eq = balance(&mut s, l, r);
        let two = num(&mut s, 2);
        assert_eq!(s.assemble(eq, Op::Div, two), Err(ops::ERR_DIV_UNEVEN.to_string()));

        // Montada: outra operação espera o = ou o Esc.
        let one = num(&mut s, 1);
        s.assemble(eq, Op::Add, one).unwrap();
        let three = num(&mut s, 3);
        assert_eq!(s.assemble(eq, Op::Add, three), Err(ERR_EQ_BUSY.to_string()));
    }

    #[test]
    fn only_in_algebra_and_delete_takes_the_sides() {
        let mut s = Scene::default();
        let (a, b) = (num(&mut s, 1), num(&mut s, 2));
        assert_eq!(s.assemble_equation(a, b), Err(ops::ERR_MODULE.to_string()));

        let mut s = algebra();
        let (a, b, c) = (num(&mut s, 1), num(&mut s, 2), num(&mut s, 5));
        assert_eq!(s.assemble_equation(a, a), Err(ERR_SAME_CELL.to_string()));
        let eq = balance(&mut s, a, b);
        assert_eq!(s.move_cell(a, 1.0, 1.0), Err(ERR_NOT_TOP.to_string()));
        s.move_cell(eq, 30.0, 40.0).unwrap();
        assert_eq!((s.equation(eq).unwrap().x, s.equation(eq).unwrap().y), (30.0, 40.0));
        s.assemble(eq, Op::Add, c).unwrap();
        s.delete_cells(&[eq]).unwrap();
        assert!(s.top_level().is_empty());
        assert_eq!(s.cells().count(), 0);
        assert_eq!(s.equations().count(), 0);
    }
}
