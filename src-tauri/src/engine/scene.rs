use std::collections::{BTreeMap, BTreeSet};

use super::cell::{Cell, CellId, CellState, Glob, History, REMAINDER_TAG, Sign, compose};
use super::expr::{Expr, Op};
use super::ops::{self, Module};
use super::poly::Poly;
use super::q::Q;
use super::script::{Script, Step};

mod equation;
mod fractions;
mod mystery;

pub use equation::{Equation, Verdict};
pub use mystery::{Game, Guess};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Ok,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub level: Level,
    pub message: String,
}

const ERR_NO_CELL: &str = "célula inexistente";
const ERR_NOT_OPERAND: &str = "só células soltas ou compactas podem ser operandos";
const ERR_SAME_CELL: &str = "escolha duas células diferentes";
const ERR_NOT_ASSEMBLED: &str = "essa célula não está montada";
const ERR_NOT_TOP: &str = "só itens de nível superior podem ser movidos ou apagados";
const ERR_NO_HISTORY: &str = "essa célula não tem história";
const ERR_BAD_PATH: &str = "caminho inválido";
pub const ERR_GROUP_DEPTH: &str = "no máximo três níveis: ( ), [ ] e { }";
pub const ERR_GROUP_REMAINDER: &str = "dentro de parênteses a divisão tem que ser exata";

/// Célula aberta (ESPEC §5): a mãe como estava montada, os filhos e o roteiro da reação.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened {
    pub mother: Cell,
    pub children: Vec<Cell>,
    pub script: Script,
    /// Valor de x neste histórico (ESPEC-v2 §7): a substituição mais interna do caminho aberto.
    pub known: Option<Known>,
}

/// O que há dentro de cada caixa quando x é conhecido: `count` itens de um grau abaixo, com o
/// sinal da caixa trocado se `flip` (x negativo).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub label: String,
    pub count: u64,
    pub flip: bool,
}

/// x = n, se `cell` foi avaliada por uma substituição.
fn known_of(cell: &Cell) -> Option<Known> {
    let CellState::Evaluated { history } = &cell.state else {
        return None;
    };
    let (Some(Op::Subst), [_, b]) = (history.op, &history.children[..]) else {
        return None;
    };
    let n = b.value.coef(0).num;
    Some(Known {
        label: format!("x = {}", b.value),
        count: n.unsigned_abs(),
        flip: n < 0,
    })
}

/// Estado canônico da cena. Violação de regra volta como `Err(mensagem)` com a cena
/// inalterada; a camada Tauri (M2) converte isso em `Status` de erro.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    module: Module,
    cells: BTreeMap<CellId, Cell>,
    /// Balanças (ESPEC-v2 §8): itens de nível superior com dois lados; ids no mesmo espaço das células.
    equations: BTreeMap<CellId, Equation>,
    /// Placar e rodada do módulo Caixa-mistério (ESPEC-v2 §9).
    game: Game,
    next_cell: u64,
    next_glob: u64,
}

impl Scene {
    /// Cena vazia de um módulo (ESPEC-v2 §2). `Scene::default()` é o módulo Inteiros.
    pub fn new(module: Module) -> Scene {
        Scene {
            module,
            ..Scene::default()
        }
    }

    pub fn module(&self) -> Module {
        self.module
    }

    pub fn cell(&self, id: CellId) -> Option<&Cell> {
        self.cells.get(&id)
    }

    /// Todas as células da cena (incluindo filhos de mães montadas), em ordem de id.
    pub fn cells(&self) -> impl Iterator<Item = &Cell> {
        self.cells.values()
    }

    /// Itens de nível superior: células fora de mães montadas e de balanças, depois as balanças.
    pub fn top_level(&self) -> Vec<CellId> {
        let inner: BTreeSet<CellId> = self
            .cells
            .values()
            .filter_map(|c| match &c.state {
                CellState::Assembled { children, .. } => Some(children.iter().copied()),
                _ => None,
            })
            .flatten()
            .chain(self.equations.values().flat_map(|e| [e.left, e.right]))
            .collect();
        self.cells
            .keys()
            .copied()
            .filter(|id| !inner.contains(id))
            .chain(self.equations.keys().copied())
            .collect()
    }

    /// Status sem erro (ESPEC §6); uma balança sozinha na cena mostra o seu veredito (ESPEC-v2 §8).
    pub fn status(&self) -> Status {
        let top = self.top_level();
        if top.len() >= 2 {
            return Status {
                level: Level::Warning,
                message: format!("{} valores soltos: não formam uma única expressão", top.len()),
            };
        }
        if let [id] = top[..]
            && let Some(v) = self.verdict(id)
        {
            return v.status();
        }
        Status {
            level: Level::Ok,
            message: String::new(),
        }
    }

    pub fn create_cell(&mut self, value: i64, x: f64, y: f64) -> Result<CellId, String> {
        let value = ops::check_limit(Q::int(value))?;
        let sign = if value.is_negative() {
            Sign::Neg
        } else {
            Sign::Pos
        };
        let globs = (0..value.num.unsigned_abs())
            .map(|_| Glob {
                id: ops::new_glob_id(&mut self.next_glob),
                sign,
                degree: 0,
                parts: 1,
            })
            .collect();
        let id = self.new_cell_id();
        let state = CellState::Loose;
        let cell = Cell {
            id,
            value: value.into(),
            expr: Expr::Lit(value),
            globs,
            x,
            y,
            state,
            tag: None,
        };
        self.cells.insert(id, cell);
        Ok(id)
    }

    /// Célula com uma caixa: x (ESPEC-v2 §6).
    pub fn create_var(&mut self, x: f64, y: f64) -> Result<CellId, String> {
        if !self.module.has_boxes() {
            return Err(ops::ERR_MODULE.into());
        }
        let glob = Glob {
            id: ops::new_glob_id(&mut self.next_glob),
            sign: Sign::Pos,
            degree: 1,
            parts: 1,
        };
        let id = self.new_cell_id();
        let cell = Cell {
            id,
            value: Poly::x(),
            expr: Expr::Var,
            globs: vec![glob],
            x,
            y,
            state: CellState::Loose,
            tag: None,
        };
        self.cells.insert(id, cell);
        Ok(id)
    }

    pub fn move_cell(&mut self, id: CellId, x: f64, y: f64) -> Result<(), String> {
        self.require_top_level(id)?;
        if let Some(cell) = self.cells.get_mut(&id) {
            (cell.x, cell.y) = (x, y);
        }
        if let Some(e) = self.equations.get_mut(&id) {
            (e.x, e.y) = (x, y);
        }
        Ok(())
    }

    /// Apaga itens de nível superior; uma mãe montada leva os filhos junto.
    pub fn delete_cells(&mut self, ids: &[CellId]) -> Result<(), String> {
        for &id in ids {
            self.require_top_level(id)?;
        }
        for id in ids {
            if let Some(e) = self.equations.remove(id) {
                self.remove_tree(e.left);
                self.remove_tree(e.right);
            }
            self.remove_tree(*id);
        }
        Ok(())
    }

    /// Remove a célula e, se for mãe montada, os filhos.
    fn remove_tree(&mut self, id: CellId) {
        if let Some(cell) = self.cells.remove(&id)
            && let CellState::Assembled { children, .. } = cell.state
        {
            for child in children {
                self.remove_tree(child);
            }
        }
    }

    /// `a` pode ser uma balança: monta a mesma operação nos dois lados (ESPEC-v2 §8).
    pub fn assemble(&mut self, a: CellId, op: Op, b: CellId) -> Result<CellId, String> {
        if self.equations.contains_key(&a) {
            return self.assemble_sides(a, op, b);
        }
        if a == b {
            return Err(ERR_SAME_CELL.into());
        }
        let (ca, cb) = (self.term(a)?, self.term(b)?);
        self.check_pieces(op, ca, cb)?;
        // O valor previsto fica guardado na mãe: um grupo é conferido ao fechar (ESPEC-v3 §2).
        let value = ops::compute(self.module, op, &ca.value, &cb.value)?.value;
        let expr = compose(Some(op), ca, Some(cb));
        let (x, y) = (ca.x, ca.y);
        Ok(self.insert_mother(Some(op), vec![a, b], expr, value, x, y))
    }

    /// `a²`, `a³` (ESPEC-v3 §3): o expoente nasce como célula e a potência fica montada.
    pub fn assemble_power(&mut self, a: CellId, n: i64) -> Result<CellId, String> {
        if self.equations.contains_key(&a) {
            return Err(equation::ERR_EQ_OP.into());
        }
        let (x, y) = {
            let ca = self.term(a)?;
            (ca.x, ca.y)
        };
        let saved = self.clone();
        let exp = self.create_cell(n, x, y)?;
        self.assemble(a, Op::Pow, exp).inspect_err(|_| *self = saved)
    }

    /// `)`: a mãe montada vira um grupo, operando de outra conta (ESPEC-v3 §2).
    pub fn group(&mut self, mother: CellId) -> Result<(), String> {
        if self.module == Module::Fractions {
            return Err(ops::ERR_MODULE.into());
        }
        self.require_top_level(mother)?;
        let (op, children) = self.assembled(mother)?;
        let cell = &self.cells[&mother];
        if matches!(cell.expr, Expr::Group(_)) {
            return Ok(());
        }
        if cell.expr.groups() >= 3 {
            return Err(ERR_GROUP_DEPTH.into());
        }
        if let (Some(Op::Div), [a, b]) = (op, &children[..]) {
            let (a, b) = (&self.cells[a].value, &self.cells[b].value);
            if ops::compute(self.module, Op::Div, a, b)?.remainder.is_some() {
                return Err(ERR_GROUP_REMAINDER.into());
            }
        }
        let cell = self.cells.get_mut(&mother).expect("mãe verificada acima");
        cell.expr = Expr::Group(Box::new(cell.expr.clone()));
        Ok(())
    }

    pub fn assemble_neg(&mut self, a: CellId) -> Result<CellId, String> {
        if self.equations.contains_key(&a) {
            return Err(equation::ERR_EQ_OP.into());
        }
        let ca = self.term(a)?;
        let expr = compose(None, ca, None);
        let value = ca.value.neg();
        let (x, y) = (ca.x, ca.y);
        Ok(self.insert_mother(None, vec![a], expr, value, x, y))
    }

    /// Desfaz a mãe e os grupos dentro dela; as células voltam a ser itens de nível superior.
    pub fn cancel_assembly(&mut self, mother: CellId) -> Result<(), String> {
        if self.equations.contains_key(&mother) {
            return self.cancel_sides(mother);
        }
        self.assembled(mother)?;
        self.dissolve(mother);
        Ok(())
    }

    fn dissolve(&mut self, id: CellId) {
        if let Ok((_, children)) = self.assembled(id) {
            self.cells.remove(&id);
            for c in children {
                self.dissolve(c);
            }
        }
    }

    /// Sem contas montadas: um ponto de parada do histórico (ESPEC-v3 §4).
    pub fn settled(&self) -> bool {
        !self.cells.values().any(|c| matches!(c.state, CellState::Assembled { .. }))
    }

    /// Apagar tudo (ESPEC-v3 §4): some tudo o que está na cena.
    pub fn clear(&mut self) {
        let top = self.top_level();
        self.delete_cells(&top).expect("itens de nível superior");
    }

    /// Abre uma célula compacta sem alterar a cena. `path` começa num item de nível superior
    /// e desce pelos filhos guardados na história (abertura recursiva).
    pub fn open(&self, path: &[CellId]) -> Result<Opened, String> {
        let (&first, rest) = path.split_first().ok_or(ERR_BAD_PATH)?;
        // Um lado de balança também abre (a história daquele lado).
        if !self.is_side(first) {
            self.require_top_level(first)?;
        }
        let mut cell = &self.cells[&first];
        let mut known = known_of(cell);
        for id in rest {
            let CellState::Evaluated { history } = &cell.state else {
                return Err(ERR_BAD_PATH.into());
            };
            cell = history
                .children
                .iter()
                .find(|c| c.id == *id)
                .ok_or(ERR_BAD_PATH)?;
            known = known_of(cell).or(known);
        }
        let CellState::Evaluated { history } = &cell.state else {
            return Err(ERR_NO_HISTORY.into());
        };
        let expr = match &history.children[..] {
            [a] => compose(history.op, a, None),
            [a, b] => compose(history.op, a, Some(b)),
            _ => unreachable!("história com número de filhos incompatível com a operação"),
        };
        // A célula resto guarda a história da divisão, cuja mãe é o quociente.
        let id = match history.script.first().and_then(|p| p.first()) {
            Some(Step::Wrap { mother, .. }) => *mother,
            _ => cell.id,
        };
        let mother = Cell {
            id,
            value: cell.value.clone(),
            expr,
            globs: vec![],
            x: cell.x,
            y: cell.y,
            state: CellState::Assembled {
                op: history.op,
                children: history.children.iter().map(|c| c.id).collect(),
            },
            tag: None,
        };
        Ok(Opened {
            mother,
            children: history.children.clone(),
            script: history.script.clone(),
            known,
        })
    }

    /// `=` (ESPEC-v3 §2): avalia os grupos de dentro para fora e a mãe por último; tudo ou nada.
    /// Devolve, por nível, a mãe avaliada, o roteiro e a cena de antes dele.
    pub fn evaluate_nested(&mut self, mother: CellId) -> Result<Vec<(CellId, Script, Scene)>, String> {
        self.assembled(mother)?;
        let mut work = self.clone();
        let mut levels = vec![];
        for m in self.inside_out(mother) {
            let before = work.clone();
            let script = work.evaluate(m)?;
            levels.push((m, script, before));
        }
        *self = work;
        Ok(levels)
    }

    /// Mães montadas da árvore de `id`, de dentro para fora.
    fn inside_out(&self, id: CellId) -> Vec<CellId> {
        let Ok((_, children)) = self.assembled(id) else {
            return vec![];
        };
        let mut out: Vec<CellId> = children.iter().flat_map(|c| self.inside_out(*c)).collect();
        out.push(id);
        out
    }

    /// Avalia a mãe montada: ela vira compacta com o resultado e a história; os filhos saem
    /// da cena e ficam na história. Divisão com resto cria a célula resto.
    pub fn evaluate(&mut self, mother: CellId) -> Result<Script, String> {
        let (op, child_ids) = self.assembled(mother)?;
        let children: Vec<Cell> = child_ids.iter().map(|id| self.cells[id].clone()).collect();
        let (value, remainder, built) = match (op, &children[..]) {
            (None, [a]) => (a.value.neg(), None, ops::script_neg(mother, a)),
            (Some(op), [a, b]) => {
                let out = ops::compute(self.module, op, &a.value, &b.value)?;
                let rest = out.remainder.map(|_| self.new_cell_id());
                let built = match op {
                    Op::Add => ops::script_add(mother, a, b, false, &mut self.next_glob),
                    Op::Sub => ops::script_add(mother, a, b, true, &mut self.next_glob),
                    Op::Mul => ops::script_mul(mother, a, b, &mut self.next_glob),
                    // Divisor com peças: quantas vezes cabe; inteiro: repartir (ESPEC-v4 §6).
                    Op::Div if self.module == Module::Fractions && b.globs.iter().any(|g| g.parts > 1) => {
                        ops::script_measure(mother, a, b, &mut self.next_glob)?
                    }
                    Op::Div if self.module == Module::Fractions => {
                        ops::script_share(mother, a, b, &mut self.next_glob)?
                    }
                    Op::Div => ops::script_div(mother, a, b, rest),
                    Op::Pow => ops::script_pow(mother, a, b, &mut self.next_glob),
                    Op::Subst => ops::script_subst(mother, a, b, &mut self.next_glob),
                };
                (out.value, out.remainder.zip(rest), built)
            }
            _ => unreachable!("mãe montada com número de filhos incompatível com a operação"),
        };

        let mut m = self.cells[&mother].clone();
        // Quociente com resto e resultado de `[x = n]` seguem como literais (ESPEC §3, ESPEC-v2 §4).
        if let Some(q) = value.as_constant()
            && (remainder.is_some() || op == Some(Op::Subst))
        {
            m.expr = Expr::Lit(q);
        }
        m.value = value;
        m.globs = built.result;
        let history = History {
            op,
            children,
            script: built.script.clone(),
            pieces: (self.module == Module::Fractions)
                .then(|| ops::shown_text(&m.globs, &m.value))
                .flatten(),
        };
        if let Some((r, id)) = remainder {
            let state = CellState::Evaluated {
                history: history.clone(),
            };
            let tag = Some(REMAINDER_TAG.to_string());
            let globs = built.remainder;
            let rest = Cell {
                id,
                value: r.into(),
                expr: Expr::Lit(r),
                globs,
                x: m.x,
                y: m.y,
                state,
                tag,
            };
            self.cells.insert(id, rest);
        }
        m.state = CellState::Evaluated { history };
        for id in &child_ids {
            self.cells.remove(id);
        }
        self.cells.insert(mother, m);
        Ok(built.script)
    }

    fn new_cell_id(&mut self) -> CellId {
        self.next_cell += 1;
        CellId(self.next_cell)
    }

    fn require_top_level(&self, id: CellId) -> Result<(), String> {
        if !self.cells.contains_key(&id) && !self.equations.contains_key(&id) {
            return Err(ERR_NO_CELL.into());
        }
        if self.top_level().contains(&id) {
            Ok(())
        } else {
            Err(ERR_NOT_TOP.into())
        }
    }

    /// Só células de nível superior soltas ou compactas são operandos (ESPEC §5).
    fn operand(&self, id: CellId) -> Result<&Cell, String> {
        if self.equations.contains_key(&id) {
            return Err(ERR_NOT_OPERAND.into());
        }
        let cell = self.cells.get(&id).ok_or(ERR_NO_CELL)?;
        let free =
            self.top_level().contains(&id) && !matches!(cell.state, CellState::Assembled { .. });
        if free {
            Ok(cell)
        } else {
            Err(ERR_NOT_OPERAND.into())
        }
    }

    /// Operando de uma conta: como `operand`, e também um grupo ou um oposto montados
    /// (ESPEC-v3 §2); fora do módulo Frações.
    fn term(&self, id: CellId) -> Result<&Cell, String> {
        let Some(cell) = self.cells.get(&id) else {
            return self.operand(id);
        };
        let CellState::Assembled { op, .. } = cell.state else {
            return self.operand(id);
        };
        let nested = matches!(cell.expr, Expr::Group(_)) || op.is_none();
        if nested && self.module != Module::Fractions && self.top_level().contains(&id) {
            Ok(cell)
        } else {
            Err(ERR_NOT_OPERAND.into())
        }
    }

    fn assembled(&self, id: CellId) -> Result<(Option<Op>, Vec<CellId>), String> {
        match self.cells.get(&id).map(|c| &c.state) {
            None => Err(ERR_NO_CELL.into()),
            Some(CellState::Assembled { op, children }) => Ok((*op, children.clone())),
            Some(_) => Err(ERR_NOT_ASSEMBLED.into()),
        }
    }

    fn insert_mother(
        &mut self,
        op: Option<Op>,
        children: Vec<CellId>,
        expr: Expr,
        value: Poly,
        x: f64,
        y: f64,
    ) -> CellId {
        let id = self.new_cell_id();
        let state = CellState::Assembled { op, children };
        let cell = Cell {
            id,
            value,
            expr,
            globs: vec![],
            x,
            y,
            state,
            tag: None,
        };
        self.cells.insert(id, cell);
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(s: &mut Scene, v: i64) -> CellId {
        s.create_cell(v, 0.0, 0.0).unwrap()
    }

    fn run(s: &mut Scene, a: CellId, op: Op, b: CellId) -> CellId {
        let m = s.assemble(a, op, b).unwrap();
        s.evaluate(m).unwrap();
        m
    }

    fn neg(s: &mut Scene, a: CellId) -> CellId {
        let m = s.assemble_neg(a).unwrap();
        s.evaluate(m).unwrap();
        m
    }

    fn label(s: &Scene, id: CellId) -> String {
        s.cell(id).unwrap().label()
    }

    /// Avalia `a op b` com literais numa cena nova e devolve o rótulo.
    fn bin(a: i64, op: Op, b: i64) -> String {
        let mut s = Scene::default();
        let (ca, cb) = (lit(&mut s, a), lit(&mut s, b));
        let m = run(&mut s, ca, op, cb);
        label(&s, m)
    }

    #[test]
    fn required_labels() {
        assert_eq!(bin(1, Op::Add, 7), "1 + 7 = 8");
        assert_eq!(bin(5, Op::Add, -3), "5 + (−3) = 2");
        assert_eq!(bin(-2, Op::Mul, -3), "(−2) × (−3) = 6");
        assert_eq!(bin(3, Op::Sub, 5), "3 − 5 = −2");

        let mut s = Scene::default();
        let (one, seven, two) = (lit(&mut s, 1), lit(&mut s, 7), lit(&mut s, 2));
        let eight = run(&mut s, one, Op::Add, seven);
        let sixteen = run(&mut s, eight, Op::Mul, two);
        assert_eq!(label(&s, sixteen), "(1 + 7) × 2 = 16");

        let mut s = Scene::default();
        let (one, seven, two) = (lit(&mut s, 1), lit(&mut s, 7), lit(&mut s, 2));
        let eight = run(&mut s, one, Op::Add, seven);
        let ten = run(&mut s, eight, Op::Add, two);
        assert_eq!(label(&s, ten), "1 + 7 + 2 = 10");

        let mut s = Scene::default();
        let (nine, two, three) = (lit(&mut s, 9), lit(&mut s, 2), lit(&mut s, 3));
        let five = run(&mut s, two, Op::Add, three);
        let four = run(&mut s, nine, Op::Sub, five);
        assert_eq!(label(&s, four), "9 − (2 + 3) = 4");

        let mut s = Scene::default();
        let (three, five) = (lit(&mut s, 3), lit(&mut s, 5));
        let eight = run(&mut s, three, Op::Add, five);
        let minus = neg(&mut s, eight);
        assert_eq!(label(&s, minus), "−(3 + 5) = −8");
    }

    #[test]
    fn opposite_labels() {
        let mut s = Scene::default();
        let three = lit(&mut s, 3);
        let m = neg(&mut s, three);
        assert_eq!(label(&s, m), "−(3) = −3");

        let mut s = Scene::default();
        let minus_three = lit(&mut s, -3);
        let m = neg(&mut s, minus_three);
        assert_eq!(label(&s, m), "−(−3) = 3");

        let mut s = Scene::default();
        let (five, three) = (lit(&mut s, 5), lit(&mut s, 3));
        let opp = neg(&mut s, three);
        let m = run(&mut s, five, Op::Add, opp);
        assert_eq!(label(&s, m), "5 + (−(3)) = 2");
    }

    #[test]
    fn subtraction_leaves_red_globs() {
        let mut s = Scene::default();
        let (three, five) = (lit(&mut s, 3), lit(&mut s, 5));
        let m = run(&mut s, three, Op::Sub, five);
        let globs = &s.cell(m).unwrap().globs;
        assert_eq!(globs.len(), 2);
        assert!(globs.iter().all(|g| g.sign == Sign::Neg));
    }

    #[test]
    fn division_with_remainder() {
        let mut s = Scene::default();
        let (seven, two) = (lit(&mut s, 7), lit(&mut s, 2));
        let q = run(&mut s, seven, Op::Div, two);
        assert_eq!(label(&s, q), "7 ÷ 2 → 3");
        let rest = s
            .top_level()
            .into_iter()
            .find(|&id| s.cell(id).unwrap().tag.as_deref() == Some(REMAINDER_TAG))
            .unwrap();
        assert_eq!(label(&s, rest), "resto de 7 ÷ 2 = 1");
        let identity = Some("7 = 2 × 3 + 1".to_string());
        assert_eq!(s.cell(q).unwrap().division_identity(), identity);
        assert_eq!(s.cell(rest).unwrap().division_identity(), identity);
        assert_eq!(s.status().level, Level::Warning);
        assert_eq!(
            s.status().message,
            "2 valores soltos: não formam uma única expressão"
        );

        let sum = run(&mut s, q, Op::Add, rest);
        assert_eq!(label(&s, sum), "3 + 1 = 4");
        assert_eq!(s.status().level, Level::Ok);
    }

    #[test]
    fn exact_division_keeps_expression() {
        let mut s = Scene::default();
        let (six, two, one) = (lit(&mut s, 6), lit(&mut s, 2), lit(&mut s, 1));
        let three = run(&mut s, six, Op::Div, two);
        assert_eq!(s.cell(three).unwrap().division_identity(), None);
        let four = run(&mut s, three, Op::Add, one);
        assert_eq!(label(&s, four), "6 ÷ 2 + 1 = 4");
        assert_eq!(s.top_level().len(), 1);
    }

    #[test]
    fn rule_errors_leave_scene_unchanged() {
        let cases = [
            (6, Op::Div, 0, ops::ERR_DIV_ZERO),
            (-6, Op::Div, 2, ops::ERR_DIV_NATURAL),
            (6, Op::Div, -2, ops::ERR_DIV_NATURAL),
            (999, Op::Add, 1, ops::ERR_TOO_BIG),
            (-999, Op::Sub, 1, ops::ERR_TOO_BIG),
        ];
        for (a, op, b, msg) in cases {
            let mut s = Scene::default();
            let (ca, cb) = (lit(&mut s, a), lit(&mut s, b));
            let before = s.clone();
            assert_eq!(s.assemble(ca, op, cb), Err(msg.to_string()));
            assert_eq!(s, before);
        }
        let mut s = Scene::default();
        assert_eq!(
            s.create_cell(1000, 0.0, 0.0),
            Err(ops::ERR_TOO_BIG.to_string())
        );
        assert_eq!(s, Scene::default());
    }

    #[test]
    fn operand_rules() {
        let mut s = Scene::default();
        let (a, b, c) = (lit(&mut s, 1), lit(&mut s, 2), lit(&mut s, 3));
        assert_eq!(s.assemble(a, Op::Add, a), Err(ERR_SAME_CELL.to_string()));
        let m = s.assemble(a, Op::Add, b).unwrap();
        assert_eq!(s.assemble(a, Op::Add, c), Err(ERR_NOT_OPERAND.to_string()));
        assert_eq!(s.assemble(m, Op::Add, c), Err(ERR_NOT_OPERAND.to_string()));
        assert_eq!(s.evaluate(c), Err(ERR_NOT_ASSEMBLED.to_string()));
        assert_eq!(s.move_cell(a, 1.0, 1.0), Err(ERR_NOT_TOP.to_string()));
        assert_eq!(label(&s, m), "1 + 2");
    }

    #[test]
    fn cancel_restores_children() {
        let mut s = Scene::default();
        let (a, b) = (lit(&mut s, 3), lit(&mut s, 5));
        let cells = s.cells.clone();
        let m = s.assemble(a, Op::Add, b).unwrap();
        assert_eq!(s.top_level(), vec![m]);
        assert_eq!(s.status().level, Level::Ok);
        s.cancel_assembly(m).unwrap();
        assert_eq!(s.cells, cells);
    }

    #[test]
    fn delete_assembled_mother_takes_children() {
        let mut s = Scene::default();
        let (a, b, c) = (lit(&mut s, 3), lit(&mut s, 5), lit(&mut s, 7));
        let m = s.assemble(a, Op::Add, b).unwrap();
        assert_eq!(s.delete_cells(&[a]), Err(ERR_NOT_TOP.to_string()));
        s.delete_cells(&[m]).unwrap();
        assert_eq!(s.top_level(), vec![c]);
        assert_eq!(s.cells.len(), 1);
    }

    #[test]
    fn history_supports_recursive_opening() {
        let mut s = Scene::default();
        let (one, seven, two) = (lit(&mut s, 1), lit(&mut s, 7), lit(&mut s, 2));
        let eight = run(&mut s, one, Op::Add, seven);
        let sixteen = run(&mut s, eight, Op::Mul, two);
        assert_eq!(s.top_level(), vec![sixteen]);

        let CellState::Evaluated { history } = &s.cell(sixteen).unwrap().state else {
            panic!("16 deveria estar avaliada");
        };
        let values: Vec<Q> = history.children.iter().map(|c| c.value.coef(0)).collect();
        assert_eq!(values, vec![Q::int(8), Q::int(2)]);

        let CellState::Evaluated { history } = &history.children[0].state else {
            panic!("8 deveria estar avaliada");
        };
        let values: Vec<Q> = history.children.iter().map(|c| c.value.coef(0)).collect();
        assert_eq!(values, vec![Q::int(1), Q::int(7)]);
    }
}
