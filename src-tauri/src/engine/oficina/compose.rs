//! Funções compostas (tópico 10): valores, a lei de f∘g, domínio e equações, passo a passo.

use super::expand::chain;
use super::mono::{iroot, q_node};
use super::node::Node;
use super::poly::Poly;
use super::trig::{eq, group, lines, math, statement, step};
use super::typst::{self, Item, Part};
use super::{Show, Step};
use crate::engine::q::Q;

#[derive(Clone, Debug)]
pub enum Answer {
    Num(Q),
    Word(String),
    /// `x = 2 ou x = −4`.
    Sols(Vec<Q>),
    /// Todos os reais.
    All,
    /// Condições que valem juntas: `x ≠ −2 e x ≠ 2`.
    Conds(Vec<Node>),
    /// Uma lei em x e, se houver, a condição: `√(x + 4), x ≥ −4`.
    Fun { e: Node, cond: Vec<Node> },
}

fn texts(ns: &[Node]) -> Vec<String> {
    let mut t: Vec<String> = ns.iter().map(|n| n.text()).collect();
    t.sort();
    t
}

impl PartialEq for Answer {
    fn eq(&self, o: &Answer) -> bool {
        use Answer as A;
        match (self, o) {
            (A::Num(a), A::Num(b)) => a == b,
            (A::Word(a), A::Word(b)) => a == b,
            (A::Sols(a), A::Sols(b)) => sorted(a) == sorted(b),
            (A::All, A::All) => true,
            (A::Conds(a), A::Conds(b)) => texts(a) == texts(b),
            (A::Fun { e: a, cond: c }, A::Fun { e: b, cond: d }) => same_fn(a, b) && texts(c) == texts(d),
            _ => false,
        }
    }
}

fn sorted(v: &[Q]) -> Vec<Q> {
    let mut v = v.to_vec();
    v.sort_by(|a, b| (i128::from(a.num) * i128::from(b.den)).cmp(&(i128::from(b.num) * i128::from(a.den))));
    v
}

fn and(items: Vec<Node>, sep: &str) -> Node {
    if items.len() == 1 {
        return items.into_iter().next().unwrap_or_else(|| Node::num(0));
    }
    Node::List {
        items,
        sep: sep.into(),
    }
}

fn x() -> Node {
    Node::Var { v: 'x' }
}

fn rel(a: Node, op: &str, b: Node) -> Node {
    Node::Rel {
        items: vec![a, b],
        ops: vec![op.into()],
    }
}

fn answer_node(a: &Answer) -> Option<Node> {
    Some(match a {
        Answer::Num(q) => q_node(*q),
        Answer::Word(_) => return None,
        Answer::Sols(v) => {
            let mut items: Vec<Node> = sorted(v).into_iter().rev().map(|q| eq(x(), q_node(q))).collect();
            if items.len() == 1 { items.remove(0) } else { Node::Or { items } }
        }
        Answer::All => Node::Var { v: 'ℝ' },
        Answer::Conds(c) => and(c.clone(), " e "),
        Answer::Fun { e, cond } => {
            let mut items = vec![e.clone()];
            items.extend(cond.iter().cloned());
            and(items, ", ")
        }
    })
}

pub fn answer_text(a: &Answer) -> String {
    match a {
        Answer::Word(w) => w.clone(),
        Answer::Sols(v) if v.is_empty() => "sem solução".into(),
        a => answer_node(a).map(|n| n.text()).unwrap_or_default(),
    }
}

pub fn parse_answer(s: &str) -> Result<Answer, String> {
    let t = s.trim();
    if ["não", "sim", "sem solução"].contains(&t) {
        return Ok(Answer::Word(t.into()));
    }
    let maths: Vec<Node> = typst::parts(t)?
        .into_iter()
        .filter_map(|p| match p {
            Part::Math { node } => Some(node),
            Part::Text { .. } => None,
        })
        .collect();
    let first = maths.first().ok_or("resposta vazia")?;
    if *first == (Node::Var { v: 'ℝ' }) {
        return Ok(Answer::All);
    }
    let sols: Option<Vec<Q>> = maths
        .iter()
        .map(|m| match m {
            Node::Eq { items } if items.len() == 2 && items[0] == x() => rational(&items[1]),
            _ => None,
        })
        .collect();
    if let Some(v) = sols {
        return Ok(Answer::Sols(v));
    }
    if matches!(first, Node::Rel { .. } | Node::Gt { .. }) {
        return Ok(Answer::Conds(maths));
    }
    if let Some(q) = rational(first) {
        return Ok(Answer::Num(q));
    }
    Ok(Answer::Fun {
        e: first.clone(),
        cond: maths[1..].to_vec(),
    })
}

// ---------- Números ----------

fn big() -> String {
    "número grande demais".to_string()
}

fn qd(a: Q, b: Q) -> Result<Q, String> {
    if b == Q::ZERO {
        return Err("divisão por zero".into());
    }
    let den = i64::try_from(b.den).map_err(|_| big())?;
    a.checked_mul(Q::new(b.num.signum() * den, b.num.unsigned_abs())).ok_or_else(big)
}

fn rational(n: &Node) -> Option<Q> {
    match n {
        Node::Num { v } => Some(Q::int(i64::try_from(*v).ok()?)),
        Node::Neg { e } => rational(e).map(|q| -q),
        Node::Group { e } => rational(e),
        Node::Frac { num, den } => qd(rational(num)?, rational(den)?).ok(),
        _ => None,
    }
}

/// A raiz quadrada exata de um racional ≥ 0.
fn qsqrt(q: Q) -> Option<Q> {
    if q.is_negative() {
        return None;
    }
    let n = iroot(q.num.unsigned_abs(), 2)?;
    let d = iroot(q.den, 2)?;
    if n * n == q.num.unsigned_abs() && d * d == q.den {
        Some(Q::new(i64::try_from(n).ok()?, d))
    } else {
        None
    }
}

/// O valor com x valendo `v`; `None` fora do domínio ou quando a raiz não é exata.
fn val(n: &Node, v: Q) -> Option<Q> {
    match n {
        Node::Num { .. } => rational(n),
        Node::Var { v: 'x' } => Some(v),
        Node::Neg { e } => val(e, v).map(|q| -q),
        Node::Group { e } => val(e, v),
        Node::Abs { e } => val(e, v).map(|q| if q.is_negative() { -q } else { q }),
        Node::Sum { items, ops } => {
            let mut r = val(&items[0], v)?;
            for (op, it) in ops.iter().zip(&items[1..]) {
                let t = val(it, v)?;
                r = if op == "+" { r.checked_add(t)? } else { r.checked_sub(t)? };
            }
            Some(r)
        }
        Node::Mul { items, .. } => items.iter().try_fold(Q::int(1), |r, it| r.checked_mul(val(it, v)?)),
        Node::Frac { num, den } => qd(val(num, v)?, val(den, v)?).ok(),
        Node::Pow { base, exp } => {
            let b = val(base, v)?;
            let k = rational(exp)?;
            if k.den != 1 {
                return None;
            }
            let mut r = Q::int(1);
            for _ in 0..k.num.unsigned_abs() {
                r = r.checked_mul(b)?;
            }
            if k.num < 0 { qd(Q::int(1), r).ok() } else { Some(r) }
        }
        Node::Root { index: 2, e } => qsqrt(val(e, v)?),
        _ => None,
    }
}

/// Duas leis são iguais quando dão o mesmo onde as duas existem.
fn same_fn(a: &Node, b: &Node) -> bool {
    let mut hits = 0;
    for i in -12..=40 {
        let v = Q::int(i);
        match (val(a, v), val(b, v)) {
            (Some(p), Some(q)) if p == q => hits += 1,
            (Some(_), Some(_)) => return false,
            _ => {}
        }
    }
    // Raízes quase nunca exatas (√(x² + 1)): decide a escrita.
    hits >= 3 || a.text() == b.text()
}

// ---------- Substituir e simplificar ----------

fn numberish(n: &Node) -> bool {
    !n.has_var('x')
}

/// Troca x por `r` com os parênteses e pontos que a escrita pede.
fn subst(n: &Node, r: &Node) -> Node {
    let num = numberish(r);
    match n {
        Node::Var { v: 'x' } => r.clone(),
        Node::Neg { e } => {
            let e = subst(e, r);
            Node::minus(if matches!(e, Node::Sum { .. } | Node::Neg { .. }) { group(e) } else { e })
        }
        Node::Group { e } => group(subst(e, r)),
        Node::Sum { items, ops } => Node::Sum {
            items: items
                .iter()
                .enumerate()
                .map(|(i, it)| {
                    let t = subst(it, r);
                    if i > 0 && matches!(t, Node::Neg { .. }) { group(t) } else { t }
                })
                .collect(),
            ops: ops.clone(),
        },
        Node::Mul { items, dots } => {
            let items: Vec<Node> = items
                .iter()
                .map(|it| {
                    let t = subst(it, r);
                    if matches!(t, Node::Sum { .. } | Node::Neg { .. }) { group(t) } else { t }
                })
                .collect();
            let dots = dots.iter().map(|d| *d || num).collect();
            Node::Mul { items, dots }
        }
        Node::Pow { base, exp } => {
            let b = subst(base, r);
            let plain = matches!(b, Node::Var { .. } | Node::Group { .. } | Node::Abs { .. })
                || matches!(b, Node::Num { .. });
            Node::Pow {
                base: Box::new(if plain { b } else { group(b) }),
                exp: exp.clone(),
            }
        }
        Node::Frac { num: a, den: b } => Node::Frac {
            num: Box::new(unwrap(subst(a, r))),
            den: Box::new(unwrap(subst(b, r))),
        },
        Node::Root { index, e } => Node::Root {
            index: *index,
            e: Box::new(unwrap(subst(e, r))),
        },
        Node::Abs { e } => Node::Abs {
            e: Box::new(unwrap(subst(e, r))),
        },
        n => n.clone(),
    }
}

fn unwrap(n: Node) -> Node {
    match n {
        Node::Group { e } => *e,
        n => n,
    }
}

/// A forma simples: polinômio desenvolvido; `√(x²) = |x|`; `(√x)² = x`; `1/(1/x) = x`.
fn simp(n: &Node) -> Node {
    if !matches!(n, Node::Num { .. } | Node::Var { .. })
        && let Ok(p) = Poly::of(n) {
            return p.node();
        }
    match n {
        Node::Group { e } => simp(e),
        Node::Root { index: 2, e } => {
            let e = simp(e);
            if e == (Node::Pow {
                base: Box::new(x()),
                exp: Box::new(Node::num(2)),
            }) {
                Node::Abs { e: Box::new(x()) }
            } else {
                Node::Root {
                    index: 2,
                    e: Box::new(e),
                }
            }
        }
        Node::Pow { base, exp } if **exp == Node::num(2) => match unwrap((**base).clone()) {
            Node::Root { index: 2, e } => simp(&e),
            b => Node::Pow {
                base: Box::new(match simp(&b) {
                    s @ (Node::Var { .. } | Node::Num { .. }) => s,
                    s => group(s),
                }),
                exp: exp.clone(),
            },
        },
        Node::Frac { num, den } => {
            let (a, b) = (simp(num), simp(den));
            if let (Node::Num { v: 1 }, Node::Frac { num: c, den: d }) = (&a, &b)
                && **c == Node::num(1) {
                    return (**d).clone();
                }
            Node::Frac {
                num: Box::new(a),
                den: Box::new(b),
            }
        }
        Node::Sum { items, ops } => Node::Sum {
            items: items.iter().map(simp).collect(),
            ops: ops.clone(),
        },
        Node::Neg { e } => Node::minus(simp(e)),
        n => n.clone(),
    }
}

// ---------- Condições ----------

/// `px + q` de uma conta de 1º grau, ou `ax² + c`.
fn coefs(n: &Node) -> Option<(Q, Q, Q)> {
    let p = Poly::of(n).ok()?;
    let (mut a, mut b, mut c) = (Q::ZERO, Q::ZERO, Q::ZERO);
    for (k, m) in p.terms() {
        match m.as_slice() {
            [] => c = k,
            [('x', 1)] => b = k,
            [('x', 2)] => a = k,
            _ => return None,
        }
    }
    Some((a, b, c))
}

/// O que a conta exige de x, com o motivo: `(frase, condições)`.
fn needs(n: &Node, out: &mut Vec<(String, Node, Vec<Node>)>) -> Result<(), String> {
    match n {
        Node::Root { e, .. } => {
            needs(e, out)?;
            let e = unwrap((**e).clone());
            let (a, b, c) = coefs(&e).ok_or("radicando estranho")?;
            if a == Q::ZERO && b != Q::ZERO {
                let r = qd(-c, b)?;
                let op = if b.is_negative() { "≤" } else { "≥" };
                out.push(("A raiz quadrada pede radicando ≥ 0".into(), rel(e.clone(), "≥", Node::num(0)), vec![rel(x(), op, q_node(r))]));
            } else if a.is_negative() || (a == Q::ZERO && c.is_negative()) {
                return Err("radicando que nunca fica positivo".into());
            } else if !c.is_negative() {
                out.push((
                    "A raiz quadrada pede radicando ≥ 0, e este nunca é negativo".into(),
                    rel(e.clone(), "≥", Node::num(0)),
                    vec![],
                ));
            } else {
                return Err("radicando de 2º grau".into());
            }
        }
        Node::Frac { num, den } => {
            needs(num, out)?;
            needs(den, out)?;
            let d = unwrap((**den).clone());
            if let Some((a, b, c)) = coefs(&d) {
                let say = "O denominador não pode ser 0".to_string();
                let shown = rel(d.clone(), "≠", Node::num(0));
                if a == Q::ZERO && b != Q::ZERO {
                    out.push((say, shown, vec![rel(x(), "≠", q_node(qd(-c, b)?))]));
                } else if a != Q::ZERO && b == Q::ZERO {
                    let r2 = qd(-c, a)?;
                    let cs = match qsqrt(r2) {
                        Some(r) if r != Q::ZERO => vec![rel(x(), "≠", q_node(-r)), rel(x(), "≠", q_node(r))],
                        Some(_) => vec![rel(x(), "≠", Node::num(0))],
                        None if r2.is_negative() => vec![],
                        None => return Err("raiz não exata".into()),
                    };
                    out.push((say, shown, cs));
                }
            } else if !matches!(d, Node::Frac { .. }) {
                return Err("denominador estranho".into());
            }
        }
        Node::Neg { e } | Node::Group { e } | Node::Abs { e } => needs(e, out)?,
        Node::Pow { base, .. } => needs(base, out)?,
        Node::Sum { items, .. } | Node::Mul { items, .. } => {
            for i in items {
                needs(i, out)?;
            }
        }
        _ => {}
    }
    Ok(())
}

// ---------- Compor ----------

type Defs = Vec<(char, Node)>;

/// `f(x) = 2x + 1`: o nome e a lei.
fn definition(n: &Node) -> Option<(char, Node)> {
    let Node::Eq { items } = n else { return None };
    let Node::Mul { items: fx, .. } = &items[0] else { return None };
    match (fx.as_slice(), items.len()) {
        ([Node::Var { v }, Node::Group { e }], 2) if **e == x() => Some((*v, items[1].clone())),
        _ => None,
    }
}

fn law(defs: &Defs, f: char) -> Result<&Node, String> {
    defs.iter().find(|d| d.0 == f).map(|d| &d.1).ok_or_else(|| format!("falta a lei de {f}"))
}

fn call(f: char, arg: Node) -> Node {
    Node::Mul {
        items: vec![Node::Var { v: f }, group(arg)],
        dots: vec![false],
    }
}

fn names(n: &Node) -> Option<Vec<char>> {
    match n {
        Node::Compose { items } => items
            .iter()
            .map(|i| match i {
                Node::Var { v } => Some(*v),
                _ => None,
            })
            .collect(),
        Node::Group { e } => names(e),
        _ => None,
    }
}

/// `(f∘g)(arg)`: os nomes e o argumento.
fn app(n: &Node) -> Option<(Vec<char>, Node)> {
    let Node::Mul { items, .. } = n else { return None };
    match items.as_slice() {
        [c, Node::Group { e }] => Some((names(c)?, (**e).clone())),
        _ => None,
    }
}

const COMP_WHY: &str = "(f∘g)(x) = f(g(x)): primeiro se aplica g a x, e o resultado entra em f. A função da direita \
                        age primeiro.";
const DOMAIN_WHY: &str = "Na composta, x precisa estar no domínio da primeira função, e o valor dela no domínio da \
                          segunda. Raiz quadrada só de número ≥ 0; divisão só por número ≠ 0.";
const ORDER_WHY: &str = "Trocar a ordem troca quem age primeiro: em geral f(g(x)) e g(f(x)) são contas diferentes.";

fn nested(ns: &[char]) -> Node {
    ns.iter().rev().fold(x(), |acc, f| call(*f, acc))
}

/// `(f∘g)(n)` com um número: de dentro para fora.
fn value(defs: &Defs, ns: &[char], v: Q, s: &mut Vec<Step>) -> Result<Q, String> {
    let comp = Node::Compose {
        items: ns.iter().map(|c| Node::Var { v: *c }).collect(),
    };
    let order: Vec<String> = ns.iter().rev().map(|c| c.to_string()).collect();
    s.push(step(
        format!(
            "{}: primeiro {}.",
            eq(call_c(&comp, q_node(v)), nested_at(ns, q_node(v))).text(),
            order.join(", depois ")
        ),
        None,
        Some(COMP_WHY),
    ));
    let mut cur = v;
    for f in ns.iter().rev() {
        let sub = subst(law(defs, *f)?, &q_node(cur));
        let next = val(&sub, cur).ok_or_else(|| format!("{f}({}) não existe", q_node(cur).text()))?;
        s.push(step(
            format!("Calcule {}.", call(*f, q_node(cur)).text()),
            math(chain(vec![call(*f, q_node(cur)), sub, q_node(next)])),
            None,
        ));
        cur = next;
    }
    Ok(cur)
}

fn call_c(comp: &Node, arg: Node) -> Node {
    Node::Mul {
        items: vec![group(comp.clone()), group(arg)],
        dots: vec![false],
    }
}

fn nested_at(ns: &[char], arg: Node) -> Node {
    ns.iter().rev().fold(arg, |acc, f| call(*f, acc))
}

/// A lei de `f∘g∘…` em x: substitui de dentro para fora. Devolve (sem simplificar, simplificada).
fn law_of(defs: &Defs, ns: &[char], s: &mut Vec<Step>) -> Result<(Node, Node), String> {
    let comp = Node::Compose {
        items: ns.iter().map(|c| Node::Var { v: *c }).collect(),
    };
    s.push(step(
        format!("Escreva de dentro para fora: {} age primeiro.", ns.last().ok_or("composição vazia")?),
        math(eq(call_c(&comp, x()), nested(ns))),
        Some(COMP_WHY),
    ));
    let last = *ns.last().ok_or("composição vazia")?;
    let mut raw = law(defs, last)?.clone();
    let mut cur = raw.clone();
    for f in ns.iter().rev().skip(1) {
        let inner = cur.clone();
        raw = subst(law(defs, *f)?, &raw);
        let sub = subst(law(defs, *f)?, &inner);
        let simple = simp(&sub);
        s.push(step(
            format!("Em {}, troque x por {}.", eq(call(*f, x()), law(defs, *f)?.clone()).text(), inner.text()),
            math(chain(vec![call(*f, inner), sub, simple.clone()])),
            None,
        ));
        cur = simple;
    }
    Ok((raw, cur))
}

/// As condições da lei composta, com os passos.
fn domain(raw: &Node, s: &mut Vec<Step>) -> Result<Vec<Node>, String> {
    let mut ns = Vec::new();
    needs(raw, &mut ns)?;
    let mut all = Vec::new();
    for (say, shown, cs) in ns {
        let tail = if cs.is_empty() {
            ": vale para todo x.".to_string()
        } else {
            format!(": {}.", and(cs.clone(), " e ").text())
        };
        let same = cs.len() == 1 && cs[0].text() == shown.text();
        s.push(step(format!("{say}{tail}"), if same { None } else { math(shown) }, Some(DOMAIN_WHY)));
        for c in cs {
            if !all.iter().any(|a: &Node| a.text() == c.text()) {
                all.push(c);
            }
        }
    }
    Ok(all)
}

/// Resolve `e = k` (e já simplificada; `raw` para ver um quadrado).
fn solve_eq(e: &Node, k: Q, s: &mut Vec<Step>) -> Result<Vec<Q>, String> {
    // `(px + q)² = k`: raiz dos dois lados.
    if let Node::Pow { base, exp } = e
        && **exp == Node::num(2)
            && let Some((Q::ZERO, p, q)) = coefs(&unwrap((**base).clone())) {
                let inner = unwrap((**base).clone());
                if k.is_negative() {
                    s.push(step("Um quadrado nunca é negativo.".into(), None, None));
                    return Ok(vec![]);
                }
                let r = qsqrt(k).ok_or("raiz não exata")?;
                let mut sols = Vec::new();
                let mut ls = Vec::new();
                for rr in if r == Q::ZERO { vec![r] } else { vec![r, -r] } {
                    let v = qd(rr.checked_sub(q).ok_or_else(big)?, p)?;
                    ls.push(eq(inner.clone(), q_node(rr)));
                    ls.push(eq(x(), q_node(v)));
                    sols.push(v);
                }
                s.push(step(
                    if r == Q::ZERO {
                        "Só 0 tem quadrado 0.".into()
                    } else {
                        format!("Os números com quadrado {} são {} e −{}.", q_node(k).text(), q_node(r).text(), q_node(r).text())
                    },
                    lines(ls),
                    None,
                ));
                return Ok(sols);
            }
    // `a/(px + q) + c = k`.
    if let Node::Sum { items, ops } = e
        && let (Node::Frac { num, den }, Some(c)) = (&items[0], rational(&items[1])) {
            let c = if ops[0] == "+" { c } else { -c };
            let a = rational(num).ok_or("conta estranha")?;
            let rest = k.checked_sub(c).ok_or_else(big)?;
            let d = qd(a, rest)?;
            let (_, p, q) = coefs(den).ok_or("conta estranha")?;
            let v = qd(d.checked_sub(q).ok_or_else(big)?, p)?;
            let mut ls = vec![eq(items[0].clone(), q_node(rest)), eq((**den).clone(), q_node(d))];
            if **den != x() {
                ls.push(eq(x(), q_node(v)));
            }
            s.push(step("Isole a fração e inverta.".into(), lines(ls), None));
            return Ok(vec![v]);
        }
    let (a, b, c) = coefs(e).ok_or_else(|| format!("não sei resolver {}", e.text()))?;
    let cmk = c.checked_sub(k).ok_or_else(big)?;
    if a == Q::ZERO {
        if b == Q::ZERO {
            s.push(step(
                format!("Sobra {} = {}: impossível.", q_node(c).text(), q_node(k).text()),
                None,
                None,
            ));
            return Ok(vec![]);
        }
        let v = qd(-cmk, b)?;
        s.push(step("Resolva a equação do 1º grau.".into(), lines(vec![eq(e.clone(), q_node(k)), eq(x(), q_node(v))]), None));
        return Ok(vec![v]);
    }
    if b != Q::ZERO {
        return Err("2º grau completo".into());
    }
    let x2 = qd(-cmk, a)?;
    let sq = Node::Pow {
        base: Box::new(x()),
        exp: Box::new(Node::num(2)),
    };
    if x2.is_negative() {
        s.push(step("Isole x².".into(), math(eq(sq, q_node(x2))), None));
        return Ok(vec![]);
    }
    let r = qsqrt(x2).ok_or("raiz não exata")?;
    s.push(step(
        "Isole x² e tire a raiz: dois valores, um positivo e um negativo.".into(),
        lines(vec![eq(e.clone(), q_node(k)), eq(sq, q_node(x2)), eq(x(), q_node(r)), eq(x(), q_node(-r))]),
        None,
    ));
    Ok(if r == Q::ZERO { vec![r] } else { vec![r, -r] })
}

/// Sem as leis no enunciado: um exemplo que mostra que a ordem importa.
fn order_example(s: &mut Vec<Step>) -> Result<Answer, String> {
    let defs: Defs = vec![
        (
            'f',
            Node::Sum {
                items: vec![x(), Node::num(1)],
                ops: vec!["+".into()],
            },
        ),
        (
            'g',
            Node::Mul {
                items: vec![Node::num(2), x()],
                dots: vec![false],
            },
        ),
    ];
    s.push(step(
        "Teste com f(x) = x + 1 e g(x) = 2x.".into(),
        None,
        Some(ORDER_WHY),
    ));
    let (_, fg) = law_of(&defs, &['f', 'g'], &mut Vec::new())?;
    let (_, gf) = law_of(&defs, &['g', 'f'], &mut Vec::new())?;
    s.push(step(
        "Dão leis diferentes.".into(),
        lines(vec![eq(nested(&['f', 'g']), fg), eq(nested(&['g', 'f']), gf)]),
        None,
    ));
    Ok(Answer::Word("não".into()))
}

pub fn solve(item: &Item) -> Result<(Answer, Vec<Step>), String> {
    let (text, maths) = statement(item);
    let defs: Defs = maths.iter().filter_map(definition).collect();
    let qs: Vec<Node> = maths.iter().filter(|m| definition(m).is_none()).cloned().collect();
    let mut s = Vec::new();
    let ans = if defs.is_empty() {
        order_example(&mut s)?
    } else if text.contains("domínio") {
        let ns = names(qs.first().ok_or("falta a pergunta")?).ok_or("composição estranha")?;
        let (raw, _) = law_of(&defs, &ns, &mut s)?;
        let cs = domain(&raw, &mut s)?;
        if cs.is_empty() { Answer::All } else { Answer::Conds(cs) }
    } else if text.contains("iguais") {
        let mut laws = Vec::new();
        for q in &qs {
            let (ns, _) = app(q).ok_or("pergunta estranha")?;
            laws.push(law_of(&defs, &ns, &mut s)?.1);
        }
        let same = laws.len() == 2 && same_fn(&laws[0], &laws[1]);
        s.push(step(
            if same { "As duas leis são iguais.".into() } else { format!("{} ≠ {}.", laws[0].text(), laws[1].text()) },
            None,
            Some(ORDER_WHY),
        ));
        Answer::Word(if same { "sim" } else { "não" }.into())
    } else {
        let q = qs.iter().find(|q| !matches!(q, Node::Var { .. })).ok_or("falta a pergunta")?;
        match q {
            Node::Eq { items } if items.len() == 2 => {
                let (ns, _) = app(&items[0]).ok_or("equação estranha")?;
                let (raw, l) = law_of(&defs, &ns, &mut s)?;
                if let Some((ns2, _)) = app(&items[1]) {
                    let (_, r) = law_of(&defs, &ns2, &mut s)?;
                    let d = Poly::of(&l)?.add(&Poly::of(&r)?.neg())?;
                    s.push(step(
                        "Iguale as duas leis.".into(),
                        lines(vec![eq(l.clone(), r.clone())]),
                        None,
                    ));
                    let sols = match (coefs(&d.node()), coefs(&l), coefs(&r)) {
                        (Some((Q::ZERO, Q::ZERO, c)), Some((_, _, cl)), Some((_, _, cr))) if c != Q::ZERO => {
                            s.push(step(
                                format!("Os termos com x se cancelam e sobra {} = {}: impossível.", q_node(cl).text(), q_node(cr).text()),
                                None,
                                None,
                            ));
                            vec![]
                        }
                        _ => solve_eq(&d.node(), Q::ZERO, &mut s)?,
                    };
                    if sols.is_empty() { Answer::Word("sem solução".into()) } else { Answer::Sols(sols) }
                } else {
                    let k = rational(&items[1]).ok_or("equação estranha")?;
                    // `(x + 1)² = 9` sai melhor antes de desenvolver.
                    let square = matches!(&raw, Node::Pow { exp, .. } if **exp == Node::num(2));
                    let sols = solve_eq(if square { &raw } else { &l }, k, &mut s)?;
                    if sols.is_empty() { Answer::Word("sem solução".into()) } else { Answer::Sols(sols) }
                }
            }
            q => {
                let (ns, arg) = app(q).ok_or_else(|| format!("não sei ler {}", q.text()))?;
                if let Some(v) = rational(&arg) {
                    Answer::Num(value(&defs, &ns, v, &mut s)?)
                } else {
                    let (raw, e) = law_of(&defs, &ns, &mut s)?;
                    // A condição aparece quando vem de uma raiz, ou quando a conta simplificada a perdeu.
                    let mut found = Vec::new();
                    needs(&raw, &mut found)?;
                    let mut keep = Vec::new();
                    let mut left = Vec::new();
                    needs(&e, &mut left)?;
                    for (say, shown, cs) in found {
                        let root = say.starts_with("A raiz");
                        let lost = !left.iter().any(|l| l.1.text() == shown.text());
                        if !cs.is_empty() && (root || lost) {
                            let same = cs.len() == 1 && cs[0].text() == shown.text();
                            s.push(step(
                                format!("{say}: {}.", and(cs.clone(), " e ").text()),
                                if same { None } else { math(shown) },
                                Some(DOMAIN_WHY),
                            ));
                            keep.extend(cs);
                        }
                    }
                    Answer::Fun { e, cond: keep }
                }
            }
        }
    };
    let t = answer_text(&ans);
    s.push(step(
        format!("Resposta: {t}."),
        Some(Show::Answer {
            text: t,
            node: answer_node(&ans),
        }),
        None,
    ));
    Ok((ans, s))
}
