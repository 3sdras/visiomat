//! Caixa-mistério (ESPEC-v2 §9): o desafio é uma balança com o segredo só aqui no Rust.

use super::*;

pub const ERR_LEVEL: &str = "nível de 1 a 4";
pub const ERR_NO_ROUND: &str = "peça um desafio novo";

/// Placar e rodada do módulo Caixa-mistério.
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub level: u8,
    pub score: u32,
    pub streak: u32,
    round: Option<Round>,
    /// Estado do gerador (xorshift64); nunca zero.
    rng: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Round {
    secret: i64,
    equation: CellId,
    solved: bool,
}

impl Default for Game {
    fn default() -> Self {
        Game {
            level: 1,
            score: 0,
            streak: 0,
            round: None,
            rng: 0x9E37_79B9_7F4A_7C15,
        }
    }
}

impl Game {
    /// Há rodada em curso (acertada ou não).
    pub fn active(&self) -> bool {
        self.round.is_some()
    }

    pub fn solved(&self) -> bool {
        self.round.is_some_and(|r| r.solved)
    }

    /// O segredo, só depois do acerto.
    pub fn revealed(&self) -> Option<i64> {
        self.round.filter(|r| r.solved).map(|r| r.secret)
    }

    /// Número em lo..=hi.
    fn draw(&mut self, lo: i64, hi: i64) -> i64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        lo + (x % (hi - lo + 1) as u64) as i64
    }
}

/// Um roteiro por mãe avaliada.
type Reactions = Vec<(CellId, Script)>;

/// Resultado de um palpite.
#[derive(Clone, Debug, PartialEq)]
pub enum Guess {
    Wrong,
    /// Acertou: a balança, a cena com os lados montados em `[x = s]` (antes de avaliar, para a
    /// abertura partir dela) e um roteiro por lado aberto.
    Right {
        equation: CellId,
        assembled: Box<Scene>,
        reactions: Reactions,
    },
}

impl Scene {
    pub fn game(&self) -> &Game {
        &self.game
    }

    /// Apagar tudo na Caixa-mistério (ESPEC-v3 §4): a cena volta ao começo da rodada; o placar fica.
    pub fn restart(&mut self, start: &Scene) {
        let game = self.game.clone();
        *self = start.clone();
        self.game = game;
    }

    /// Semente do sorteio (o app usa o relógio; os testes, a fixa).
    pub fn seed(&mut self, seed: u64) {
        self.game.rng = seed.max(1);
    }

    /// Limpa a cena e monta uma rodada: caixas do desafio = resultado em pontos. Devolve a balança.
    pub fn new_challenge(&mut self, level: u8, x: f64, y: f64) -> Result<CellId, String> {
        if self.module != Module::Mystery {
            return Err(ops::ERR_MODULE.into());
        }
        if !(1..=4).contains(&level) {
            return Err(ERR_LEVEL.into());
        }
        self.cells.clear();
        self.equations.clear();
        let g = &mut self.game;
        let secret = g.draw(1, 9);
        let (a, k) = (g.draw(1, 9), g.draw(2, 4));
        let lit = |n: i64| Box::new(Expr::Lit(Q::int(n)));
        let var = || Box::new(Expr::Var);
        let times = |k: i64| Box::new(Expr::Bin(Op::Mul, lit(k), var()));
        let (boxes, dots, expr) = match level {
            1 => (1, a, Expr::Bin(Op::Add, var(), lit(a))),
            2 => (k, 0, *times(k)),
            3 => (k, a, Expr::Bin(Op::Add, times(k), lit(a))),
            _ => (
                2,
                -a,
                Expr::Bin(Op::Sub, Box::new(Expr::Bin(Op::Add, var(), var())), lit(a)),
            ),
        };
        let value = Poly::x()
            .checked_mul(&Q::int(boxes).into())
            .and_then(|p| p.checked_add(&Q::int(dots).into()))
            .expect("desafio pequeno");
        let result = value.eval(Q::int(secret)).expect("desafio pequeno");
        let left = self.insert_loose(value, expr, x - 150.0, y);
        let right = self.create_cell(result.num, x + 150.0, y)?;
        let eq = self.assemble_equation(left, right)?;
        if let Some(e) = self.equations.get_mut(&eq) {
            (e.x, e.y) = (x, y);
        }
        self.game.level = level;
        self.game.round = Some(Round {
            secret,
            equation: eq,
            solved: false,
        });
        Ok(eq)
    }

    /// Palpite: errou → a sequência zera; acertou → os lados com caixas viram `[x = s]` e são avaliados.
    pub fn guess(&mut self, value: i64) -> Result<Guess, String> {
        let round = match self.game.round {
            Some(r) if !r.solved && self.equations.contains_key(&r.equation) => r,
            _ => return Err(ERR_NO_ROUND.into()),
        };
        let eq = round.equation;
        let (l, r) = {
            let e = &self.equations[&eq];
            (e.left, e.right)
        };
        if self.is_assembled(l) || self.is_assembled(r) {
            return Err(equation::ERR_EQ_BUSY.into());
        }
        if value != round.secret {
            self.game.streak = 0;
            return Ok(Guess::Wrong);
        }
        let saved = self.clone();
        let (assembled, reactions) = self.reveal(eq, round.secret).inspect_err(|_| *self = saved)?;
        let g = &mut self.game;
        g.score += 1;
        g.streak += 1;
        g.round = Some(Round {
            solved: true,
            ..round
        });
        Ok(Guess::Right {
            equation: eq,
            assembled,
            reactions,
        })
    }

    /// Monta `[x = s]` em cada lado com caixas e avalia; a balança passa a conferir s.
    fn reveal(&mut self, eq: CellId, secret: i64) -> Result<(Box<Scene>, Reactions), String> {
        let e = self.equations[&eq].clone();
        let mut sides = [e.left, e.right];
        for side in &mut sides {
            if self.cells[side].value.has_boxes() {
                let n = self.create_cell(secret, e.x, e.y)?;
                *side = self.mother_over(Op::Subst, *side, n);
            }
        }
        let e = self.equations.get_mut(&eq).expect("balança da rodada");
        (e.left, e.right) = (sides[0], sides[1]);
        let assembled = Box::new(self.clone());
        let e = self.equations.get_mut(&eq).expect("balança da rodada");
        e.checked = Some(Q::int(secret));
        Ok((assembled, self.evaluate_equation(eq)?))
    }

    /// Célula solta com o valor dado: |coeficiente| itens de cada grau, com o sinal dele.
    fn insert_loose(&mut self, value: Poly, expr: Expr, x: f64, y: f64) -> CellId {
        let mut globs = Vec::new();
        for (degree, q) in value.terms().rev() {
            let sign = if q.is_negative() { Sign::Neg } else { Sign::Pos };
            for _ in 0..q.num.unsigned_abs() {
                globs.push(Glob {
                    id: ops::new_glob_id(&mut self.next_glob),
                    sign,
                    degree,
                    parts: 1,
                });
            }
        }
        let id = self.new_cell_id();
        self.cells.insert(
            id,
            Cell {
                id,
                value,
                expr,
                globs,
                x,
                y,
                state: CellState::Loose,
                tag: None,
            },
        );
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::simulate::simulate;

    fn mystery() -> Scene {
        Scene::new(Module::Mystery)
    }

    /// O segredo da rodada (só nos testes).
    fn secret(s: &Scene) -> i64 {
        s.game.round.unwrap().secret
    }

    fn sides(s: &Scene, eq: CellId) -> (Poly, Poly) {
        let e = s.equation(eq).unwrap();
        (s.cell(e.left).unwrap().value.clone(), s.cell(e.right).unwrap().value.clone())
    }

    #[test]
    fn each_level_has_its_shape_and_the_result_uses_the_secret() {
        let mut s = mystery();
        for _ in 0..30 {
            for level in 1..=4 {
                let eq = s.new_challenge(level, 0.0, 0.0).unwrap();
                assert_eq!(s.top_level(), vec![eq], "a rodada limpa a cena");
                let n = secret(&s);
                assert!((1..=9).contains(&n));
                let (l, r) = sides(&s, eq);
                let (k, a) = (l.coef(1).num, l.coef(0).num);
                match level {
                    1 => assert!(k == 1 && (1..=9).contains(&a)),
                    2 => assert!((2..=4).contains(&k) && a == 0),
                    3 => assert!((2..=4).contains(&k) && (1..=9).contains(&a)),
                    _ => assert!(k == 2 && (-9..=-1).contains(&a)),
                }
                assert_eq!(r, Poly::from(l.eval(Q::int(n)).unwrap()));
                let left = s.cell(s.equation(eq).unwrap().left).unwrap();
                assert_eq!(left.globs.len() as u64, l.items());
                assert!(!left.globs.is_empty() && left.state == CellState::Loose);
                assert_eq!(s.verdict(eq), None);
                assert_eq!(s.game().level, level);
            }
        }
        let mut s = mystery();
        s.new_challenge(1, 0.0, 0.0).unwrap();
        assert_eq!(
            s.equation_label(s.top_level()[0]).split(" = ").next(),
            Some(format!("x + {}", sides(&s, s.top_level()[0]).0.coef(0)).as_str())
        );
    }

    #[test]
    fn wrong_then_right_guess_opens_the_boxes() {
        let mut s = mystery();
        let eq = s.new_challenge(3, 0.0, 0.0).unwrap();
        let n = secret(&s);
        let wrong = if n == 9 { 1 } else { n + 1 };
        s.game.streak = 5;
        let before = s.cells.clone();
        assert_eq!(s.guess(wrong), Ok(Guess::Wrong));
        assert_eq!((s.game().score, s.game().streak), (0, 0));
        assert_eq!(s.cells, before, "errar não muda a cena");
        assert_eq!(s.game().revealed(), None);

        let left = s.equation(eq).unwrap().left;
        let start = s.cell(left).unwrap().globs.clone();
        let Ok(Guess::Right {
            equation,
            assembled,
            reactions,
        }) = s.guess(n)
        else {
            panic!("deveria acertar");
        };
        assert_eq!(equation, eq);
        assert_eq!(reactions.len(), 1, "só o lado com caixas abre");
        assert!(assembled.is_assembled(reactions[0].0), "a mãe existe montada antes de avaliar");
        assert_eq!(assembled.game().revealed(), None);
        let (side, script) = &reactions[0];
        assert!(script.iter().flatten().any(|st| matches!(st, Step::Unpack { .. })));
        let mut initial = start;
        let CellState::Evaluated { history } = &s.cell(*side).unwrap().state else {
            panic!("lado avaliado");
        };
        initial.extend(history.children[1].globs.iter().copied());
        let out = simulate(&initial, script).unwrap();
        assert_eq!(out.result.len() as u64, s.cell(*side).unwrap().value.items());
        let (l, r) = sides(&s, eq);
        assert_eq!(l, r);
        assert_eq!(s.verdict(eq), Some(Verdict::Checked(Q::int(n))));
        assert_eq!((s.game().score, s.game().streak), (1, 1));
        assert_eq!(s.game().revealed(), Some(n));
        assert_eq!(s.guess(n), Err(ERR_NO_ROUND.to_string()));
    }

    #[test]
    fn right_guess_after_operating_the_balance() {
        let mut s = mystery();
        let eq = s.new_challenge(1, 0.0, 0.0).unwrap();
        let n = secret(&s);
        let a = sides(&s, eq).0.coef(0).num;
        let c = s.create_cell(a, 0.0, 0.0).unwrap();
        s.assemble(eq, Op::Sub, c).unwrap();
        assert_eq!(s.guess(n), Err(equation::ERR_EQ_BUSY.to_string()));
        s.evaluate_equation(eq).unwrap();
        assert_eq!(s.verdict(eq), Some(Verdict::Solved(Q::int(n))));
        assert!(matches!(s.guess(n), Ok(Guess::Right { .. })));
        let (l, r) = sides(&s, eq);
        assert_eq!((l, r), (Poly::from(Q::int(n)), Poly::from(Q::int(n))));
    }

    #[test]
    fn errors_and_other_modules() {
        let mut s = Scene::new(Module::Algebra);
        assert_eq!(s.new_challenge(1, 0.0, 0.0), Err(ops::ERR_MODULE.to_string()));
        let mut s = mystery();
        assert_eq!(s.guess(3), Err(ERR_NO_ROUND.to_string()));
        assert_eq!(s.new_challenge(0, 0.0, 0.0), Err(ERR_LEVEL.to_string()));
        assert_eq!(s.new_challenge(5, 0.0, 0.0), Err(ERR_LEVEL.to_string()));
        assert!(!s.game().active());
    }

    #[test]
    fn seeds_change_the_draw() {
        let mut a = mystery();
        let mut b = mystery();
        b.seed(42);
        let draws = |s: &mut Scene| -> Vec<i64> {
            (0..8)
                .map(|_| {
                    s.new_challenge(1, 0.0, 0.0).unwrap();
                    secret(s)
                })
                .collect()
        };
        let (da, db) = (draws(&mut a), draws(&mut b));
        assert_ne!(da, db);
        let mut c = mystery();
        assert_eq!(draws(&mut c), da, "mesma semente, mesmo sorteio");
    }
}
