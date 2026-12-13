//! Trigonometria essencial (tópico 07): radianos, os valores da tabela, o círculo unitário, simetrias,
//! período, imagem e equações, passo a passo. Os ângulos são guardados em múltiplos de π.

use super::expand::chain;
use super::mono::q_node;
use super::node::Node;
use super::poly::Poly;
use super::radical::R;
use super::typst::{self, Item, Part};
use super::{Show, Step};
use crate::engine::q::Q;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F {
    Sen,
    Cos,
    Tan,
}

impl F {
    pub fn of(name: &str) -> Option<F> {
        Some(match name {
            "sen" | "sin" => F::Sen,
            "cos" => F::Cos,
            "tan" => F::Tan,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            F::Sen => "sen",
            F::Cos => "cos",
            F::Tan => "tan",
        }
    }

    /// `o seno`, `a tangente`.
    fn the(self) -> String {
        let art = if self == F::Tan { "a" } else { "o" };
        format!("{art} {}", self.long())
    }

    /// `positivo`/`negativa`, concordando com a função.
    fn sign(self, neg: bool) -> String {
        let w = if neg { "negativ" } else { "positiv" };
        format!("{w}{}", if self == F::Tan { "a" } else { "o" })
    }

    fn long(self) -> &'static str {
        match self {
            F::Sen => "seno",
            F::Cos => "cosseno",
            F::Tan => "tangente",
        }
    }
}

#[derive(Clone, Debug)]
pub enum Answer {
    Num(R),
    /// Não existe (tangente com cosseno zero).
    None,
    /// Um ângulo ou período, em múltiplos de π.
    Rad(Q),
    Deg(Q),
    /// Uma expressão em x; compara pelo valor em vários ângulos.
    Expr(Node),
    /// As soluções em [0, 2π], em múltiplos de π.
    Points(Vec<Q>),
    /// `x = base + k·step`, em múltiplos de π.
    General {
        base: Vec<Q>,
        step: Q,
    },
    /// `None`: todos os reais.
    Image(Option<(R, R)>),
    /// Uma união de intervalos abertos, em múltiplos de π.
    Open(Vec<(Q, Q)>),
    Word(String),
}

impl PartialEq for Answer {
    fn eq(&self, o: &Answer) -> bool {
        use Answer as A;
        match (self, o) {
            (A::Num(a), A::Num(b)) => a == b,
            (A::None, A::None) => true,
            (A::Rad(a), A::Rad(b)) | (A::Deg(a), A::Deg(b)) => a == b,
            (A::Expr(a), A::Expr(b)) => same_expr(a, b),
            (A::Points(a), A::Points(b)) => a == b,
            (A::General { base: a, step: s }, A::General { base: b, step: t }) => {
                s == t && norm(a, *s) == norm(b, *t)
            }
            (A::Image(a), A::Image(b)) => a == b,
            (A::Open(a), A::Open(b)) => a == b,
            (A::Word(a), A::Word(b)) => a == b,
            _ => false,
        }
    }
}

const DEG_WHY: &str = "Uma volta inteira tem 360° e mede 2π radianos: o comprimento da circunferência de raio 1. \
                       Por isso 180° = π, e 1° = π/180.";
pub(super) const TABLE_WHY: &str = "Num triângulo com ângulos de 30°, 60° e 90° e hipotenusa 1, o lado oposto ao \
                                    30° mede 1/2 e o outro mede √3/2. No de 45°, os dois catetos medem √2/2. Daí \
                                    sen(π/6) = 1/2, cos(π/6) = √3/2, sen(π/4) = cos(π/4) = √2/2, e tan = sen/cos.";
pub(super) const CIRCLE_WHY: &str = "No círculo de raio 1, o ângulo a marca o ponto (cos a, sen a): o cosseno é a \
                                     primeira coordenada e o seno, a segunda. Em 0 o ponto é (1, 0); em π/2, (0, 1); \
                                     em π, (−1, 0); em 3π/2, (0, −1).";
const QUAD_WHY: &str = "O seno é a altura do ponto: positivo em cima (1º e 2º quadrantes). O cosseno é a abscissa: \
                        positivo à direita (1º e 4º). A tangente, sen/cos, é positiva quando os dois têm o mesmo sinal \
                        (1º e 3º).";
const REF_WHY: &str = "O ângulo de referência é o ângulo agudo entre o raio e o eixo horizontal. Os pontos dos quatro \
                       quadrantes com o mesmo ângulo de referência são reflexos uns dos outros: os valores são os \
                       mesmos, só o sinal muda.";
const PERIOD_WHY: &str = "Somar 2π dá uma volta completa e volta ao mesmo ponto: sen e cos se repetem a cada 2π. A \
                          tangente se repete antes: o ponto de x + π é o oposto do de x, com seno e cosseno trocando os \
                          dois de sinal, e sen/cos não muda.";
const PARITY_WHY: &str = "Uma função é par quando f(−x) = f(x) e ímpar quando f(−x) = −f(x). O ponto de −x é o reflexo \
                          do ponto de x no eixo horizontal: mesma abscissa, altura com o sinal trocado.";
pub(super) const PYTH_WHY: &str = "O ponto (cos x, sen x) está no círculo de raio 1. Pelo teorema de Pitágoras, \
                                   cos²x + sen²x = 1² = 1.";
const TAN_WHY: &str = "A tangente é o seno dividido pelo cosseno: tan x = sen x/cos x. Onde cos x = 0, ela não existe.";
const REPEAT_WHY: &str = "Cada volta de 2π cai de novo nos mesmos pontos. Quando os pontos de uma volta ficam a \
                          distâncias iguais, dá para escrever todos com um passo só: k inteiro conta as voltas.";

// ---------- Números e ângulos ----------

fn big() -> String {
    "número grande demais".to_string()
}

pub(super) fn qa(a: Q, b: Q) -> Result<Q, String> {
    a.checked_add(b).ok_or_else(big)
}

pub(super) fn qs(a: Q, b: Q) -> Result<Q, String> {
    a.checked_sub(b).ok_or_else(big)
}

pub(super) fn qm(a: Q, b: Q) -> Result<Q, String> {
    a.checked_mul(b).ok_or_else(big)
}

pub(super) fn qd(a: Q, b: Q) -> Result<Q, String> {
    if b == Q::ZERO {
        return Err("divisão por zero".into());
    }
    let den = i64::try_from(b.den).map_err(|_| big())?;
    qm(a, Q::new(b.num.signum() * den, b.num.unsigned_abs()))
}

fn floor(q: Q) -> i64 {
    q.num.div_euclid(q.den as i64)
}

/// O ângulo em [0, 2): uma volta só.
fn turn(a: Q) -> Q {
    let k = floor(Q::new(a.num, a.den * 2));
    a.checked_sub(Q::int(2 * k)).unwrap_or(a)
}

fn lt(a: Q, b: Q) -> bool {
    i128::from(a.num) * i128::from(b.den) < i128::from(b.num) * i128::from(a.den)
}

pub(super) fn pi() -> Node {
    Node::Var { v: 'π' }
}

pub(super) fn x() -> Node {
    Node::Var { v: 'x' }
}

/// `a·π` escrito: `π/6`, `2π`, `3π/4`, `0`.
pub(super) fn ang(a: Q) -> Node {
    if a == Q::ZERO {
        return Node::num(0);
    }
    let p = a.num.unsigned_abs();
    let top = if p == 1 {
        pi()
    } else {
        Node::Mul {
            items: vec![Node::num(p), pi()],
            dots: vec![false],
        }
    };
    let n = if a.den == 1 {
        top
    } else {
        Node::Frac {
            num: Box::new(top),
            den: Box::new(Node::num(a.den)),
        }
    };
    if a.is_negative() { Node::minus(n) } else { n }
}

pub(super) fn group(n: Node) -> Node {
    Node::Group { e: Box::new(n) }
}

/// `sen x`, `sen π`, `sen(π/6)`: frações e somas vão entre parênteses.
pub(super) fn fnode(f: F, arg: Node) -> Node {
    let arg = match &arg {
        Node::Num { .. } | Node::Var { .. } | Node::Group { .. } => arg,
        Node::Mul { items, .. } if items.len() == 2 && matches!(items[1], Node::Var { .. }) => arg,
        _ => group(arg),
    };
    Node::Fun {
        name: f.name().to_string(),
        arg: Box::new(arg),
    }
}

pub(super) fn fpow(f: F, arg: Node, k: u64) -> Node {
    let n = fnode(f, arg);
    if k == 1 {
        n
    } else {
        Node::Pow {
            base: Box::new(n),
            exp: Box::new(Node::num(k)),
        }
    }
}

/// Os coeficientes de um argumento como `2x`, `a − b` ou `π/3 − x`; `'π'` guarda os múltiplos de π.
pub(super) type Lin = std::collections::BTreeMap<char, Q>;

const LETTERS: &str = "abxyπ";

pub(super) fn args(n: &Node) -> Option<Lin> {
    let scale = |l: Lin, c: Q| -> Option<Lin> { l.into_iter().map(|(k, v)| Some((k, v.checked_mul(c)?))).collect() };
    match n {
        Node::Num { v: 0 } => Some(Lin::new()),
        Node::Var { v } if LETTERS.contains(*v) => Some(Lin::from([(*v, Q::int(1))])),
        Node::Neg { e } => scale(args(e)?, Q::int(-1)),
        Node::Group { e } => args(e),
        Node::Sum { items, ops } => {
            let mut r = args(&items[0])?;
            for (op, it) in ops.iter().zip(&items[1..]) {
                let sg = if op == "+" { Q::int(1) } else { Q::int(-1) };
                for (k, v) in args(it)? {
                    let e = r.entry(k).or_insert(Q::ZERO);
                    *e = e.checked_add(v.checked_mul(sg)?)?;
                }
            }
            r.retain(|_, v| *v != Q::ZERO);
            Some(r)
        }
        Node::Mul { items, .. } => {
            let mut c = Q::int(1);
            let mut part: Option<Lin> = None;
            for it in items {
                match it {
                    Node::Num { v } => c = c.checked_mul(Q::int(i64::try_from(*v).ok()?))?,
                    _ if part.is_none() => part = args(it),
                    _ => return None,
                }
            }
            scale(part?, c)
        }
        Node::Frac { num, den } => {
            let d = R::of(den).ok()?.rational()?;
            scale(args(num)?, qd(Q::int(1), d).ok()?)
        }
        _ => None,
    }
}

/// `a·x + b·π` de um argumento: devolve `(a, b)`.
pub(super) fn lin(n: &Node) -> Option<(Q, Q)> {
    let l = args(n)?;
    if l.keys().any(|k| *k != 'x' && *k != 'π') {
        return None;
    }
    let get = |k| l.get(&k).copied().unwrap_or(Q::ZERO);
    Some((get('x'), get('π')))
}

/// Um ângulo sem x, em múltiplos de π.
pub(super) fn angle(n: &Node) -> Option<Q> {
    match lin(n)? {
        (a, b) if a == Q::ZERO => Some(b),
        _ => None,
    }
}

// ---------- A tabela ----------

/// (cos, sen) no 1º quadrante, ângulo de referência em [0, 1/2].
fn first(r: Q) -> Option<(R, R)> {
    let half = |k| R::rad(Q::new(1, 2), k);
    Some(match (r.num, r.den) {
        (0, _) => (R::int(1), R::int(0)),
        (1, 6) => (half(3), R::q(Q::new(1, 2))),
        (1, 4) => (half(2), half(2)),
        // (√6 ± √2)/4: π/12 = π/4 − π/6.
        (1, 12) => (R::rad(Q::new(1, 4), 6).add(&R::rad(Q::new(1, 4), 2)).ok()?, R::rad(Q::new(1, 4), 6).sub(&R::rad(Q::new(1, 4), 2)).ok()?),
        (5, 12) => (R::rad(Q::new(1, 4), 6).sub(&R::rad(Q::new(1, 4), 2)).ok()?, R::rad(Q::new(1, 4), 6).add(&R::rad(Q::new(1, 4), 2)).ok()?),
        (1, 3) => (R::q(Q::new(1, 2)), half(3)),
        (1, 2) => (R::int(0), R::int(1)),
        _ => return None,
    })
}

/// Quadrante e ângulo de referência; `None` sobre um eixo.
fn quad(a: Q) -> Option<(u8, Q)> {
    let a = turn(a);
    let twice = Q::new(a.num * 2, a.den);
    if twice.is_integer() {
        return None;
    }
    let k = floor(twice);
    let one = Q::int(1);
    let r = match k {
        0 => a,
        1 => one.checked_sub(a)?,
        2 => a.checked_sub(one)?,
        _ => Q::int(2).checked_sub(a)?,
    };
    Some((k as u8 + 1, r))
}

/// O ponto (cos, sen) do ângulo.
pub(super) fn point(a: Q) -> Result<(R, R), String> {
    let a = turn(a);
    let out = || format!("{} não é um ângulo da tabela", ang(a).text());
    match quad(a) {
        None => {
            let m = floor(Q::new(a.num * 2, a.den));
            Ok(match m {
                0 => (R::int(1), R::int(0)),
                1 => (R::int(0), R::int(1)),
                2 => (R::int(-1), R::int(0)),
                _ => (R::int(0), R::int(-1)),
            })
        }
        Some((q, r)) => {
            let (c, s) = first(r).ok_or_else(out)?;
            Ok(match q {
                1 => (c, s),
                2 => (c.neg(), s),
                3 => (c.neg(), s.neg()),
                _ => (c, s.neg()),
            })
        }
    }
}

/// `f(a·π)`; `None` quando não existe.
pub(super) fn value(f: F, a: Q) -> Result<Option<R>, String> {
    let (c, s) = point(a)?;
    Ok(match f {
        F::Cos => Some(c),
        F::Sen => Some(s),
        F::Tan if c.is_zero() => None,
        F::Tan => Some(s.div(&c)?),
    })
}

// ---------- Contas com valores ----------

/// O valor de uma conta com funções trigonométricas, com cada letra de `env` valendo `t·π`; `None` se não existe.
pub(super) fn ev(n: &Node, t: &[(char, Q)]) -> Result<Option<R>, String> {
    let some = |r: R| Ok(Some(r));
    match n {
        Node::Num { .. } => some(R::of(n)?),
        Node::Root { .. } => some(R::of(n)?),
        Node::Group { e } => ev(e, t),
        Node::Neg { e } => Ok(ev(e, t)?.map(|r| r.neg())),
        Node::Fun { name, arg } => {
            let f = F::of(name).ok_or("função estranha")?;
            let l = args(arg).ok_or_else(|| format!("não sei o ângulo {}", arg.text()))?;
            let mut angle = Q::ZERO;
            for (k, c) in l {
                let v = if k == 'π' {
                    Q::int(1)
                } else {
                    t.iter().find(|p| p.0 == k).map(|p| p.1).ok_or("conta com letra")?
                };
                angle = qa(angle, qm(c, v)?)?;
            }
            value(f, angle)
        }
        Node::Pow { base, exp } => {
            let Node::Num { v } = exp.inner() else {
                return Err("expoente estranho".into());
            };
            let Some(b) = ev(base, t)? else { return Ok(None) };
            let mut r = R::int(1);
            for _ in 0..*v {
                r = r.mul(&b)?;
            }
            some(r)
        }
        Node::Mul { items, .. } => {
            let mut r = R::int(1);
            for it in items {
                let Some(v) = ev(it, t)? else { return Ok(None) };
                r = r.mul(&v)?;
            }
            some(r)
        }
        Node::Sum { items, ops } => {
            let Some(mut r) = ev(&items[0], t)? else { return Ok(None) };
            for (op, it) in ops.iter().zip(&items[1..]) {
                let Some(v) = ev(it, t)? else { return Ok(None) };
                r = if op == "+" { r.add(&v)? } else { r.sub(&v)? };
            }
            some(r)
        }
        Node::Frac { num, den } => {
            let (Some(a), Some(b)) = (ev(num, t)?, ev(den, t)?) else {
                return Ok(None);
            };
            if b.is_zero() { Ok(None) } else { some(a.div(&b)?) }
        }
        _ => Err(format!("não sei calcular {}", n.text())),
    }
}

const SAMPLES: [(i64, u64); 12] = [
    (1, 6),
    (1, 4),
    (1, 3),
    (2, 3),
    (3, 4),
    (5, 6),
    (7, 6),
    (5, 4),
    (4, 3),
    (5, 3),
    (7, 4),
    (11, 6),
];

/// Duas expressões em x são iguais quando dão o mesmo em todos os ângulos de teste.
pub(super) fn same_expr(a: &Node, b: &Node) -> bool {
    let mut hits = 0;
    for i in 0..SAMPLES.len() {
        // Cada letra com um ângulo diferente.
        let t: Vec<(char, Q)> = LETTERS
            .chars()
            .filter(|c| *c != 'π')
            .enumerate()
            .map(|(j, c)| {
                let (p, q) = SAMPLES[(i + 5 * j) % SAMPLES.len()];
                (c, Q::new(p, q))
            })
            .collect();
        match (ev(a, &t), ev(b, &t)) {
            (Ok(Some(u)), Ok(Some(v))) if u == v => hits += 1,
            (Ok(None), Ok(None)) => {}
            // Um valor que passa da tabela (sen²(2x) com x = π/12…) não decide.
            (Err(_), _) | (_, Err(_)) => {}
            _ => return false,
        }
    }
    hits >= 3
}

/// Onde está a conta: parênteses só quando precisa.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum At {
    Free,
    /// Parcela depois da primeira, ou fator: só o negativo e a soma.
    Term,
    /// Base de potência: tudo menos um número.
    Base,
}

/// Troca cada função de um ângulo pelo valor; `None` se algum não existe.
pub(super) fn put(n: &Node, at: At) -> Result<Option<Node>, String> {
    let wrap = |v: &R| {
        let n = v.node();
        let need = match at {
            At::Free => false,
            At::Term => matches!(n, Node::Neg { .. } | Node::Sum { .. }),
            At::Base => !matches!(n, Node::Num { .. }),
        };
        if need { group(n) } else { n }
    };
    let b = |e: &Node, at: At| -> Result<Option<Box<Node>>, String> { Ok(put(e, at)?.map(Box::new)) };
    Ok(Some(match n {
        // Função de uma letra: fica como está.
        Node::Fun { arg, .. } if args(arg).is_some_and(|l| l.keys().any(|k| *k != 'π')) => n.clone(),
        Node::Fun { .. } => match ev(n, &[])? {
            Some(v) => wrap(&v),
            None => return Ok(None),
        },
        Node::Pow { base, exp } => {
            let Some(base) = b(base, At::Base)? else { return Ok(None) };
            Node::Pow {
                base,
                exp: exp.clone(),
            }
        }
        Node::Mul { items, .. } => {
            let mut out = Vec::new();
            for it in items {
                let Some(v) = put(it, At::Term)? else { return Ok(None) };
                out.push(v);
            }
            let dots = vec![true; out.len() - 1];
            Node::Mul { items: out, dots }
        }
        Node::Sum { items, ops } => {
            let mut out = Vec::new();
            for (i, it) in items.iter().enumerate() {
                let Some(v) = put(it, if i > 0 { At::Term } else { At::Free })? else { return Ok(None) };
                out.push(v);
            }
            Node::Sum {
                items: out,
                ops: ops.clone(),
            }
        }
        Node::Frac { num, den } => {
            let (Some(num), Some(den)) = (b(num, At::Free)?, b(den, At::Free)?) else {
                return Ok(None);
            };
            Node::Frac { num, den }
        }
        Node::Neg { e } => {
            let Some(e) = b(e, At::Term)? else { return Ok(None) };
            Node::Neg { e }
        }
        Node::Group { e } => {
            let Some(e) = b(e, At::Free)? else { return Ok(None) };
            Node::Group { e }
        }
        _ => n.clone(),
    }))
}

/// As funções de ângulos que aparecem na conta, sem repetir.
fn funs(n: &Node, out: &mut Vec<(F, Q)>) {
    match n {
        Node::Fun { name, arg } => {
            if let (Some(f), Some(a)) = (F::of(name), angle(arg))
                && !out.contains(&(f, a)) {
                    out.push((f, a));
                }
        }
        Node::Pow { base: e, .. } | Node::Neg { e } | Node::Group { e } => funs(e, out),
        Node::Mul { items, .. } | Node::Sum { items, .. } => items.iter().for_each(|i| funs(i, out)),
        Node::Frac { num, den } => {
            funs(num, out);
            funs(den, out);
        }
        _ => {}
    }
}

// ---------- Respostas ----------

fn norm(base: &[Q], step: Q) -> Vec<Q> {
    let mut b: Vec<Q> = base
        .iter()
        .map(|q| {
            let k = floor(qd(*q, step).unwrap_or(Q::ZERO));
            q.checked_sub(step.checked_mul(Q::int(k)).unwrap_or(Q::ZERO)).unwrap_or(*q)
        })
        .collect();
    b.sort_by(|a, c| if lt(*a, *c) { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });
    b.dedup();
    b
}

pub(super) fn eq(a: Node, b: Node) -> Node {
    Node::Eq { items: vec![a, b] }
}

/// `x = π/4 + kπ/2`.
fn general_node(base: &[Q], step: Q) -> Node {
    let k = Node::Var { v: 'k' };
    let kt = if step == Q::int(1) {
        Node::Mul {
            items: vec![k, pi()],
            dots: vec![false],
        }
    } else if step.den == 1 {
        Node::Mul {
            items: vec![Node::num(step.num.unsigned_abs()), k, pi()],
            dots: vec![false, false],
        }
    } else {
        Node::Mul {
            items: vec![k, ang(step)],
            dots: vec![false],
        }
    };
    let mut items: Vec<Node> = norm(base, step)
        .iter()
        .map(|b| {
            let rhs = if *b == Q::ZERO {
                kt.clone()
            } else {
                Node::Sum {
                    items: vec![ang(*b), kt.clone()],
                    ops: vec!["+".into()],
                }
            };
            eq(x(), rhs)
        })
        .collect();
    if items.len() == 1 { items.remove(0) } else { Node::Or { items } }
}

fn points_node(ps: &[Q]) -> Node {
    let mut items: Vec<Node> = ps.iter().map(|p| eq(x(), ang(*p))).collect();
    if items.len() == 1 { items.remove(0) } else { Node::Or { items } }
}

fn interval(a: Node, b: Node, closed: bool) -> Node {
    Node::Interval {
        a: Box::new(a),
        b: Box::new(b),
        left: closed,
        right: closed,
    }
}

fn open_node(iv: &[(Q, Q)]) -> Node {
    let mut items: Vec<Node> = iv.iter().map(|(a, b)| interval(ang(*a), ang(*b), false)).collect();
    if items.len() == 1 {
        items.remove(0)
    } else {
        let ops = vec!["∪".to_string(); items.len() - 1];
        Node::Rel { items, ops }
    }
}

pub fn answer_node(a: &Answer) -> Option<Node> {
    Some(match a {
        Answer::Num(r) => r.node(),
        Answer::None | Answer::Word(_) => return None,
        Answer::Rad(q) => ang(*q),
        Answer::Deg(q) => Node::Deg {
            e: Box::new(q_node(*q)),
        },
        Answer::Expr(n) => n.clone(),
        Answer::Points(ps) => points_node(ps),
        Answer::General { base, step } => general_node(base, *step),
        Answer::Image(None) => Node::Var { v: 'ℝ' },
        Answer::Image(Some((a, b))) => interval(a.node(), b.node(), true),
        Answer::Open(iv) => open_node(iv),
    })
}

pub fn answer_text(a: &Answer) -> String {
    match a {
        Answer::None => "não existe".into(),
        Answer::Word(w) => w.clone(),
        Answer::General { .. } => format!("{}, com k inteiro", answer_node(a).map(|n| n.text()).unwrap_or_default()),
        _ => answer_node(a).map(|n| n.text()).unwrap_or_default(),
    }
}

/// `x = k π`, `x = pi/2 + k pi`.
fn general_of(rhs: &Node) -> Option<(Vec<Q>, Q)> {
    let kterm = |n: &Node| -> Option<Q> {
        let Node::Mul { items, .. } = n else { return None };
        let rest: Vec<Node> = items.iter().filter(|i| !matches!(i, Node::Var { v: 'k' })).cloned().collect();
        if rest.len() == items.len() {
            return None;
        }
        let rest = if rest.len() == 1 {
            rest[0].clone()
        } else {
            Node::Mul {
                dots: vec![false; rest.len() - 1],
                items: rest,
            }
        };
        angle(&rest)
    };
    match rhs {
        Node::Sum { items, ops } if items.len() == 2 && ops[0] == "+" => {
            Some((vec![angle(&items[0])?], kterm(&items[1])?))
        }
        n => Some((vec![Q::ZERO], kterm(n)?)),
    }
}

fn pi_interval(n: &Node) -> Option<(Q, Q)> {
    match n {
        Node::Tuple { items } if items.len() == 2 => Some((angle(&items[0])?, angle(&items[1])?)),
        _ => None,
    }
}

pub fn parse_answer(s: &str) -> Result<Answer, String> {
    let t = s.trim();
    match t {
        "não existe" => return Ok(Answer::None),
        "par" | "ímpar" | "não" | "sim" | "não em geral" => return Ok(Answer::Word(t.into())),
        _ => {}
    }
    let m = t.trim_matches('$').trim();
    if m.contains("union") {
        let iv = m
            .split("union")
            .map(|p| pi_interval(&typst::expr(p)?).ok_or_else(|| format!("intervalo estranho: {p}")))
            .collect::<Result<_, _>>()?;
        return Ok(Answer::Open(iv));
    }
    if let Some(("x", rhs)) = m.split_once('=').map(|(l, r)| (l.trim(), r)) {
        if rhs.contains('k') {
            let n = typst::expr(rhs)?;
            let (base, step) = general_of(&n).ok_or("solução geral estranha")?;
            return Ok(Answer::General { base, step });
        }
        let mut ps = Vec::new();
        for p in rhs.split(',') {
            ps.push(angle(&typst::expr(p)?).ok_or_else(|| format!("ângulo estranho: {p}"))?);
        }
        return Ok(Answer::Points(ps));
    }
    let n = typst::expr(m)?;
    Ok(match &n {
        Node::Var { v: 'ℝ' } => Answer::Image(None),
        Node::Interval { a, b, .. } => Answer::Image(Some((R::of(a)?, R::of(b)?))),
        Node::Tuple { .. } => Answer::Open(vec![pi_interval(&n).ok_or("intervalo estranho")?]),
        Node::Deg { e } => Answer::Deg(R::of(e)?.rational().ok_or("grau estranho")?),
        _ if "abxy".chars().any(|c| n.has_var(c)) => Answer::Expr(n),
        _ if n.has_var('π') => Answer::Rad(angle(&n).ok_or("ângulo estranho")?),
        _ => Answer::Num(R::of(&n)?),
    })
}

// ---------- Passos ----------

pub(super) fn step(say: String, show: Option<Show>, why: Option<&str>) -> Step {
    Step {
        say,
        show,
        why: why.map(String::from),
    }
}

pub(super) fn math(n: Node) -> Option<Show> {
    Some(Show::Math { node: n })
}

pub(super) fn lines(ns: Vec<Node>) -> Option<Show> {
    Some(Show::Lines { nodes: ns })
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn ordinal(q: u8) -> String {
    format!("{q}º")
}

/// O valor de `f(a)` com o porquê: da tabela, no eixo, ou pelo ângulo de referência.
pub(super) fn value_steps(f: F, a: Q, s: &mut Vec<Step>) -> Result<Option<R>, String> {
    let fa = fnode(f, ang(a));
    let v = value(f, a)?;
    let tan_chain = |a: Q| -> Result<Node, String> {
        let (c, sn) = point(a)?;
        let mut ns = vec![
            fnode(F::Tan, ang(a)),
            Node::Frac {
                num: Box::new(fnode(F::Sen, ang(a))),
                den: Box::new(fnode(F::Cos, ang(a))),
            },
            Node::Frac {
                num: Box::new(sn.node()),
                den: Box::new(c.node()),
            },
        ];
        if !c.is_zero() {
            ns.push(sn.div(&c)?.node());
        }
        Ok(chain(ns))
    };
    match quad(a) {
        None => {
            let (c, sn) = point(a)?;
            let p = Node::Tuple {
                items: vec![c.node(), sn.node()],
            };
            s.push(step(
                format!("No círculo unitário, o ângulo {} é o ponto {}.", ang(a).text(), p.text()),
                None,
                Some(CIRCLE_WHY),
            ));
            match (f, &v) {
                (F::Tan, None) => s.push(step(
                    "tan = sen/cos, e o cosseno é 0: divisão por zero. A tangente não existe aí.".into(),
                    math(tan_chain(a)?),
                    Some(TAN_WHY),
                )),
                (F::Tan, _) => s.push(step("tan = sen/cos.".into(), math(tan_chain(a)?), Some(TAN_WHY))),
                _ => {
                    let which = if f == F::Cos { "a primeira coordenada" } else { "a segunda coordenada" };
                    s.push(step(
                        format!("O {} é {which}.", f.long()),
                        math(eq(fa, v.unwrap_or_else(|| R::int(0)).node())),
                        None,
                    ));
                }
            }
        }
        Some((1, _)) => {
            if f == F::Tan {
                s.push(step("tan = sen/cos, com os valores da tabela.".into(), math(tan_chain(a)?), Some(TABLE_WHY)));
            } else {
                s.push(step(
                    "Valor da tabela.".into(),
                    math(eq(fa, v.unwrap_or_else(|| R::int(0)).node())),
                    Some(TABLE_WHY),
                ));
            }
        }
        Some((q, r)) => {
            let a2 = turn(a);
            let back = match q {
                2 => Node::Sum {
                    items: vec![pi(), ang(a2)],
                    ops: vec!["−".into()],
                },
                3 => Node::Sum {
                    items: vec![ang(a2), pi()],
                    ops: vec!["−".into()],
                },
                _ => Node::Sum {
                    items: vec![ang(Q::int(2)), ang(a2)],
                    ops: vec!["−".into()],
                },
            };
            s.push(step(
                format!("{} está no {} quadrante; o ângulo de referência é {}.", ang(a).text(), ordinal(q), ang(r).text()),
                math(eq(back, ang(r))),
                Some(REF_WHY),
            ));
            let val = v.ok_or("tangente que não existe fora do eixo")?;
            let neg = val.sign() == Some(std::cmp::Ordering::Less);
            let fr = fnode(f, ang(r));
            s.push(step(
                format!(
                    "No {} quadrante, {} é {}.",
                    ordinal(q),
                    f.the(),
                    f.sign(neg)
                ),
                math(chain(vec![fa, if neg { Node::minus(fr) } else { fr }, val.node()])),
                Some(QUAD_WHY),
            ));
        }
    }
    Ok(v)
}

/// O texto e as contas de um enunciado.
pub(super) fn statement(it: &Item) -> (String, Vec<Node>) {
    let mut text = String::new();
    let mut maths = Vec::new();
    match &it.parts {
        Some(ps) => {
            for p in ps {
                match p {
                    Part::Text { t } => text.push_str(&t.to_lowercase()),
                    Part::Math { node } => maths.push(node.clone()),
                }
            }
        }
        None => maths.push(it.node.clone()),
    }
    (text, maths)
}

pub fn solve(item: &Item) -> Result<(Answer, Vec<Step>), String> {
    let (text, maths) = statement(item);
    let m0 = maths.first().cloned().ok_or("item sem conta")?;
    let mut s = Vec::new();
    let has = |w: &str| text.contains(w);
    let ans = if has("radianos") {
        to_rad(&m0, &mut s)?
    } else if has("graus") {
        to_deg(&m0, &mut s)?
    } else if has("existe em") {
        let a = angle(&m0).ok_or("ângulo estranho")?;
        match value_steps(F::Tan, a, &mut s)? {
            Some(_) => Answer::Word("sim".into()),
            None => Answer::None,
        }
    } else if has("não existe quando") {
        s.push(step(
            "tan x = sen x/cos x não existe onde cos x = 0.".into(),
            math(eq(fnode(F::Cos, x()), Node::num(0))),
            Some(TAN_WHY),
        ));
        general(F::Cos, Q::int(1), &R::int(0), &mut s)?
    } else if has("par ou ímpar") {
        parity(&m0, &mut s)?
    } else if has("maior que") {
        bound(&m0, &maths, &mut s)?
    } else if has("período") {
        period(&m0, &mut s)?
    } else if has("imagem") {
        image(&m0, &mut s)?
    } else if has("zeros") {
        let (f, k) = fun_of(&m0)?;
        s.push(step(format!("Os zeros são as soluções de {} = 0.", m0.text()), None, None));
        general(f, k, &R::int(0), &mut s)?
    } else if has("onde") {
        signs(&m0, &mut s)?
    } else if let Some((f, k, v)) = equation(&m0) {
        if maths.len() > 1 {
            points(f, k, &v, &mut s)?
        } else {
            general(f, k, &v, &mut s)?
        }
    } else if m0.has_var('x') {
        match simplify(&m0, &mut s)? {
            r if r.has_var('x') => Answer::Expr(r),
            r => Answer::Num(R::of(&r)?),
        }
    } else {
        numeric(&m0, &mut s)?
    };
    let text = answer_text(&ans);
    s.push(step(
        format!("Resposta: {text}."),
        Some(Show::Answer {
            text,
            node: answer_node(&ans),
        }),
        None,
    ));
    Ok((ans, s))
}

fn to_rad(n: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let Node::Deg { e } = n else {
        return Err("grau estranho".into());
    };
    let d = R::of(e)?.rational().ok_or("grau estranho")?;
    let q = qd(d, Q::int(180))?;
    s.push(step(
        "180° valem π radianos: multiplique por π/180.".into(),
        math(chain(vec![
            n.clone(),
            Node::Mul {
                items: vec![
                    q_node(d),
                    Node::Frac {
                        num: Box::new(pi()),
                        den: Box::new(Node::num(180)),
                    },
                ],
                dots: vec![true],
            },
            ang(q),
        ])),
        Some(DEG_WHY),
    ));
    Ok(Answer::Rad(q))
}

fn to_deg(n: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let q = angle(n).ok_or("ângulo estranho")?;
    let d = qm(q, Q::int(180))?;
    let deg = |q: Q| Node::Deg {
        e: Box::new(q_node(q)),
    };
    let top = if q.num == 1 {
        deg(Q::int(180))
    } else {
        Node::Mul {
            items: vec![q_node(Q::int(q.num)), deg(Q::int(180))],
            dots: vec![true],
        }
    };
    let mid = if q.den == 1 {
        top
    } else {
        Node::Frac {
            num: Box::new(top),
            den: Box::new(Node::num(q.den)),
        }
    };
    s.push(step(
        "π radianos valem 180°: troque π por 180°.".into(),
        math(chain(vec![n.clone(), mid, deg(d)])),
        Some(DEG_WHY),
    ));
    Ok(Answer::Deg(d))
}

/// `k·f(m·x)`: a função, o m e o k.
fn fun_parts(n: &Node) -> Option<(Q, F, Q)> {
    match n {
        Node::Fun { name, arg } => {
            let (m, b) = lin(arg)?;
            (b == Q::ZERO && m != Q::ZERO).then_some((Q::int(1), F::of(name)?, m))
        }
        Node::Neg { e } => fun_parts(e).map(|(c, f, m)| (-c, f, m)),
        Node::Group { e } => fun_parts(e),
        Node::Mul { items, .. } if items.len() == 2 => {
            let c = R::of(&items[0]).ok()?.rational()?;
            let (k, f, m) = fun_parts(&items[1])?;
            Some((c.checked_mul(k)?, f, m))
        }
        _ => None,
    }
}

fn fun_of(n: &Node) -> Result<(F, Q), String> {
    match fun_parts(n) {
        Some((c, f, m)) if c == Q::int(1) => Ok((f, m)),
        _ => Err(format!("não sei ler {}", n.text())),
    }
}

fn parity(n: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let (f, _) = fun_of(n)?;
    let minus_x = Node::minus(x());
    let (rhs, word) = match f {
        F::Cos => (fnode(f, x()), "par"),
        _ => (Node::minus(fnode(f, x())), "ímpar"),
    };
    s.push(step(
        "O ponto de −x é o reflexo do ponto de x no eixo horizontal: o cosseno fica, o seno troca de sinal.".into(),
        math(eq(fnode(f, minus_x.clone()), rhs)),
        Some(PARITY_WHY),
    ));
    if f == F::Tan {
        s.push(step(
            "tan(−x) = sen(−x)/cos(−x) = −sen x/cos x = −tan x.".into(),
            None,
            Some(TAN_WHY),
        ));
    }
    s.push(step(
        format!("{}: a função é {word}.", eq(fnode(f, minus_x), if word == "par" { fnode(f, x()) } else { Node::minus(fnode(f, x())) }).text()),
        None,
        None,
    ));
    Ok(Answer::Word(word.into()))
}

fn bound(n: &Node, maths: &[Node], s: &mut Vec<Step>) -> Result<Answer, String> {
    let (f, _) = fun_of(n)?;
    let lim = maths.get(1).map(R::of).transpose()?.unwrap_or_else(|| R::int(1));
    if f == F::Tan {
        s.push(step("A tangente assume todos os valores reais.".into(), None, Some(TAN_WHY)));
        return Ok(Answer::Word("sim".into()));
    }
    let over = lim.sub(&R::int(1))?.sign() == Some(std::cmp::Ordering::Less);
    s.push(step(
        format!(
            "O {} é uma coordenada de um ponto do círculo de raio 1: fica sempre entre −1 e 1.",
            f.long()
        ),
        math(Node::Rel {
            items: vec![Node::minus(Node::num(1)), fnode(f, x()), Node::num(1)],
            ops: vec!["≤".into(), "≤".into()],
        }),
        Some(CIRCLE_WHY),
    ));
    Ok(Answer::Word(if over { "sim" } else { "não" }.into()))
}

fn period(n: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let (_, f, m) = fun_parts(n).ok_or_else(|| format!("não sei ler {}", n.text()))?;
    let p = if f == F::Tan { Q::int(1) } else { Q::int(2) };
    s.push(step(
        format!("{} x se repete a cada {}.", f.name(), ang(p).text()),
        None,
        Some(PERIOD_WHY),
    ));
    let m = if m.is_negative() { -m } else { m };
    let r = qd(p, m)?;
    if m != Q::int(1) {
        s.push(step(
            format!(
                "Com {}x, o ângulo anda {} vezes mais rápido: divida o período por {}.",
                q_node(m).text(),
                q_node(m).text(),
                q_node(m).text()
            ),
            math(chain(vec![
                Node::Frac {
                    num: Box::new(ang(p)),
                    den: Box::new(q_node(m)),
                },
                ang(r),
            ])),
            None,
        ));
    }
    Ok(Answer::Rad(r))
}

fn image(n: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let (c, f, _) = fun_parts(n).ok_or_else(|| format!("não sei ler {}", n.text()))?;
    if f == F::Tan {
        s.push(step(
            "Perto de onde cos x = 0, sen x/cos x fica tão grande quanto se queira, positivo ou negativo.".into(),
            None,
            Some(TAN_WHY),
        ));
        return Ok(Answer::Image(None));
    }
    s.push(step(
        format!("{} x vai de −1 a 1.", f.name()),
        math(interval(Node::minus(Node::num(1)), Node::num(1), true)),
        Some(CIRCLE_WHY),
    ));
    let a = if c.is_negative() { -c } else { c };
    if c != Q::int(1) {
        let say = if c.is_negative() {
            format!(
                "Multiplicar por {} vira o intervalo de cabeça para baixo e estica até {}: continua de −{} a {}.",
                q_node(c).text(),
                q_node(a).text(),
                q_node(a).text(),
                q_node(a).text()
            )
        } else {
            format!("Multiplicar por {} estica o intervalo.", q_node(c).text())
        };
        s.push(step(say, math(interval(q_node(-a), q_node(a), true)), None));
    }
    Ok(Answer::Image(Some((R::q(-a), R::q(a)))))
}

/// `f(kx) = v`: a função, o k e o valor.
fn equation(n: &Node) -> Option<(F, Q, R)> {
    let Node::Eq { items } = n else { return None };
    if items.len() != 2 {
        return None;
    }
    let (c, f, k) = fun_parts(&items[0])?;
    if c != Q::int(1) {
        return None;
    }
    Some((f, k, R::of(&items[1]).ok()?))
}

/// Os ângulos de uma volta, [0, 2), com `f(u) = v`, na grade de π/12.
fn roots(f: F, v: &R) -> Result<Vec<Q>, String> {
    let mut out = Vec::new();
    for i in 0..24 {
        let u = Q::new(i, 12);
        if quad(u).is_some_and(|(_, r)| first(r).is_none()) {
            continue;
        }
        // tan(π/12) sai de uma divisão que R não faz: não é raiz da lista.
        if value(f, u).ok().flatten().as_ref() == Some(v) {
            out.push(u);
        }
    }
    Ok(out)
}

fn lines_of(f: F, us: &[Q], v: &R) -> Vec<Node> {
    us.iter().map(|u| eq(fnode(f, ang(*u)), v.node())).collect()
}

fn list(ns: &[Node]) -> String {
    let ts: Vec<String> = ns.iter().map(|n| n.text()).collect();
    match ts.len() {
        0 => String::new(),
        1 => ts[0].clone(),
        n => format!("{} e {}", ts[..n - 1].join(", "), ts[n - 1]),
    }
}

/// As soluções numa volta, explicadas: no eixo, ou pelo ângulo de referência.
fn one_turn(f: F, var: &str, v: &R, s: &mut Vec<Step>) -> Result<Vec<Q>, String> {
    let us = roots(f, v)?;
    if us.is_empty() {
        s.push(step(format!("Nenhum ângulo dá {} {var} = {}.", f.name(), v.node().text()), None, Some(CIRCLE_WHY)));
        return Ok(us);
    }
    let names: Vec<Node> = us.iter().map(|u| ang(*u)).collect();
    let on_axis = us.iter().all(|u| quad(*u).is_none());
    if on_axis {
        s.push(step(
            format!("No círculo, numa volta, {} {var} = {} em {var} = {}.", f.name(), v.node().text(), list(&names)),
            lines(lines_of(f, &us, v)),
            Some(CIRCLE_WHY),
        ));
    } else {
        let (q1, r) = quad(us[0]).ok_or("ângulo estranho")?;
        let quads: Vec<String> = us.iter().filter_map(|u| quad(*u)).map(|(q, _)| ordinal(q)).collect();
        let abs = if v.sign() == Some(std::cmp::Ordering::Less) { v.neg() } else { *v };
        s.push(step(
            format!("O ângulo de referência com {} = {} é {}.", f.name(), abs.node().text(), ang(r).text()),
            math(eq(fnode(f, ang(r)), abs.node())),
            Some(TABLE_WHY),
        ));
        let _ = q1;
        s.push(step(
            format!(
                "{} é {} no {}: {var} = {}.",
                cap(&f.the()),
                f.sign(v.sign() == Some(std::cmp::Ordering::Less)),
                quads.join(" e no "),
                list(&names)
            ),
            lines(lines_of(f, &us, v)),
            Some(QUAD_WHY),
        ));
    }
    Ok(us)
}

/// `f(kx) = v` em [0, 2π].
fn points(f: F, k: Q, v: &R, s: &mut Vec<Step>) -> Result<Answer, String> {
    if k != Q::int(1) {
        return Err("equação em [0, 2π] com kx".into());
    }
    let mut us = one_turn(f, "x", v, s)?;
    if us.first() == Some(&Q::ZERO) {
        us.push(Q::int(2));
        s.push(step("2π é o mesmo ponto que 0 e também está no intervalo.".into(), None, None));
    }
    Ok(Answer::Points(us))
}

/// A solução geral de `f(kx) = v`.
fn general(f: F, k: Q, v: &R, s: &mut Vec<Step>) -> Result<Answer, String> {
    let var = if k == Q::int(1) { "x" } else { "u" };
    if k != Q::int(1) {
        s.push(step(
            format!("Chame u = {}x.", q_node(k).text()),
            math(eq(fnode(f, Node::Var { v: 'u' }), v.node())),
            None,
        ));
    }
    let us = one_turn(f, var, v, s)?;
    if us.is_empty() {
        return Ok(Answer::Points(us));
    }
    // Pontos igualmente espaçados: um passo só.
    let n = Q::int(us.len() as i64);
    let gap = qd(Q::int(2), n)?;
    let even = us.windows(2).all(|w| qs(w[1], w[0]).ok() == Some(gap));
    let (base, step_u) = if even { (vec![us[0]], gap) } else { (us.clone(), Q::int(2)) };
    let sol_u = general_node(&base, step_u);
    let say = if even && us.len() > 1 {
        format!("Esses pontos se repetem a cada {}; com k inteiro:", ang(gap).text())
    } else {
        "Somando voltas inteiras, com k inteiro:".to_string()
    };
    let sol_u = if k == Q::int(1) {
        sol_u
    } else {
        rename(&sol_u, 'x', 'u')
    };
    s.push(step(say, math(sol_u), Some(REPEAT_WHY)));
    let base_x: Vec<Q> = base.iter().map(|b| qd(*b, k)).collect::<Result<_, _>>()?;
    let step_x = qd(step_u, k)?;
    if k != Q::int(1) {
        s.push(step(
            format!("Divida por {}.", q_node(k).text()),
            math(general_node(&base_x, step_x)),
            None,
        ));
    }
    Ok(Answer::General {
        base: base_x,
        step: step_x,
    })
}

fn rename(n: &Node, from: char, to: char) -> Node {
    match n {
        Node::Var { v } if *v == from => Node::Var { v: to },
        Node::Eq { items } => Node::Eq {
            items: items.iter().map(|i| rename(i, from, to)).collect(),
        },
        Node::Or { items } => Node::Or {
            items: items.iter().map(|i| rename(i, from, to)).collect(),
        },
        n => n.clone(),
    }
}

/// `Onde tan x > 0 em [0, 2π]?`: o sinal em cada quadrante.
fn signs(n: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let (l, op) = match n {
        Node::Gt { a, .. } => ((**a).clone(), ">"),
        Node::Rel { items, ops } if items.len() == 2 => (items[0].clone(), ops[0].as_str()),
        _ => return Err(format!("não sei ler {}", n.text())),
    };
    let (f, k) = fun_of(&l)?;
    if k != Q::int(1) {
        return Err("sinal com kx".into());
    }
    let want_pos = op == ">";
    let mut quads = Vec::new();
    let mut desc = Vec::new();
    for i in 0..4 {
        let mid = Q::new(2 * i + 1, 4);
        let v = value(f, mid)?.ok_or("valor estranho")?;
        let pos = v.sign() == Some(std::cmp::Ordering::Greater);
        desc.push(format!("{}: {}", ordinal(i as u8 + 1), if pos { "+" } else { "−" }));
        if pos == want_pos {
            quads.push(i);
        }
    }
    s.push(step(
        format!("O sinal só muda nos eixos. Por quadrante, {} x tem sinal {}.", f.name(), desc.join(", ")),
        None,
        Some(QUAD_WHY),
    ));
    // Junta quadrantes vizinhos quando a ponta entre eles também serve.
    let mut iv: Vec<(Q, Q)> = Vec::new();
    for i in quads {
        let (a, b) = (Q::new(i, 2), Q::new(i + 1, 2));
        if let Some(last) = iv.last_mut()
            && last.1 == a {
                let edge = value(f, a)?;
                let ok = edge.is_some_and(|e| e.sign() == Some(if want_pos { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less }));
                if ok {
                    last.1 = b;
                    continue;
                }
            }
        iv.push((a, b));
    }
    s.push(step(
        format!(
            "Ficam os quadrantes com {} x {op} 0, sem as pontas onde {} x é 0 ou não existe.",
            f.name(),
            f.name()
        ),
        math(open_node(&iv)),
        None,
    ));
    Ok(Answer::Open(iv))
}

/// Uma conta só com ângulos da tabela.
pub(super) fn numeric(n: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let mut fs = Vec::new();
    funs(n, &mut fs);
    if fs.len() == 1 && matches!(n, Node::Fun { .. }) {
        let (f, a) = fs[0];
        return Ok(match value_steps(f, a, s)? {
            Some(v) => Answer::Num(v),
            None => Answer::None,
        });
    }
    let mut ls = Vec::new();
    for (f, a) in &fs {
        match value(*f, *a)? {
            Some(v) => ls.push(eq(fnode(*f, ang(*a)), v.node())),
            None => {
                s.push(step(format!("{} não existe.", fnode(*f, ang(*a)).text()), None, Some(TAN_WHY)));
                return Ok(Answer::None);
            }
        }
    }
    s.push(step("Os valores da tabela.".into(), lines(ls), Some(TABLE_WHY)));
    let v = ev(n, &[])?.ok_or("conta que não existe")?;
    let sub = put(n, At::Free)?.ok_or("conta que não existe")?;
    s.push(step("Troque e faça a conta.".into(), math(chain(vec![sub, v.node()])), None));
    Ok(Answer::Num(v))
}

// ---------- Simplificar em x ----------

/// Seno e cosseno de x como letras: `s` e `c`; `t` para a tangente.
fn letters(n: &Node) -> Option<Node> {
    Some(match n {
        Node::Fun { name, arg } if **arg == x() => Node::Var {
            v: match F::of(name)? {
                F::Sen => 's',
                F::Cos => 'c',
                F::Tan => 't',
            },
        },
        Node::Fun { .. } => return None,
        Node::Pow { base, exp } => Node::Pow {
            base: Box::new(letters(base)?),
            exp: exp.clone(),
        },
        Node::Neg { e } => Node::minus(letters(e)?),
        Node::Group { e } => group(letters(e)?),
        Node::Mul { items, dots } => Node::Mul {
            items: items.iter().map(letters).collect::<Option<_>>()?,
            dots: dots.clone(),
        },
        Node::Sum { items, ops } => Node::Sum {
            items: items.iter().map(letters).collect::<Option<_>>()?,
            ops: ops.clone(),
        },
        Node::Num { .. } => n.clone(),
        _ => return None,
    })
}

pub(super) fn poly(n: &Node) -> Option<Poly> {
    Poly::of(&letters(n)?).ok()
}

pub(super) fn poly_of(ts: &[(i64, &[(char, u32)])]) -> Poly {
    let terms: Vec<(Q, Vec<(char, u32)>)> = ts.iter().map(|(c, m)| (Q::int(*c), m.to_vec())).collect();
    Poly::from_terms(&terms).unwrap_or_default()
}

/// Expoentes de sen, cos e tan num produto ou quociente: `sen x tan x` → (1, 0, 1).
fn mono(n: &Node) -> Option<(i32, i32, i32)> {
    match n {
        Node::Fun { name, arg } if **arg == x() => Some(match F::of(name)? {
            F::Sen => (1, 0, 0),
            F::Cos => (0, 1, 0),
            F::Tan => (0, 0, 1),
        }),
        Node::Pow { base, exp } => {
            let Node::Num { v } = **exp else { return None };
            let (a, b, c) = mono(base)?;
            let k = i32::try_from(v).ok()?;
            Some((a * k, b * k, c * k))
        }
        Node::Group { e } => mono(e),
        Node::Mul { items, .. } => items.iter().try_fold((0, 0, 0), |acc, it| {
            let (a, b, c) = mono(it)?;
            Some((acc.0 + a, acc.1 + b, acc.2 + c))
        }),
        Node::Frac { num, den } => {
            let (a, b, c) = mono(num)?;
            let (d, e, f) = mono(den)?;
            Some((a - d, b - e, c - f))
        }
        _ => None,
    }
}

/// `sen²x · cos x` com expoentes que podem ser negativos: o que é negativo vai para baixo.
fn mono_node(s: i32, c: i32) -> Node {
    let side = |s: i32, c: i32| -> Option<Node> {
        let mut items = Vec::new();
        if s > 0 {
            items.push(fpow(F::Sen, x(), s as u64));
        }
        if c > 0 {
            items.push(fpow(F::Cos, x(), c as u64));
        }
        match items.len() {
            0 => None,
            1 => items.pop(),
            n => Some(Node::Mul {
                items,
                dots: vec![false; n - 1],
            }),
        }
    };
    let top = side(s.max(0), c.max(0)).unwrap_or_else(|| Node::num(1));
    match side((-s).max(0), (-c).max(0)) {
        Some(den) => Node::Frac {
            num: Box::new(top),
            den: Box::new(den),
        },
        None => top,
    }
}

/// Troca `tan x` por `sen x/cos x`.
fn untan(n: &Node) -> Node {
    let st = || Node::Frac {
        num: Box::new(fnode(F::Sen, x())),
        den: Box::new(fnode(F::Cos, x())),
    };
    match n {
        Node::Fun { name, arg } if name == "tan" && **arg == x() => group(st()),
        Node::Pow { base, exp } => Node::Pow {
            base: Box::new(untan(base)),
            exp: exp.clone(),
        },
        Node::Mul { items, .. } => Node::Mul {
            items: items.iter().map(untan).collect(),
            dots: vec![true; items.len() - 1],
        },
        Node::Frac { num, den } => Node::Frac {
            num: Box::new(match untan(num) {
                Node::Group { e } => *e,
                n => n,
            }),
            den: Box::new(match untan(den) {
                Node::Group { e } => *e,
                n => n,
            }),
        },
        n => n.clone(),
    }
}

/// `sen(a ± x)` com a múltiplo de π/2: o ponto do círculo, por simetria.
fn shift(n: &Node, s: &mut Vec<Step>) -> Result<Option<Node>, String> {
    let Node::Fun { name, arg } = n else { return Ok(None) };
    let Some(f) = F::of(name) else { return Ok(None) };
    let Some((e, b)) = lin(arg) else { return Ok(None) };
    let twice = qm(b, Q::int(2))?;
    if !(e == Q::int(1) || e == Q::int(-1)) || !twice.is_integer() || (e == Q::int(1) && b == Q::ZERO) {
        return Ok(None);
    }
    let minus = e == Q::int(-1);
    // (cos, sen) como (±1, s/c): 'c' é cos x, 's' é sen x.
    let mut p: [(i8, char); 2] = [(1, 'c'), (if minus { -1 } else { 1 }, 's')];
    for _ in 0..twice.num.rem_euclid(4) {
        p = [(-p[1].0, p[1].1), p[0]];
    }
    let side = |(sg, c): (i8, char)| {
        let n = fnode(if c == 'c' { F::Cos } else { F::Sen }, x());
        if sg < 0 { Node::minus(n) } else { n }
    };
    let say = match (minus, b.num, b.den) {
        (true, 0, _) => "O ponto de −x é o reflexo do ponto de x no eixo horizontal.",
        (true, 1, 1) => "O ponto de π − x é o reflexo do ponto de x no eixo vertical.",
        (false, 1, 1) => "O ponto de π + x é o oposto do ponto de x, do outro lado do centro.",
        (true, 2, 1) => "2π − x é −x mais uma volta, o mesmo ponto: o reflexo do ponto de x no eixo horizontal.",
        (true, 1, 2) => "π/2 − x é o complementar de x: o seno e o cosseno trocam de lugar.",
        _ => "O ponto gira um múltiplo de π/2.",
    };
    let pt = Node::Tuple {
        items: vec![side(p[0]), side(p[1])],
    };
    s.push(step(say.to_string(), math(pt), Some(CIRCLE_WHY)));
    let r = match f {
        F::Cos => side(p[0]),
        F::Sen => side(p[1]),
        F::Tan => {
            if p[0].1 != 'c' {
                return Err("tangente que vira cotangente".into());
            }
            let sg = p[0].0 * p[1].0;
            let t = fnode(F::Tan, x());
            let r = if sg < 0 { Node::minus(t) } else { t };
            s.push(step(
                "tan = sen/cos.".into(),
                math(chain(vec![
                    n.clone(),
                    Node::Frac {
                        num: Box::new(fnode(F::Sen, (**arg).clone())),
                        den: Box::new(fnode(F::Cos, (**arg).clone())),
                    },
                    Node::Frac {
                        num: Box::new(side(p[1])),
                        den: Box::new(side(p[0])),
                    },
                    r.clone(),
                ])),
                Some(TAN_WHY),
            ));
            return Ok(Some(r));
        }
    };
    s.push(step(
        format!("O {} é a {} coordenada.", f.long(), if f == F::Cos { "primeira" } else { "segunda" }),
        math(eq(n.clone(), r.clone())),
        None,
    ));
    Ok(Some(r))
}

/// As simplificações da lista: simetrias, sen² + cos² = 1 e tan = sen/cos.
fn simplify(n: &Node, s: &mut Vec<Step>) -> Result<Node, String> {
    if let Some(r) = shift(n, s)? {
        return Ok(r);
    }
    let sq = |f: F| fpow(f, x(), 2);
    if let Some(p) = poly(n) {
        let one = poly_of(&[(1, &[])]);
        let s2 = poly_of(&[(1, &[('s', 2)])]);
        let c2 = poly_of(&[(1, &[('c', 2)])]);
        if p == s2.add(&c2)? {
            s.push(step("sen²x + cos²x = 1.".into(), math(chain(vec![n.clone(), Node::num(1)])), Some(PYTH_WHY)));
            return Ok(Node::num(1));
        }
        for (f, g, gp) in [(F::Sen, F::Cos, &c2), (F::Cos, F::Sen, &s2)] {
            if p == one.add(&gp.neg())? {
                s.push(step(
                    format!("De sen²x + cos²x = 1, passando {}²x para o outro lado.", g.name()),
                    math(chain(vec![n.clone(), sq(f)])),
                    Some(PYTH_WHY),
                ));
                return Ok(sq(f));
            }
        }
    }
    if let Some((a, b, c)) = mono(n) {
        let mut cur = n.clone();
        if c != 0 {
            let u = untan(n);
            s.push(step("Troque tan x por sen x/cos x.".into(), math(chain(vec![n.clone(), u.clone()])), Some(TAN_WHY)));
            cur = u;
        }
        let (sa, ca) = (a + c, b - c);
        if sa > 0 && sa == -ca && c == 0 {
            let r = fpow(F::Tan, x(), sa as u64);
            let mid = Node::Pow {
                base: Box::new(group(Node::Frac {
                    num: Box::new(fnode(F::Sen, x())),
                    den: Box::new(fnode(F::Cos, x())),
                })),
                exp: Box::new(Node::num(sa as u64)),
            };
            s.push(step("sen/cos é a tangente.".into(), math(chain(vec![cur, mid, r.clone()])), Some(TAN_WHY)));
            return Ok(r);
        }
        let r = mono_node(sa, ca);
        s.push(step("Junte e cancele o que se repete em cima e embaixo.".into(), math(chain(vec![cur, r.clone()])), None));
        return Ok(r);
    }
    Err(format!("não sei simplificar {}", n.text()))
}
