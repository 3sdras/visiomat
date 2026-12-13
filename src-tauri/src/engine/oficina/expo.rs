//! Expoentes negativos e fracionários (tópico 05): potências, raízes e as regras de mesma base, passo a passo.

use std::collections::BTreeMap;

use super::expand::{chain, group};
use super::mono::{factors, glue, iroot, q_node};
use super::node::Node;
use super::typst::{self, Item};
use super::{Show, Step};
use crate::engine::q::Q;

/// Uma letra, ou o módulo dela (`|x|`, quando a letra pode ser negativa).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Atom {
    V(char),
    Abs(char),
}

/// `c · x^e · y^f…`, com expoentes racionais diferentes de zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    c: Q,
    ex: BTreeMap<Atom, Q>,
}

/// A resposta: uma soma de termos, ou "não existe".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Val {
    Terms(Vec<Term>),
    /// `real`: "não existe nos reais" (raiz par de negativo); senão, divisão por zero.
    No { real: bool },
}

/// O número, quando a resposta é um só (a lista 09 usa as potências do tópico 05).
pub fn number(v: &Val) -> Option<Q> {
    match v {
        Val::Terms(ts) if ts.is_empty() => Some(Q::ZERO),
        Val::Terms(ts) if ts.len() == 1 && ts[0].ex.is_empty() => Some(ts[0].c),
        _ => None,
    }
}

enum Fail {
    No { real: bool },
    Bad(String),
}

impl From<String> for Fail {
    fn from(e: String) -> Fail {
        Fail::Bad(e)
    }
}

type Res<T> = Result<T, Fail>;

const NEG_WHY: &str = "Cada vez que o expoente desce 1, divide-se pela base: 2² = 4, 2¹ = 2, 2⁰ = 1, 2⁻¹ = 1/2, \
                       2⁻² = 1/4. Por isso a⁻ⁿ = 1/aⁿ.";
const FRAC_WHY: &str = "a^(1/n) é a raiz de índice n: (a^(1/2))² = a^(1/2 · 2) = a, como (√a)² = a. Em a^(m/n), o \
                        denominador n é o índice da raiz e o numerador m é a potência: a^(m/n) = ⁿ√(aᵐ) = (ⁿ√a)ᵐ.";
const ZERO_WHY: &str = "x³/x³ = 1, e também x³/x³ = x^(3 − 3) = x⁰. Por isso x⁰ = 1, para x ≠ 0.";
const ZERO_DIV_WHY: &str = "1/0 seria um número que vezes 0 dá 1. Isso não existe: qualquer número vezes 0 dá 0.";
const EVEN_NEG_WHY: &str = "Nenhum número real ao quadrado dá negativo: 2² = 4 e (−2)² = 4. Por isso √(−4) não existe \
                            nos reais. Com índice ímpar pode: ∛(−8) = −2, porque (−2)³ = −8.";
const SAME_WHY: &str = "x² · x³ = (x · x) · (x · x · x) = x⁵: na multiplicação de mesma base, os expoentes se somam. \
                        A regra continua valendo com expoentes negativos e fracionários.";
const DIV_WHY: &str = "x⁵/x² = (x · x · x · x · x)/(x · x) = x³: na divisão de mesma base, os expoentes se subtraem. \
                       E x²/x⁵ = x⁻³ = 1/x³.";
const POW_WHY: &str = "(x²)³ = x² · x² · x² = x^(2 + 2 + 2) = x⁶: potência de potência multiplica os expoentes.";
const ROOT_WHY: &str = "Raiz de índice n é o expoente 1/n: √(x⁴) = (x⁴)^(1/2) = x^(4 · 1/2) = x². Dentro da raiz, \
                        divida o expoente pelo índice.";
const ABS_WHY: &str = "A raiz quadrada nunca dá negativo. Se x = −3: √((−3)²) = √9 = 3, que é |−3|, e não −3. Com x \
                       real qualquer, √(x²) = |x|.";
const LIKE_WHY: &str = "Somar não mexe no expoente: a⁻¹ + a⁻¹ = 2a⁻¹ = 2/a, e não a⁻². Só se juntam parcelas com a \
                        mesma letra e o mesmo expoente; os expoentes se somam ao multiplicar, não ao somar.";
const FRONT_WHY: &str = "O expoente pega só o que está colado nele: −2⁻² = −(2⁻²). Com parênteses é outra conta: \
                         (−2)⁻² = 1/4.";

// ---------- Valores ----------

fn bad(e: &str) -> Fail {
    Fail::Bad(e.to_string())
}

fn mul_q(a: Q, b: Q) -> Res<Q> {
    a.checked_mul(b).ok_or_else(|| bad("número grande demais"))
}

fn add_q(a: Q, b: Q) -> Res<Q> {
    a.checked_add(b).ok_or_else(|| bad("número grande demais"))
}

/// `1/q`, com q ≠ 0.
fn inv_q(q: Q) -> Q {
    Q::new(q.num.signum() * q.den as i64, q.num.unsigned_abs())
}

fn pow_q(q: Q, k: u64) -> Res<Q> {
    let mut r = Q::int(1);
    for _ in 0..k {
        r = mul_q(r, q)?;
    }
    Ok(r)
}

impl Term {
    fn num(c: Q) -> Term {
        Term { c, ex: BTreeMap::new() }
    }

    fn var(v: char) -> Term {
        Term {
            c: Q::int(1),
            ex: BTreeMap::from([(Atom::V(v), Q::int(1))]),
        }
    }

    fn mul(&self, o: &Term) -> Res<Term> {
        let mut ex = self.ex.clone();
        for (a, e) in &o.ex {
            let s = add_q(ex.get(a).copied().unwrap_or(Q::ZERO), *e)?;
            if s == Q::ZERO {
                ex.remove(a);
            } else {
                ex.insert(*a, s);
            }
        }
        Ok(Term { c: mul_q(self.c, o.c)?, ex })
    }

    fn neg(&self) -> Term {
        Term {
            c: -self.c,
            ex: self.ex.clone(),
        }
    }
}

/// `t^e`. Raiz par de negativo e divisão por zero não existem; raiz que não dá exata não entra nas listas.
fn raise(t: &Term, e: Q) -> Res<Term> {
    if e == Q::ZERO {
        return Ok(Term::num(Q::int(1)));
    }
    if t.c == Q::ZERO {
        return if e.is_negative() { Err(Fail::No { real: false }) } else { Ok(t.clone()) };
    }
    let (p, q) = (e.num, u32::try_from(e.den).map_err(|_| bad("expoente grande demais"))?);
    if t.c.is_negative() && q % 2 == 0 {
        return Err(Fail::No { real: true });
    }
    let top = iroot(t.c.num.unsigned_abs(), q).ok_or_else(|| bad("a raiz não dá exata"))?;
    let bottom = iroot(t.c.den, q).ok_or_else(|| bad("a raiz não dá exata"))?;
    let base = Q::new(i64::try_from(top).map_err(|_| bad("número grande demais"))?, bottom);
    let mut c = pow_q(base, p.unsigned_abs())?;
    if p < 0 {
        c = inv_q(c);
    }
    if t.c.is_negative() && p % 2 != 0 {
        c = -c;
    }
    let mut ex = BTreeMap::new();
    for (a, x) in &t.ex {
        ex.insert(*a, mul_q(*x, e)?);
    }
    Ok(Term { c, ex })
}

/// Junta as parcelas iguais e põe numa ordem fixa, para comparar.
fn canon(ts: &[Term]) -> Res<Vec<Term>> {
    let mut out: Vec<Term> = Vec::new();
    for t in ts {
        match out.iter_mut().find(|o| o.ex == t.ex) {
            Some(o) => o.c = add_q(o.c, t.c)?,
            None => out.push(t.clone()),
        }
    }
    out.retain(|t| t.c != Q::ZERO);
    out.sort_by_key(|t| tnode(t).text());
    Ok(out)
}

// ---------- Como aparece ----------

fn atom_node(a: Atom) -> Node {
    match a {
        Atom::V(v) => Node::Var { v },
        Atom::Abs(v) => Node::Abs {
            e: Box::new(Node::Var { v }),
        },
    }
}

/// Entre parênteses quando não é uma letra ou um número positivo sozinhos.
fn wrapb(n: &Node) -> Node {
    match n {
        Node::Var { .. } | Node::Num { .. } | Node::Group { .. } | Node::Abs { .. } => n.clone(),
        n => group(n.clone()),
    }
}

/// Um fator numa multiplicação com `·`: só negativo e soma vão entre parênteses.
fn fwrap(n: Node) -> Node {
    match n {
        Node::Neg { .. } | Node::Sum { .. } => group(n),
        n => n,
    }
}

/// Negativo entre parênteses, numa soma ou num produto de expoentes: `2 + (−5)`.
fn wrapneg(n: Node) -> Node {
    match n {
        Node::Neg { .. } => group(n),
        n => n,
    }
}

fn pw(base: &Node, e: Q) -> Node {
    Node::Pow {
        base: Box::new(base.clone()),
        exp: Box::new(q_node(e)),
    }
}

fn apow(a: Atom, e: Q) -> Node {
    if e == Q::int(1) { atom_node(a) } else { pw(&atom_node(a), e) }
}

fn root(k: u32, e: Node) -> Node {
    Node::Root { index: k, e: Box::new(e) }
}

fn frac1(den: Node) -> Node {
    Node::Frac {
        num: Box::new(Node::num(1)),
        den: Box::new(den),
    }
}

/// Sem expoente negativo nem fracionário: `1/(a√a)`, `b∛b`, `−1/8`, `2/a`.
fn tnode(t: &Term) -> Node {
    if t.c == Q::ZERO {
        return Node::num(0);
    }
    let (mut up, mut down) = (Vec::new(), Vec::new());
    for (a, e) in &t.ex {
        let m = if e.is_negative() { -*e } else { *e };
        let (k, r) = (m.num as u64 / m.den, m.num as u64 % m.den);
        let side = if e.is_negative() { &mut down } else { &mut up };
        if k > 0 {
            side.push(apow(*a, Q::int(k as i64)));
        }
        if r > 0 {
            side.push(root(m.den as u32, apow(*a, Q::int(r as i64))));
        }
    }
    let n = t.c.num.unsigned_abs();
    if n != 1 || up.is_empty() {
        up.insert(0, Node::num(n));
    }
    if t.c.den != 1 {
        down.insert(0, Node::num(t.c.den));
    }
    let top = glue(up);
    let node = if down.is_empty() {
        top
    } else {
        Node::Frac {
            num: Box::new(top),
            den: Box::new(glue(down)),
        }
    };
    if t.c.is_negative() { Node::minus(node) } else { node }
}

fn sum_node(ts: &[Term]) -> Node {
    let Some(first) = ts.first() else {
        return Node::num(0);
    };
    if ts.len() == 1 {
        return tnode(first);
    }
    let mut items = vec![tnode(first)];
    let mut ops = Vec::new();
    for t in &ts[1..] {
        if t.c.is_negative() {
            ops.push("−".to_string());
            items.push(tnode(&t.neg()));
        } else {
            ops.push("+".to_string());
            items.push(tnode(t));
        }
    }
    Node::Sum { items, ops }
}

pub fn answer_text(v: &Val) -> String {
    match v {
        Val::Terms(ts) => sum_node(ts).text(),
        Val::No { real: false } => "não existe".into(),
        Val::No { real: true } => "não existe nos reais".into(),
    }
}

fn root_name(k: u32) -> String {
    match k {
        2 => "a raiz quadrada".into(),
        3 => "a raiz cúbica".into(),
        k => format!("a raiz de índice {k}"),
    }
}

// ---------- Ler ----------

/// O expoente escrito: `3`, `−2`, `1/2`, `−2/3`.
fn exp_q(n: &Node) -> Option<Q> {
    match n {
        Node::Num { v } => Some(Q::int(i64::try_from(*v).ok()?)),
        Node::Neg { e } => exp_q(e).map(|q| -q),
        Node::Group { e } => exp_q(e),
        Node::Frac { num, den } => {
            let (a, b) = (exp_q(num)?, exp_q(den)?);
            (a.is_integer() && b.is_integer() && b.num > 0).then(|| Q::new(a.num, b.num as u64))
        }
        _ => None,
    }
}

/// Um termo escrito, sem conta a fazer: `25x²`, `−x³`, `(2x)`, `8`.
fn written(n: &Node) -> Option<Term> {
    match n {
        Node::Num { v } => Some(Term::num(Q::int(i64::try_from(*v).ok()?))),
        Node::Var { v } => Some(Term::var(*v)),
        Node::Pow { base, exp } => match (&**base, &**exp) {
            (Node::Var { v }, Node::Num { v: e }) if *e > 0 => raise(&Term::var(*v), Q::int(i64::try_from(*e).ok()?)).ok(),
            _ => None,
        },
        Node::Neg { e } => written(e).map(|t| t.neg()),
        Node::Group { e } => written(e),
        Node::Mul { items, dots } if dots.iter().all(|d| !d) => {
            let mut t = Term::num(Q::int(1));
            for (i, it) in items.iter().enumerate() {
                if i > 0 && matches!(it, Node::Num { .. }) {
                    return None;
                }
                t = t.mul(&written(it)?).ok()?;
            }
            Some(t)
        }
        _ => None,
    }
}

/// Uma resposta do gabarito: `$destaque(1/(2x))$`, `$b root(3, b)$`, `não existe nos reais`.
pub fn parse_answer(s: &str) -> Result<Val, String> {
    let s = s.trim();
    if s.starts_with("não existe") {
        return Ok(Val::No {
            real: s.contains("reais"),
        });
    }
    let n = typst::expr(s.trim_matches('$'))?;
    match eval(&n, &Cx::default(), &mut Vec::new()) {
        Ok(ts) => Ok(Val::Terms(canon(&ts).map_err(fail_text)?)),
        Err(f) => Err(fail_text(f)),
    }
}

fn fail_text(f: Fail) -> String {
    match f {
        Fail::No { .. } => "não existe".into(),
        Fail::Bad(e) => e,
    }
}

// ---------- Resolver ----------

#[derive(Default)]
struct Cx {
    /// "com x real qualquer": a letra pode ser negativa.
    any_sign: bool,
}

pub fn solve(item: &Item) -> Result<(Val, Vec<Step>), String> {
    let cx = Cx {
        any_sign: item.cond_text.contains("real"),
    };
    let mut s = Vec::new();
    let v = match eval(&item.node, &cx, &mut s) {
        Ok(ts) => Val::Terms(canon(&ts).map_err(fail_text)?),
        Err(Fail::No { real }) => Val::No { real },
        Err(Fail::Bad(e)) => return Err(e),
    };
    if s.is_empty() {
        s.push(step(format!("{} já está simplificado.", item.node.text()), None, None));
    }
    let text = answer_text(&v);
    let node = match &v {
        Val::Terms(ts) => Some(sum_node(ts)),
        Val::No { .. } => None,
    };
    s.push(step(format!("Resposta: {text}."), Some(Show::Answer { text, node }), None));
    Ok((v, s))
}

fn step(say: String, show: Option<Show>, why: Option<&str>) -> Step {
    Step {
        say,
        show,
        why: why.map(String::from),
    }
}

fn math(n: Node) -> Option<Show> {
    Some(Show::Math { node: n })
}

/// Um passo com a cadeia de igualdades; se a conta não existe, o passo vai e a solução para aí.
fn push<T>(s: &mut Vec<Step>, nodes: Vec<Node>, say: String, why: Option<&str>, end: Res<T>) -> Res<T> {
    s.push(step(say, math(chain(nodes)), why));
    end
}

fn one(n: &Node, cx: &Cx, s: &mut Vec<Step>) -> Res<Term> {
    let ts = eval(n, cx, s)?;
    match canon(&ts)?.as_slice() {
        [] => Ok(Term::num(Q::ZERO)),
        [t] => Ok(t.clone()),
        _ => Err(bad("esperava um termo só")),
    }
}

fn eval(n: &Node, cx: &Cx, s: &mut Vec<Step>) -> Res<Vec<Term>> {
    if let Some(t) = written(n) {
        return Ok(vec![t]);
    }
    match n {
        Node::Group { e } => eval(e, cx, s),
        Node::Neg { e } => negate(e, cx, s).map(|t| vec![t]),
        Node::Sum { items, ops } => add(n, items, ops, cx, s),
        Node::Mul { items, dots } => multiply(n, &factors(items, dots), cx, s).map(|t| vec![t]),
        Node::Frac { num, den } => divide(n, num, den, cx, s).map(|t| vec![t]),
        Node::Pow { base, exp } => power(n, base, exp, cx, s).map(|t| vec![t]),
        Node::Root { index, e } => radical(n, *index, e, cx, s).map(|t| vec![t]),
        Node::Abs { e } => match &**e {
            Node::Var { v } => Ok(vec![Term {
                c: Q::int(1),
                ex: BTreeMap::from([(Atom::Abs(*v), Q::int(1))]),
            }]),
            _ => Err(bad("módulo estranho")),
        },
        _ => Err(Fail::Bad(format!("não sei simplificar {}", n.text()))),
    }
}

// ---------- O − da frente ----------

fn negate(e: &Node, cx: &Cx, s: &mut Vec<Step>) -> Res<Term> {
    if let Node::Pow { base, exp } = e {
        let n = Node::minus(e.clone());
        let split = Node::minus(group(e.clone()));
        s.push(step(
            format!(
                "O expoente {} pega só o {}; o − fica de fora: {}.",
                exp.text(),
                base.text(),
                eq(&n, &split)
            ),
            math(chain(vec![n, split])),
            Some(FRONT_WHY),
        ));
    }
    let t = one(e, cx, s)?;
    let m = t.neg();
    let shown = Node::minus(wrapb(&tnode(&t)));
    let why = None;
    push(
        s,
        vec![shown.clone(), tnode(&m)],
        format!("Agora o − da frente: {} = {}.", shown.text(), tnode(&m).text()),
        why,
        Ok(m),
    )
}

// ---------- Elevar ----------

/// O que sai de `base^e`: as contas em cadeia (a primeira é `base^e`), a frase e o valor.
struct Chain {
    nodes: Vec<Node>,
    say: String,
    why: Option<&'static str>,
    /// Não há conta a mostrar: `x³ = x³`, `x¹ = x`.
    plain: bool,
    end: Res<Term>,
}

impl Chain {
    fn push_to(self, s: &mut Vec<Step>, before: Vec<Node>, say: String, why: Option<&'static str>) -> Res<Term> {
        let mut nodes = before;
        nodes.extend(self.nodes);
        let say = if self.plain { say } else { format!("{say} {}", self.say).trim().to_string() };
        push(s, nodes, say, why.or(self.why), self.end)
    }
}

fn power(n: &Node, base: &Node, exp: &Node, cx: &Cx, s: &mut Vec<Step>) -> Res<Term> {
    let e = exp_q(exp).ok_or_else(|| bad("expoente estranho"))?;
    // Potência de potência: `(x³)⁻²`, `(√x)⁻¹`.
    match base.inner() {
        Node::Pow { base: b2, exp: e2 } if exp_q(e2).is_some() => {
            let e2q = exp_q(e2).unwrap_or(Q::ZERO);
            return pow_of_pow(n, b2, e2q, e, None, cx, s);
        }
        Node::Root { index, e: inner } if matches!(**inner, Node::Var { .. }) => {
            let e2q = Q::new(1, u64::from(*index));
            let as_pow = Node::Pow {
                base: Box::new(group(pw(inner, e2q))),
                exp: Box::new(q_node(e)),
            };
            return pow_of_pow(n, inner, e2q, e, Some(as_pow), cx, s);
        }
        _ => {}
    }
    let mut before = vec![n.clone()];
    let mut say = String::new();
    let (b, bn) = match written(base) {
        Some(t) => (t, wrapb(base)),
        None => {
            let t = one(base, cx, s)?;
            let bn = wrapb(&tnode(&t));
            (t, bn)
        }
    };
    if q_node(e).text() != exp.text() {
        say = format!("Simplifique o expoente: {} = {}.", exp.text(), q_node(e).text());
        before.push(pw(&bn, e));
    }
    let ch = apply(&bn, &b, e);
    if ch.nodes.len() == 1 && say.is_empty() {
        return ch.end;
    }
    let first = if say.is_empty() { ch.say.clone() } else { say };
    let plain = ch.plain;
    let mut ch = ch;
    ch.plain = true;
    let say = if plain || first == ch.say { first } else { format!("{first} {}", ch.say) };
    ch.push_to(s, before, say, None)
}

fn pow_of_pow(
    n: &Node,
    b2: &Node,
    e2: Q,
    e: Q,
    rewritten: Option<Node>,
    cx: &Cx,
    s: &mut Vec<Step>,
) -> Res<Term> {
    let b = one(b2, cx, &mut Vec::new())?;
    let total = mul_q(e2, e)?;
    let bn = wrapb(b2);
    let prod = Node::Mul {
        items: vec![wrapneg(q_node(e2)), wrapneg(q_node(e))],
        dots: vec![true],
    };
    let mut before = vec![n.clone()];
    let mut say = String::new();
    if let Some(r) = rewritten {
        say = format!("Escreva a raiz como expoente: {} = {}. ", b2_root_text(b2, e2), pw(&bn, e2).text());
        before.push(r);
    }
    before.push(Node::Pow {
        base: Box::new(bn.clone()),
        exp: Box::new(prod.clone()),
    });
    say.push_str(&format!(
        "Potência de potência: conserve a base e multiplique os expoentes, {} = {}.",
        prod.text(),
        q_node(total).text()
    ));
    apply(&bn, &b, total).push_to(s, before, say, Some(POW_WHY))
}

fn b2_root_text(b2: &Node, e2: Q) -> String {
    root(e2.den as u32, b2.clone()).text()
}

/// `bn^e`, com `b` o valor da base `bn` (já entre parênteses se precisar).
fn apply(bn: &Node, b: &Term, e: Q) -> Chain {
    let start = pw(bn, e);
    let inner = bn.inner().clone();
    if e == Q::ZERO {
        return Chain {
            say: format!("Todo número diferente de zero elevado a 0 dá 1: {} = 1.", start.text()),
            nodes: vec![start, Node::num(1)],
            why: Some(ZERO_WHY),
            plain: false,
            end: Ok(Term::num(Q::int(1))),
        };
    }
    if e == Q::int(1) {
        return Chain {
            say: format!("Expoente 1: fica a própria base, {} = {}.", start.text(), tnode(b).text()),
            nodes: vec![start, inner, tnode(b)],
            why: None,
            plain: true,
            end: Ok(b.clone()),
        };
    }
    if e.is_negative() {
        return negative(bn, b, e);
    }
    if e.is_integer() {
        return integer(bn, b, e);
    }
    fractional(bn, b, e)
}

fn negative(bn: &Node, b: &Term, e: Q) -> Chain {
    let start = pw(bn, e);
    let pos = -e;
    let pos_shown = if pos == Q::int(1) { bn.inner().clone() } else { pw(bn, pos) };
    if b.c == Q::ZERO {
        return Chain {
            say: format!(
                "Expoente negativo: {} = {}. Não existe divisão por zero: {} não existe.",
                start.text(),
                chain(vec![frac1(pos_shown.clone()), frac1(Node::num(0))]).text(),
                start.text()
            ),
            nodes: vec![start, frac1(pos_shown), frac1(Node::num(0))],
            why: Some(ZERO_DIV_WHY),
            plain: false,
            end: Err(Fail::No { real: false }),
        };
    }
    let inv = raise(b, Q::int(-1));
    if let (Ok(inv), Node::Frac { .. }) = (&inv, tnode(b)) {
        let ib = wrapb(&tnode(inv));
        let sub = apply(&ib, inv, pos);
        let mut say = format!(
            "Expoente negativo inverte a fração: {} = {}.",
            start.text(),
            if pos == Q::int(1) { tnode(inv) } else { pw(&ib, pos) }.text()
        );
        if !sub.plain {
            say = format!("{say} {}", sub.say);
        }
        let mut nodes = vec![start];
        nodes.extend(sub.nodes);
        return Chain {
            nodes,
            say,
            why: Some(NEG_WHY),
            plain: false,
            end: sub.end,
        };
    }
    let sub = apply(bn, b, pos);
    let mut nodes = vec![start.clone()];
    let skip = usize::from(pos == Q::int(1));
    nodes.extend(sub.nodes.iter().skip(skip).map(|p| frac1(p.clone())));
    let end = sub.end.and_then(|r| raise(&r, Q::int(-1)));
    if let Ok(r) = &end {
        nodes.push(tnode(r));
    }
    let mut say = format!(
        "Expoente negativo: vira 1 sobre a potência com expoente positivo, {} = {}.",
        start.text(),
        frac1(pos_shown).text()
    );
    if !sub.plain {
        say = format!("{say} {}", sub.say);
    }
    Chain {
        nodes,
        say,
        why: Some(NEG_WHY),
        plain: false,
        end,
    }
}

fn integer(bn: &Node, b: &Term, e: Q) -> Chain {
    let start = pw(bn, e);
    let end = match raise(b, e) {
        Ok(t) => t,
        Err(f) => {
            return Chain {
                nodes: vec![start],
                say: String::new(),
                why: None,
                plain: true,
                end: Err(f),
            };
        }
    };
    let r = tnode(&end);
    let sign = if b.c.is_negative() {
        if e.num % 2 == 0 { " Expoente par: o resultado é positivo." } else { " Expoente ímpar: o resultado é negativo." }
    } else {
        ""
    };
    let mut nodes = vec![start.clone()];
    let say;
    if b.ex.is_empty() || b.c == Q::int(1) || b.c == Q::int(-1) {
        say = format!("{} = {}.{sign}", start.text(), r.text());
    } else {
        let mut items = vec![pw(&wrapb(&q_node(b.c)), e)];
        items.extend(b.ex.iter().map(|(a, x)| apow(*a, x.checked_mul(e).unwrap_or(*x))));
        let mid = glue(items);
        say = format!("Eleve cada fator: {} = {} = {}.", start.text(), mid.text(), r.text());
        nodes.push(mid);
    }
    let plain = start.text() == r.text();
    nodes.push(r);
    Chain {
        nodes,
        say,
        why: None,
        plain,
        end: Ok(end),
    }
}

fn fractional(bn: &Node, b: &Term, e: Q) -> Chain {
    let start = pw(bn, e);
    let inner = bn.inner().clone();
    let (p, q) = (e.num as u64, e.den as u32);
    let name = root_name(q);
    if b.ex.is_empty() {
        let rb = root(q, inner);
        if b.c.is_negative() && q % 2 == 0 {
            return Chain {
                say: format!(
                    "O expoente 1/{q} é {name}: {} = {}. Raiz de índice par de número negativo não existe nos reais.",
                    start.text(),
                    rb.text()
                ),
                nodes: vec![start, rb],
                why: Some(EVEN_NEG_WHY),
                plain: false,
                end: Err(Fail::No { real: true }),
            };
        }
        let (r1, end) = match (raise(b, Q::new(1, u64::from(q))), raise(b, e)) {
            (Ok(r1), Ok(end)) => (r1, end),
            (Err(f), _) | (_, Err(f)) => {
                return Chain {
                    nodes: vec![start],
                    say: String::new(),
                    why: None,
                    plain: true,
                    end: Err(f),
                };
            }
        };
        let odd = if b.c.is_negative() {
            format!(" Índice ímpar aceita negativo: {}, porque {} = {}.", eq(&rb, &tnode(&r1)), pw(&wrapb(&tnode(&r1)), Q::int(q as i64)).text(), inner_text(b))
        } else {
            String::new()
        };
        let (nodes, say) = if p == 1 {
            (
                vec![start.clone(), rb.clone(), tnode(&r1)],
                format!("O expoente 1/{q} é {name}: {} = {} = {}.{odd}", start.text(), rb.text(), tnode(&r1).text()),
            )
        } else {
            let a = Node::Pow {
                base: Box::new(group(rb.clone())),
                exp: Box::new(Node::num(p)),
            };
            let c = Node::Pow {
                base: Box::new(wrapb(&tnode(&r1))),
                exp: Box::new(Node::num(p)),
            };
            (
                vec![start.clone(), a.clone(), c.clone(), tnode(&end)],
                format!(
                    "No expoente {p}/{q}, o {q} é o índice da raiz e o {p} é a potência. Tire {name} primeiro, que \
                     os números ficam menores, e depois eleve: {} = {} = {} = {}.",
                    start.text(),
                    a.text(),
                    c.text(),
                    tnode(&end).text()
                ),
            )
        };
        return Chain {
            nodes,
            say,
            why: Some(FRAC_WHY),
            plain: false,
            end: Ok(end),
        };
    }
    // Com letras: a raiz da potência, `∛(b⁴)`.
    let radicand = if p == 1 { inner.clone() } else { pw(bn, Q::int(p as i64)) };
    let rn = root(q, radicand);
    let mut nodes = vec![start.clone(), rn.clone()];
    let mut say = if p == 1 {
        format!("O expoente 1/{q} é {name}: {} = {}.", start.text(), rn.text())
    } else {
        format!(
            "No expoente {p}/{q}, o {q} é o índice da raiz e o {p} é a potência: {} = {}.",
            start.text(),
            rn.text()
        )
    };
    if p > 1
        && let Ok(bp) = raise(b, Q::int(p as i64))
    {
        let alt = root(q, tnode(&bp));
        if alt.text() != rn.text() {
            say.push_str(&format!(" Como {} = {}, fica {}.", pw(bn, Q::int(p as i64)).text(), tnode(&bp).text(), alt.text()));
            nodes.push(alt);
        }
    }
    let end = match raise(b, e) {
        Ok(t) => t,
        Err(f) => {
            return Chain {
                nodes,
                say,
                why: Some(EVEN_NEG_WHY),
                plain: false,
                end: Err(f),
            };
        }
    };
    // Sai da raiz o que der: `√(a³) = √(a² · a) = a√a`.
    if b.c == Q::int(1)
        && let [(a, x)] = b.ex.iter().collect::<Vec<_>>().as_slice()
        && let Some(m) = x.checked_mul(Q::int(p as i64))
        && m.is_integer()
        && m.num > i64::from(q)
        && m.num % i64::from(q) != 0
    {
        let k = m.num / i64::from(q) * i64::from(q);
        let split = root(
            q,
            Node::Mul {
                items: vec![apow(**a, Q::int(k)), apow(**a, Q::int(m.num - k))],
                dots: vec![true],
            },
        );
        let last = nodes.last().cloned().unwrap_or_else(|| rn.clone());
        say.push_str(&format!(
            " Tire da raiz o que der: {} = {} = {}.",
            last.text(),
            split.text(),
            tnode(&end).text()
        ));
        nodes.push(split);
    } else if b.c == Q::int(-1) && q % 2 == 1 && p == 1 {
        say.push_str(&format!(
            " Índice ímpar: o − sai da raiz, {}.",
            eq(&rn, &tnode(&end))
        ));
    } else if b.c != Q::int(1) && b.c != Q::int(-1) {
        say.push_str(&format!(" {}", pieces_say(q, b)));
    }
    nodes.push(tnode(&end));
    Chain {
        nodes,
        say,
        why: Some(FRAC_WHY),
        plain: false,
        end: Ok(end),
    }
}

fn eq(a: &Node, b: &Node) -> String {
    format!("{} = {}", a.text(), b.text())
}

fn inner_text(b: &Term) -> String {
    tnode(b).text()
}

// ---------- Raízes ----------

/// `√25 = 5 e √(x²) = x`.
fn pieces(k: u32, r: &Term) -> Vec<String> {
    let mut out = Vec::new();
    if r.c != Q::int(1) && r.c != Q::int(-1) {
        let c = Term::num(r.c);
        if let Ok(v) = raise(&c, Q::new(1, u64::from(k))) {
            out.push(eq(&root(k, q_node(r.c)), &tnode(&v)));
        }
    }
    if r.c == Q::int(-1) {
        out.push("o − sai da raiz, porque o índice é ímpar".into());
    }
    for (a, x) in &r.ex {
        let one = Term {
            c: Q::int(1),
            ex: BTreeMap::from([(*a, *x)]),
        };
        if let Ok(v) = raise(&one, Q::new(1, u64::from(k))) {
            out.push(eq(&root(k, apow(*a, *x)), &tnode(&v)));
        }
    }
    out
}

fn pieces_say(k: u32, r: &Term) -> String {
    let ps = pieces(k, r);
    match ps.as_slice() {
        [one] => format!("{one}."),
        _ => format!("Tire a raiz de cada fator: {}.", ps.join(" e ")),
    }
}

fn radical(n: &Node, k: u32, e: &Node, cx: &Cx, s: &mut Vec<Step>) -> Res<Term> {
    let (r, rd) = match written(e) {
        Some(t) => (t, e.clone()),
        None => {
            let t = one(e, cx, s)?;
            let rd = tnode(&t);
            (t, rd)
        }
    };
    let shown = root(k, rd);
    let mut nodes = vec![n.clone(), shown.clone()];
    if r.c.is_negative() && k.is_multiple_of(2) {
        return push(
            s,
            nodes,
            format!("{}: raiz de índice par de número negativo não existe nos reais.", shown.text()),
            Some(EVEN_NEG_WHY),
            Err(Fail::No { real: true }),
        );
    }
    let mut v = raise(&r, Q::new(1, u64::from(k)))?;
    // Com a letra podendo ser negativa, √(x²) é |x|.
    if cx.any_sign && k.is_multiple_of(2) {
        let mut ex = BTreeMap::new();
        let mut abs = false;
        for (a, x) in v.ex {
            let was_even = r.ex.get(&a).is_some_and(|y| y.is_integer() && y.num % 2 == 0);
            match a {
                Atom::V(c) if was_even && x.is_integer() && x.num % 2 != 0 => {
                    abs = true;
                    ex.insert(Atom::Abs(c), x);
                }
                a => {
                    ex.insert(a, x);
                }
            }
        }
        v.ex = ex;
        if abs {
            nodes.push(tnode(&v));
            return push(
                s,
                nodes,
                format!(
                    "{}: como x pode ser negativo e a raiz quadrada nunca dá negativo, fica o módulo.",
                    eq(&shown, &tnode(&v))
                ),
                Some(ABS_WHY),
                Ok(v),
            );
        }
    }
    let ps = pieces(k, &r);
    if ps.len() > 1 && r.c != Q::int(-1) {
        let mut items = vec![root(k, q_node(r.c))];
        items.extend(r.ex.iter().map(|(a, x)| root(k, apow(*a, *x))));
        nodes.push(Node::Mul {
            dots: vec![true; items.len() - 1],
            items,
        });
    }
    let say = if r.ex.is_empty() {
        format!("{}.", eq(&shown, &tnode(&v)))
    } else if r.c == Q::int(-1) {
        let pos = raise(&r.neg(), Q::new(1, u64::from(k)))?;
        format!(
            "Índice ímpar: o − sai da raiz. Como {}, fica {}.",
            eq(&root(k, tnode(&r.neg())), &tnode(&pos)),
            eq(&shown, &tnode(&v))
        )
    } else if let (Q { num: 1, den: 1 }, [(_, x)]) = (r.c, r.ex.iter().collect::<Vec<_>>().as_slice()) {
        format!(
            "{}: divida o expoente pelo índice, {} ÷ {k} = {}.",
            eq(&shown, &tnode(&v)),
            q_node(**x).text(),
            q_node(x.checked_mul(Q::new(1, u64::from(k))).unwrap_or(**x)).text()
        )
    } else {
        pieces_say(k, &r)
    };
    nodes.push(tnode(&v));
    push(s, nodes, say, Some(ROOT_WHY), Ok(v))
}

// ---------- Mesma base ----------

/// `x^e`, `(2x)^e`, `2^e` ou `x`: a base e o expoente.
fn as_pow(n: &Node) -> Option<(Node, Q)> {
    match n {
        Node::Pow { base, exp } => Some((wrapb(base), exp_q(exp)?)),
        Node::Var { .. } => Some((n.clone(), Q::int(1))),
        _ => None,
    }
}

/// `x² · x⁻⁵ = x^(2 + (−5))` ou `a⁴/a⁷ = a^(4 − 7)`.
fn same_base(n: &Node, base: &Node, es: &[Q], minus: bool, cx: &Cx, s: &mut Vec<Step>) -> Res<Term> {
    let b = one(base, cx, &mut Vec::new())?;
    let mut total = es[0];
    for e in &es[1..] {
        total = add_q(total, if minus { -*e } else { *e })?;
    }
    let items: Vec<Node> = es
        .iter()
        .enumerate()
        .map(|(i, e)| if i == 0 { q_node(*e) } else { wrapneg(q_node(*e)) })
        .collect();
    let ops = vec![if minus { "−" } else { "+" }.to_string(); items.len() - 1];
    let sum = Node::Sum { items, ops };
    let before = vec![
        n.clone(),
        Node::Pow {
            base: Box::new(base.clone()),
            exp: Box::new(sum.clone()),
        },
    ];
    let say = if minus {
        format!(
            "Mesma base na divisão: conserve a base e subtraia os expoentes, {} = {}.",
            sum.text(),
            q_node(total).text()
        )
    } else {
        format!(
            "Mesma base: conserve a base e some os expoentes, {} = {}.",
            sum.text(),
            q_node(total).text()
        )
    };
    apply(base, &b, total).push_to(s, before, say, Some(if minus { DIV_WHY } else { SAME_WHY }))
}

fn same(ps: &[(Node, Q)]) -> bool {
    ps.len() > 1 && ps.iter().all(|(b, _)| b.text() == ps[0].0.text())
}

// ---------- Multiplicar e dividir ----------

fn multiply(n: &Node, fs: &[Node], cx: &Cx, s: &mut Vec<Step>) -> Res<Term> {
    if let Some(ps) = fs.iter().map(as_pow).collect::<Option<Vec<_>>>()
        && same(&ps)
    {
        let es: Vec<Q> = ps.iter().map(|p| p.1).collect();
        return same_base(n, &ps[0].0, &es, false, cx, s);
    }
    // Bases diferentes: as potências de letra ficam como estão; o resto vira número ou termo.
    let mut shown = Vec::new();
    let mut ts = Vec::new();
    let mut worked = false;
    for f in fs {
        let t = if let Some(t) = written(f) {
            shown.push(f.clone());
            t
        } else if let Some((b, e)) = as_pow(f)
            && let Node::Var { v } = b
        {
            shown.push(f.clone());
            raise(&Term::var(v), e)?
        } else {
            worked = true;
            let t = one(f, cx, s)?;
            shown.push(fwrap(tnode(&t)));
            t
        };
        ts.push(t);
    }
    let mut prod = Term::num(Q::int(1));
    for t in &ts {
        prod = prod.mul(t)?;
    }
    let mut notes = Vec::new();
    let mut multi = false;
    let coefs: Vec<Q> = ts.iter().map(|t| t.c).filter(|c| *c != Q::int(1)).collect();
    if coefs.len() > 1 {
        multi = true;
        let ns: Vec<String> = coefs.iter().map(|c| wrapb(&q_node(*c)).text()).collect();
        notes.push(format!("{} = {}", ns.join(" · "), q_node(prod.c).text()));
    }
    let atoms: std::collections::BTreeSet<Atom> = ts.iter().flat_map(|t| t.ex.keys().copied()).collect();
    for a in atoms {
        let es: Vec<Q> = ts.iter().filter_map(|t| t.ex.get(&a).copied()).collect();
        let total = prod.ex.get(&a).copied().unwrap_or(Q::ZERO);
        let alone = Term {
            c: Q::int(1),
            ex: BTreeMap::from([(a, total)]),
        };
        if es.len() > 1 {
            multi = true;
            let ms: Vec<String> = es.iter().map(|e| apow(a, *e).text()).collect();
            let sum: Vec<String> = es
                .iter()
                .enumerate()
                .map(|(i, e)| if i == 0 { q_node(*e).text() } else { wrapneg(q_node(*e)).text() })
                .collect();
            notes.push(format!(
                "{}: some os expoentes, {} = {}, dá {}",
                ms.join(" · "),
                sum.join(" + "),
                q_node(total).text(),
                if total == Q::ZERO {
                    eq(&pw(&atom_node(a), Q::ZERO), &Node::num(1))
                } else {
                    tnode(&alone).text()
                }
            ));
        } else if total.is_negative() || !total.is_integer() {
            notes.push(eq(&apow(a, total), &tnode(&alone)));
        }
    }
    let first = if worked {
        Node::Mul {
            dots: vec![true; shown.len() - 1],
            items: shown,
        }
    } else {
        n.clone()
    };
    let say = if notes.is_empty() {
        format!("Multiplique: {}.", eq(&first, &tnode(&prod)))
    } else {
        format!("{}: {}.", if multi { "Multiplique" } else { "Reescreva" }, notes.join("; "))
    };
    push(s, vec![first, tnode(&prod)], say, multi.then_some(SAME_WHY), Ok(prod))
}

fn divide(n: &Node, num: &Node, den: &Node, cx: &Cx, s: &mut Vec<Step>) -> Res<Term> {
    if let (Some(a), Some(b)) = (as_pow(num), as_pow(den))
        && same(&[a.clone(), b.clone()])
    {
        return same_base(n, &a.0, &[a.1, b.1], true, cx, s);
    }
    let before = s.len();
    let a = one(num, cx, s)?;
    let b = one(den, cx, s)?;
    let v = a.mul(&raise(&b, Q::int(-1))?)?;
    if s.len() > before {
        let shown = Node::Frac {
            num: Box::new(tnode(&a)),
            den: Box::new(tnode(&b)),
        };
        return push(s, vec![shown.clone(), tnode(&v)], format!("Divida: {}.", eq(&shown, &tnode(&v))), None, Ok(v));
    }
    Ok(v)
}

// ---------- Somar ----------

fn add(n: &Node, items: &[Node], ops: &[String], cx: &Cx, s: &mut Vec<Step>) -> Res<Vec<Term>> {
    let mut ts = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let t = one(it, cx, &mut Vec::new())?;
        ts.push(if i > 0 && ops[i - 1] == "−" { t.neg() } else { t });
    }
    let total = canon(&ts)?;
    let like = ts.iter().all(|t| t.ex == ts[0].ex);
    if like && ts.len() > 1 {
        let c = ts.iter().try_fold(Q::ZERO, |a, t| add_q(a, t.c))?;
        let mid = Node::Mul {
            items: vec![q_node(c), items[0].clone()],
            dots: vec![false],
        };
        let end = sum_node(&total);
        return push(
            s,
            vec![n.clone(), mid.clone(), end.clone()],
            format!(
                "As parcelas são iguais: some como termos semelhantes, {} = {} = {}.",
                n.text(),
                mid.text(),
                end.text()
            ),
            Some(LIKE_WHY),
            Ok(total),
        );
    }
    let each: Vec<String> = items
        .iter()
        .zip(&ts)
        .map(|(it, t)| {
            let t = if t.c.is_negative() { t.neg() } else { t.clone() };
            if it.text() == tnode(&t).text() { it.text() } else { eq(it, &tnode(&t)) }
        })
        .collect();
    let end = sum_node(&ts);
    push(
        s,
        vec![n.clone(), end.clone()],
        format!(
            "{} têm expoentes diferentes: não são semelhantes e não se juntam. Fica {}.",
            each.join(" e "),
            end.text()
        ),
        Some(LIKE_WHY),
        Ok(total),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn val(s: &str) -> Val {
        parse_answer(s).unwrap()
    }

    #[test]
    fn answers_are_read() {
        assert_eq!(answer_text(&val("$destaque(1/(2x))$")), "1/(2x)");
        assert_eq!(answer_text(&val("$b root(3, b)$")), "b∛b");
        assert_eq!(answer_text(&val("$destaque(1/(a sqrt(a)))$")), "1/(a√a)");
        assert_eq!(answer_text(&val("$-root(3, x)$")), "−∛x");
        assert_eq!(answer_text(&val("$|x|$")), "|x|");
        assert_eq!(val("não existe nos reais"), Val::No { real: true });
        assert_eq!(val("$a sqrt(a)$"), val("$a^(3 slash 2)$"));
        assert_eq!(val("$sqrt(a)+root(3, a)$"), val("$root(3, a) + sqrt(a)$"));
    }
}
