//! Módulo (tópico 06): o módulo de números e expressões, e equações e inequações com módulo, passo a passo.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use super::expand::chain;
use super::mono::q_node;
use super::node::Node;
use super::poly::{Poly, Term, seq_node};
use super::typst::{self, Item};
use super::{Show, Step};
use crate::engine::q::Q;

const X: char = 'x';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    True,
    False,
    /// Vale às vezes, mas não sempre.
    NotAlways,
    Yes,
    No,
}

/// O conjunto das soluções em x.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Set {
    Empty,
    All,
    /// Em ordem crescente.
    Points(Vec<Q>),
    Except(Q),
    /// `lo < x < hi`; `true` é com o igual; `None`: sem limite desse lado.
    Range {
        lo: Option<(Q, bool)>,
        hi: Option<(Q, bool)>,
    },
    /// `x < lo ou x > hi`.
    Outside {
        lo: (Q, bool),
        hi: (Q, bool),
    },
}

#[derive(Clone, Debug)]
pub enum Answer {
    Num(Q),
    Expr(Node),
    Set(Set),
    Verdict(Verdict),
    /// Com duas letras: `x = y ou x = −y`.
    Cases(Node),
}

impl PartialEq for Answer {
    fn eq(&self, o: &Answer) -> bool {
        match (self, o) {
            (Answer::Num(a), Answer::Num(b)) => a == b,
            (Answer::Expr(a), Answer::Expr(b)) => match (Poly::of(a), Poly::of(b)) {
                (Ok(p), Ok(q)) => p == q,
                _ => a.text() == b.text(),
            },
            (Answer::Set(a), Answer::Set(b)) => a == b,
            (Answer::Verdict(a), Answer::Verdict(b)) => a == b,
            (Answer::Cases(a), Answer::Cases(b)) => a.text() == b.text(),
            _ => false,
        }
    }
}

const ABS_WHY: &str = "O módulo é a distância até o zero na reta: −8 e 8 estão os dois a 8 passos do zero. Por isso \
                       |−8| = |8| = 8, e um módulo nunca é negativo.";
const DEF_WHY: &str = "|a| = a quando a ≥ 0, e |a| = −a quando a < 0. Esse −a não é negativo: se a = −3, então \
                       −a = 3.";
const OPP_WHY: &str = "a e −a estão à mesma distância do zero, um de cada lado: |−a| = |a|.";
const PROD_WHY: &str = "O módulo tira o sinal e deixa o tamanho: |−5 · 2| = |−10| = 10 = 5 · 2. Por isso \
                        |a · b| = |a| · |b|, e o mesmo vale na divisão: |a/b| = |a|/|b|.";
const EVEN_WHY: &str = "Um quadrado nunca é negativo: 3² = 9 e (−3)² = 9. E o módulo de quem não é negativo é ele \
                        mesmo.";
const SQ_WHY: &str = "Se x ≥ 0, |x| = x e |x|² = x². Se x < 0, |x| = −x e |x|² = (−x)² = x². Nos dois casos, \
                      |x|² = x².";
const ROOT_WHY: &str = "A raiz quadrada nunca dá negativo. Se x = −3: √((−3)²) = √9 = 3, que é |−3|, e não −3. Por \
                        isso √(x²) = |x|.";
const EQ_WHY: &str = "Na reta, só dois números estão a 5 do zero: 5 e −5. Então |A| = 5 quer dizer A = 5 ou \
                      A = −5.";
const LESS_WHY: &str = "|A| < 3 quer dizer que A está a menos de 3 do zero: entre −3 e 3. Com ≤, as pontas −3 e 3 \
                        também servem.";
const MORE_WHY: &str = "|A| > 3 quer dizer que A está a mais de 3 do zero: à esquerda de −3 ou à direita de 3. Com ≥, \
                        as pontas também servem.";
const NONNEG_WHY: &str = "Um módulo é uma distância, e distância nunca é negativa: |A| ≥ 0 para todo A, e |A| = 0 só \
                          quando A = 0.";
const SAME_WHY: &str = "|A| = |B| quer dizer que A e B estão à mesma distância do zero: ou são o mesmo número, ou um é \
                        o oposto do outro, como 4 e −4.";
const SQUARE_WHY: &str = "Os dois lados são módulos, então não são negativos. Entre números não negativos, o menor tem \
                          o quadrado menor: 2 < 3 e 4 < 9. Por isso dá para elevar os dois lados ao quadrado, e \
                          |A|² = A².";
const FLIP_WHY: &str = "Multiplicar ou dividir por um número negativo troca a ordem: 2 < 3, mas −2 > −3. Por isso o \
                        sinal da desigualdade vira.";
const TRI_WHY: &str = "Se as parcelas têm o mesmo sinal, os tamanhos se somam: |2 + 3| = 5 = |2| + |3|. Se têm sinais \
                       opostos, uma come parte da outra: |2 + (−3)| = 1, menos que |2| + |−3| = 5. A soma nunca passa \
                       de |a| + |b|.";
const EDGE_WHY: &str = "< não aceita o igual: 5 < 5 é falso. Já ≤ aceita: 5 ≤ 5 é verdadeiro.";
const FRONT_WHY: &str = "O expoente pega só o que está colado nele: −2³ = −(2³) = −8. Com parênteses seria \
                         (−2)³.";

// ---------- Números ----------

fn big() -> String {
    "número grande demais".to_string()
}

fn qa(a: Q, b: Q) -> Result<Q, String> {
    a.checked_add(b).ok_or_else(big)
}

fn qs(a: Q, b: Q) -> Result<Q, String> {
    a.checked_sub(b).ok_or_else(big)
}

fn qm(a: Q, b: Q) -> Result<Q, String> {
    a.checked_mul(b).ok_or_else(big)
}

fn qd(a: Q, b: Q) -> Result<Q, String> {
    if b == Q::ZERO {
        return Err("divisão por zero".into());
    }
    let den = i64::try_from(b.den).map_err(|_| big())?;
    qm(a, Q::new(b.num.signum() * den, b.num.unsigned_abs()))
}

fn qabs(a: Q) -> Q {
    if a.is_negative() { -a } else { a }
}

fn cmp(a: Q, b: Q) -> Ordering {
    (i128::from(a.num) * i128::from(b.den)).cmp(&(i128::from(b.num) * i128::from(a.den)))
}

fn holds(op: &str, a: Q, b: Q) -> bool {
    let o = cmp(a, b);
    match op {
        "=" => o == Ordering::Equal,
        "≠" => o != Ordering::Equal,
        "<" => o == Ordering::Less,
        "≤" => o != Ordering::Greater,
        ">" => o == Ordering::Greater,
        _ => o != Ordering::Less,
    }
}

/// A desigualdade ao contrário, para quando se divide por negativo ou se trocam os lados.
fn flip(op: &str) -> &'static str {
    match op {
        "<" => ">",
        ">" => "<",
        "≤" => "≥",
        "≥" => "≤",
        "≠" => "≠",
        _ => "=",
    }
}

/// O valor de uma conta só com números.
fn val(n: &Node) -> Result<Q, String> {
    Ok(match n {
        Node::Num { v } => Q::int(i64::try_from(*v).map_err(|_| big())?),
        Node::Neg { e } => -val(e)?,
        Node::Group { e } => val(e)?,
        Node::Abs { e } => qabs(val(e)?),
        Node::Sum { items, ops } => {
            let mut r = val(&items[0])?;
            for (op, it) in ops.iter().zip(&items[1..]) {
                let v = val(it)?;
                r = if op == "+" { qa(r, v)? } else { qs(r, v)? };
            }
            r
        }
        Node::Mul { items, .. } => {
            let mut r = Q::int(1);
            for it in items {
                r = qm(r, val(it)?)?;
            }
            r
        }
        Node::Pow { base, exp } => match exp.inner() {
            Node::Num { v } if *v <= 12 => {
                let b = val(base)?;
                let mut r = Q::int(1);
                for _ in 0..*v {
                    r = qm(r, b)?;
                }
                r
            }
            _ => return Err("expoente estranho".into()),
        },
        Node::Frac { num, den } => qd(val(num)?, val(den)?)?,
        _ => return Err(format!("{} não é um número", n.text())),
    })
}

/// Um número pronto: `5`, `−5`, `(−5)`, `4/3`.
fn is_value(n: &Node) -> bool {
    match n {
        Node::Num { .. } => true,
        Node::Neg { e } | Node::Group { e } => is_value(e) && !matches!(**e, Node::Group { .. }),
        Node::Frac { num, den } => matches!(**num, Node::Num { .. }) && matches!(**den, Node::Num { .. }),
        _ => false,
    }
}

/// `nested`: o número fica no meio de uma conta, e o negativo vai entre parênteses.
fn qv(q: Q, nested: bool) -> Node {
    let n = q_node(q);
    if nested && q.is_negative() { Node::Group { e: Box::new(n) } } else { n }
}

/// Uma rodada de contas: faz o que já tem só números dentro.
fn once(n: &Node, nested: bool) -> Result<Node, String> {
    if is_value(n) {
        return Ok(n.clone());
    }
    let all = |items: &[Node]| items.iter().all(is_value);
    Ok(match n {
        Node::Group { e } => {
            let r = once(e, false)?;
            if is_value(&r) { qv(val(&r)?, nested) } else { Node::Group { e: Box::new(r) } }
        }
        Node::Neg { e } => {
            let r = once(e, true)?;
            if is_value(&r) { qv(-val(&r)?, nested) } else { Node::minus(r) }
        }
        Node::Sum { items, .. } if all(items) => qv(val(n)?, nested),
        Node::Sum { items, ops } => Node::Sum {
            items: items
                .iter()
                .enumerate()
                .map(|(i, it)| once(it, i > 0))
                .collect::<Result<_, _>>()?,
            ops: ops.clone(),
        },
        Node::Mul { items, .. } if all(items) => qv(val(n)?, nested),
        Node::Mul { items, dots } => Node::Mul {
            items: items.iter().map(|it| once(it, true)).collect::<Result<_, _>>()?,
            dots: dots.clone(),
        },
        Node::Pow { base, .. } if is_value(base) => qv(val(n)?, nested),
        Node::Pow { base, exp } => Node::Pow {
            base: Box::new(once(base, true)?),
            exp: exp.clone(),
        },
        Node::Abs { e } if is_value(e) => qv(qabs(val(e)?), nested),
        Node::Abs { e } => Node::Abs {
            e: Box::new(once(e, false)?),
        },
        Node::Frac { num, den } if is_value(num) && is_value(den) => qv(val(n)?, nested),
        Node::Frac { num, den } => Node::Frac {
            num: Box::new(once(num, false)?),
            den: Box::new(once(den, false)?),
        },
        _ => n.clone(),
    })
}

/// As contas até chegar ao número: `|2² − 9| = |4 − 9| = |−5| = 5`.
fn reduce(n: &Node) -> Result<Vec<Node>, String> {
    let mut out = vec![n.clone()];
    for _ in 0..10 {
        let last = out.last().cloned().unwrap_or_else(|| n.clone());
        if is_value(&last) {
            break;
        }
        let r = once(&last, false)?;
        if r.text() == last.text() {
            return Err(format!("não sei fazer a conta {}", n.text()));
        }
        out.push(r);
    }
    Ok(out)
}

/// Troca as letras por números; negativo no meio de uma conta vai entre parênteses.
fn put(n: &Node, vs: &[(char, Q)], nested: bool) -> Node {
    let b = |e: &Node, nested: bool| Box::new(put(e, vs, nested));
    match n {
        Node::Var { v } => match vs.iter().find(|(c, _)| c == v) {
            Some((_, q)) => qv(*q, nested),
            None => n.clone(),
        },
        Node::Neg { e } => Node::Neg { e: b(e, true) },
        Node::Group { e } => Node::Group { e: b(e, false) },
        Node::Abs { e } => Node::Abs { e: b(e, false) },
        Node::Root { index, e } => Node::Root {
            index: *index,
            e: b(e, false),
        },
        Node::Sum { items, ops } => Node::Sum {
            items: items
                .iter()
                .enumerate()
                .map(|(i, it)| put(it, vs, nested || i > 0))
                .collect(),
            ops: ops.clone(),
        },
        Node::Mul { items, dots } => {
            let changed = items.iter().any(|it| vs.iter().any(|(c, _)| it.has_var(*c)));
            Node::Mul {
                items: items.iter().map(|it| put(it, vs, true)).collect(),
                dots: if changed { vec![true; dots.len()] } else { dots.clone() },
            }
        }
        Node::Pow { base, exp } => Node::Pow {
            base: b(base, true),
            exp: exp.clone(),
        },
        Node::Frac { num, den } => Node::Frac {
            num: b(num, false),
            den: b(den, false),
        },
        Node::Eq { items } => Node::Eq {
            items: items.iter().map(|it| put(it, vs, false)).collect(),
        },
        Node::Rel { items, ops } => Node::Rel {
            items: items.iter().map(|it| put(it, vs, false)).collect(),
            ops: ops.clone(),
        },
        Node::Gt { a, b: c } => Node::Gt {
            a: b(a, false),
            b: b(c, false),
        },
        _ => n.clone(),
    }
}

fn vars(n: &Node) -> BTreeSet<char> {
    ('a'..='z').filter(|c| n.has_var(*c)).collect()
}

// ---------- Expressões em x ----------

/// `a·x + b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lin {
    a: Q,
    b: Q,
}

fn lin(n: &Node) -> Option<Lin> {
    let mut l = Lin {
        a: Q::ZERO,
        b: Q::ZERO,
    };
    for (q, m) in Poly::of(n).ok()?.terms() {
        match m.as_slice() {
            [] => l.b = q,
            [(X, 1)] => l.a = q,
            _ => return None,
        }
    }
    Some(l)
}

fn lin_node(l: Lin) -> Node {
    let ts: Vec<Term> = vec![(l.a, vec![(X, 1)]), (l.b, vec![])];
    seq_node(&ts)
}

fn neg_lin(l: Lin) -> Lin {
    Lin { a: -l.a, b: -l.b }
}

fn x() -> Node {
    Node::Var { v: X }
}

fn rel(a: Node, op: &str, b: Node) -> Node {
    if op == "=" {
        Node::Eq { items: vec![a, b] }
    } else {
        Node::Rel {
            items: vec![a, b],
            ops: vec![op.to_string()],
        }
    }
}

/// Uma conta que leva à outra: `x + 2 = 5 ⇒ x = 3`.
fn imp(ns: Vec<Node>) -> Node {
    let mut out: Vec<Node> = Vec::new();
    for n in ns {
        if out.last().map(|l| l.text()) != Some(n.text()) {
            out.push(n);
        }
    }
    if out.len() == 1 {
        out.remove(0)
    } else {
        let ops = vec!["⇒".to_string(); out.len() - 1];
        Node::Rel { items: out, ops }
    }
}

/// `−(x + 2)`, com parênteses quando é uma soma.
fn minus(n: &Node) -> Node {
    match n.inner() {
        Node::Sum { .. } => Node::minus(Node::Group {
            e: Box::new(n.inner().clone()),
        }),
        Node::Neg { e } => (**e).clone(),
        e => Node::minus(e.clone()),
    }
}

/// O oposto, desenvolvido e com a parcela positiva na frente: `−(x − 5)` → `5 − x`.
fn opposite(n: &Node) -> Result<Node, String> {
    let mut ts = Poly::of(n)?.neg().terms();
    ts.sort_by_key(|t| t.0.is_negative());
    Ok(seq_node(&ts))
}

/// O que sai de `p op q` com x de um lado só.
enum Out {
    Value(&'static str, Q),
    Never,
    Always,
}

/// Resolve `p op q` (as duas de grau 1 em x), a partir de `first` como está escrito.
fn solve_lin(p: Lin, op: &'static str, q: Lin, first: Node) -> Result<(Node, Out, bool), String> {
    let mut ns = vec![first];
    let a = qs(p.a, q.a)?;
    let b = qs(q.b, p.b)?;
    if a == Q::ZERO {
        ns.push(rel(q_node(p.b), op, q_node(q.b)));
        let out = if holds(op, p.b, q.b) { Out::Always } else { Out::Never };
        return Ok((imp(ns), out, false));
    }
    ns.push(rel(lin_node(Lin { a, b: Q::ZERO }), op, q_node(b)));
    let v = qd(b, a)?;
    let neg = a.is_negative();
    let op2 = if neg { flip(op) } else { op };
    ns.push(rel(x(), op2, q_node(v)));
    Ok((imp(ns), Out::Value(op2, v), neg && op != "=" && op != "≠"))
}

fn set_of(o: &Out) -> Set {
    match *o {
        Out::Never => Set::Empty,
        Out::Always => Set::All,
        Out::Value(op, v) => match op {
            "=" => Set::Points(vec![v]),
            "≠" => Set::Except(v),
            "<" | "≤" => Set::Range {
                lo: None,
                hi: Some((v, op == "≤")),
            },
            _ => Set::Range {
                lo: Some((v, op == "≥")),
                hi: None,
            },
        },
    }
}

fn set_node(s: &Set) -> Option<Node> {
    let le = |c: bool| if c { "≤" } else { "<" };
    let ge = |c: bool| if c { "≥" } else { ">" };
    Some(match s {
        Set::Empty | Set::All => return None,
        Set::Points(ps) => {
            let mut items: Vec<Node> = ps.iter().map(|p| rel(x(), "=", q_node(*p))).collect();
            if items.len() == 1 { items.remove(0) } else { Node::Or { items } }
        }
        Set::Except(v) => rel(x(), "≠", q_node(*v)),
        Set::Range { lo, hi } => {
            let mut items = Vec::new();
            let mut ops = Vec::new();
            if let Some((v, c)) = lo {
                items.push(q_node(*v));
                ops.push(le(*c).to_string());
            }
            items.push(x());
            if let Some((v, c)) = hi {
                items.push(q_node(*v));
                ops.push(le(*c).to_string());
            }
            if lo.is_none() && hi.is_none() {
                return None;
            }
            Node::Rel { items, ops }
        }
        Set::Outside { lo, hi } => Node::Or {
            items: vec![rel(x(), le(lo.1), q_node(lo.0)), rel(x(), ge(hi.1), q_node(hi.0))],
        },
    })
}

pub fn answer_text(a: &Answer) -> String {
    match a {
        Answer::Num(q) => q_node(*q).text(),
        Answer::Expr(n) | Answer::Cases(n) => n.text(),
        Answer::Set(Set::Empty) => "sem solução".into(),
        Answer::Set(Set::All) => "todo x real".into(),
        Answer::Set(s) => set_node(s).map(|n| n.text()).unwrap_or_default(),
        Answer::Verdict(v) => match v {
            Verdict::True => "verdadeiro",
            Verdict::False => "falso",
            Verdict::NotAlways => "não em geral",
            Verdict::Yes => "sim",
            Verdict::No => "não",
        }
        .into(),
    }
}

fn answer_node(a: &Answer) -> Option<Node> {
    match a {
        Answer::Num(q) => Some(q_node(*q)),
        Answer::Expr(n) | Answer::Cases(n) => Some(n.clone()),
        Answer::Set(s) => set_node(s),
        Answer::Verdict(_) => None,
    }
}

// ---------- Gabarito ----------

/// `-3<x<3` → as partes e os sinais.
fn split_rel(s: &str) -> (Vec<String>, Vec<&'static str>) {
    let cs: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    let mut parts = vec![String::new()];
    let mut ops = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let two = cs.get(i + 1) == Some(&'=');
        let op = match cs[i] {
            '<' if two => Some("≤"),
            '>' if two => Some("≥"),
            '!' if two => Some("≠"),
            '<' => Some("<"),
            '>' => Some(">"),
            '=' => Some("="),
            _ => None,
        };
        match op {
            Some(o) => {
                ops.push(o);
                parts.push(String::new());
                i += if two { 2 } else { 1 };
            }
            None => {
                if let Some(p) = parts.last_mut() {
                    p.push(cs[i]);
                }
                i += 1;
            }
        }
    }
    (parts, ops)
}

fn num(s: &str) -> Result<Q, String> {
    val(&typst::expr(s)?)
}

/// `x op v` ou `v op x`, com x à esquerda.
fn bound(s: &str) -> Result<(&'static str, Q), String> {
    match split_rel(s) {
        (p, o) if p.len() == 2 && p[0] == "x" => Ok((o[0], num(&p[1])?)),
        (p, o) if p.len() == 2 && p[1] == "x" => Ok((flip(o[0]), num(&p[0])?)),
        _ => Err(format!("não sei ler {s}")),
    }
}

pub fn parse_answer(s: &str) -> Result<Answer, String> {
    let t = s.trim();
    let v = |v| Ok(Answer::Verdict(v));
    match t {
        "sem solução" => return Ok(Answer::Set(Set::Empty)),
        "todo $x$ real" => return Ok(Answer::Set(Set::All)),
        "verdadeiro" => return v(Verdict::True),
        "falso" => return v(Verdict::False),
        "não em geral" => return v(Verdict::NotAlways),
        "sim" => return v(Verdict::Yes),
        "não" => return v(Verdict::No),
        _ => {}
    }
    let maths: Vec<&str> = t.split(" ou ").map(|p| p.trim().trim_matches('$')).collect();
    if let [a, b] = maths.as_slice() {
        if let (Ok((o1, v1)), Ok((o2, v2))) = (bound(a), bound(b))
            && (o1.starts_with('<') || o1 == "≤") {
                return Ok(Answer::Set(Set::Outside {
                    lo: (v1, o1 == "≤"),
                    hi: (v2, o2 == "≥"),
                }));
            }
        return Ok(Answer::Cases(Node::Or {
            items: vec![typst::expr(a)?, typst::expr(b)?],
        }));
    }
    let m = maths[0];
    if let Some(rest) = m.replace(' ', "").strip_prefix("x=") {
        let mut ps = rest.split(',').map(num).collect::<Result<Vec<_>, _>>()?;
        ps.sort_by(|a, b| cmp(*a, *b));
        return Ok(Answer::Set(Set::Points(ps)));
    }
    if m.contains(['<', '>', '!']) {
        let (p, o) = split_rel(m);
        if p.len() == 3 && p[1] == "x" {
            return Ok(Answer::Set(Set::Range {
                lo: Some((num(&p[0])?, o[0] == "≤")),
                hi: Some((num(&p[2])?, o[1] == "≤")),
            }));
        }
        let (op, q) = bound(m)?;
        return Ok(Answer::Set(set_of(&Out::Value(op, q))));
    }
    let n = typst::expr(m)?;
    Ok(if vars(&n).is_empty() {
        Answer::Num(val(&n)?)
    } else {
        Answer::Expr(n)
    })
}

// ---------- Passos ----------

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

fn lines(ns: Vec<Node>) -> Option<Show> {
    Some(Show::Lines { nodes: ns })
}

/// `a op b` de um nó de relação.
fn relation(n: &Node) -> Option<(Node, &'static str, Node)> {
    match n {
        Node::Eq { items } if items.len() == 2 => Some((items[0].clone(), "=", items[1].clone())),
        Node::Gt { a, b } => Some(((**a).clone(), ">", (**b).clone())),
        Node::Rel { items, ops } if items.len() == 2 => {
            let op = match ops[0].as_str() {
                "<" => "<",
                "≤" => "≤",
                "≥" => "≥",
                "≠" => "≠",
                _ => return None,
            };
            Some((items[0].clone(), op, items[1].clone()))
        }
        _ => None,
    }
}

/// `x = −2` da condição.
fn given_value(it: &Item) -> Option<(char, Q)> {
    it.given.iter().find_map(|g| match relation(g) {
        Some((Node::Var { v }, "=", r)) => val(&r).ok().map(|q| (v, q)),
        _ => None,
    })
}

/// A desigualdade da condição: `x > 5`, `2x − 1 < 0`.
fn given_rel(it: &Item) -> Option<(Node, &'static str, Node)> {
    it.given
        .iter()
        .filter_map(relation)
        .find(|(_, op, _)| ["<", "≤", ">", "≥"].contains(op))
}

/// O sinal de `e` pela condição: `Some(true)` não negativo, `Some(false)` negativo.
fn sign_from(e: &Node, (l, op, r): &(Node, &'static str, Node)) -> Option<bool> {
    let p = Poly::of(e).ok()?;
    let d = Poly::of(l).ok()?.add(&Poly::of(r).ok()?.neg()).ok()?;
    let pos = matches!(*op, ">" | "≥");
    if p == d {
        Some(pos)
    } else if p == d.neg() {
        Some(!pos)
    } else {
        None
    }
}

pub fn solve(item: &Item) -> Result<(Answer, Vec<Step>), String> {
    let mut s = Vec::new();
    let n = &item.node;
    let ans = if let Some((l, op, r)) = relation(n) {
        if item.cond_text.ends_with('?') {
            question(item, &l, op, &r, &mut s)?
        } else if vars(n).iter().any(|c| *c != X) {
            cases(&l, &r, &mut s)?
        } else {
            Answer::Set(equation(item, l, op, r, &mut s)?)
        }
    } else if let Some(xv) = given_value(item) {
        let sub = put(n, &[xv], false);
        s.push(step(
            format!("Troque {} por {}.", xv.0, q_node(xv.1).text()),
            math(chain(vec![n.clone(), sub.clone()])),
            None,
        ));
        Answer::Num(number(&sub, &mut s)?)
    } else if vars(n).is_empty() {
        Answer::Num(number(n, &mut s)?)
    } else {
        Answer::Expr(expression(item, n, &mut s)?)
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

fn has_front_minus(n: &Node) -> bool {
    match n {
        Node::Neg { e } => matches!(**e, Node::Pow { .. }) || has_front_minus(e),
        Node::Abs { e } | Node::Group { e } => has_front_minus(e),
        Node::Sum { items, .. } | Node::Mul { items, .. } => items.iter().any(has_front_minus),
        _ => false,
    }
}

/// O módulo de uma conta só com números: primeiro a conta de dentro, depois o módulo.
fn number(n: &Node, s: &mut Vec<Step>) -> Result<Q, String> {
    let ns = reduce(n)?;
    let k = ns.len();
    let v = val(n)?;
    let Some(Node::Abs { e }) = ns.get(k.wrapping_sub(2)) else {
        return Err(format!("{} não é um módulo", n.text()));
    };
    if k > 2 {
        let why = has_front_minus(n).then_some(FRONT_WHY);
        s.push(step("Primeiro a conta de dentro.".into(), math(chain(ns[..k - 1].to_vec())), why));
    }
    let inner = val(e)?;
    let say = if inner.is_negative() {
        format!("{} é negativo: o módulo troca o sinal.", q_node(inner).text())
    } else {
        format!("{} não é negativo: o módulo não muda nada.", q_node(inner).text())
    };
    s.push(step(say, math(chain(vec![ns[k - 2].clone(), q_node(v)])), Some(ABS_WHY)));
    Ok(v)
}

fn abs(n: Node) -> Node {
    Node::Abs { e: Box::new(n) }
}

/// Simplificar um módulo com letras.
fn expression(item: &Item, n: &Node, s: &mut Vec<Step>) -> Result<Node, String> {
    if let (Node::Abs { e }, Some(c)) = (n, given_rel(item))
        && let Some(pos) = sign_from(e, &c) {
            let cond = rel(c.0.clone(), c.1, c.2.clone()).text();
            let e = e.inner();
            let what = match (pos, c.1) {
                (true, ">" | "<") => "é positivo",
                (true, _) => "não é negativo",
                _ => "é negativo",
            };
            s.push(step(format!("Com {cond}, {} {what}.", e.text()), None, None));
            if pos {
                s.push(step(
                    "O módulo de quem não é negativo é ele mesmo.".into(),
                    math(chain(vec![n.clone(), e.clone()])),
                    Some(DEF_WHY),
                ));
                return Ok(e.clone());
            }
            let r = opposite(e)?;
            s.push(step(
                "O módulo de um negativo é o oposto dele.".into(),
                math(chain(vec![n.clone(), minus(e), r.clone()])),
                Some(DEF_WHY),
            ));
            return Ok(r);
        }
    match n {
        Node::Root { index: 2, e } => {
            if let Node::Pow { base, exp } = e.inner()
                && matches!(**exp, Node::Num { v: 2 }) {
                    let r = abs(base.inner().clone());
                    s.push(step(
                        "A raiz quadrada de um quadrado é o módulo.".into(),
                        math(chain(vec![n.clone(), r.clone()])),
                        Some(ROOT_WHY),
                    ));
                    return Ok(r);
                }
        }
        Node::Pow { base, exp } => {
            if let (Node::Abs { e }, Node::Num { v: 2 }) = (&**base, &**exp) {
                let r = Node::Pow {
                    base: e.clone(),
                    exp: exp.clone(),
                };
                s.push(step(
                    format!("{} é {} ou −{}, e os dois ao quadrado dão {}.", base.text(), e.text(), e.text(), r.text()),
                    math(chain(vec![n.clone(), r.clone()])),
                    Some(SQ_WHY),
                ));
                return Ok(r);
            }
        }
        Node::Abs { e } => return inside_abs(n, e.inner(), s),
        _ => {}
    }
    Err(format!("não sei simplificar {}", n.text()))
}

fn even_pow(n: &Node) -> bool {
    matches!(n, Node::Pow { exp, .. } if matches!(**exp, Node::Num { v } if v % 2 == 0))
}

/// O coeficiente e as letras de um produto: `−5a` → (−5, [a]).
fn product(n: &Node) -> Option<(Q, Vec<Node>)> {
    match n {
        Node::Neg { e } => product(e).map(|(c, ls)| (-c, ls)),
        Node::Var { .. } => Some((Q::int(1), vec![n.clone()])),
        Node::Num { .. } => Some((val(n).ok()?, vec![])),
        Node::Mul { items, .. } => {
            let mut c = Q::int(1);
            let mut ls = Vec::new();
            for it in items {
                let (k, l) = product(it)?;
                c = c.checked_mul(k)?;
                ls.extend(l);
            }
            Some((c, ls))
        }
        _ => None,
    }
}

fn inside_abs(n: &Node, e: &Node, s: &mut Vec<Step>) -> Result<Node, String> {
    if even_pow(e) {
        s.push(step(
            format!("{} nunca é negativo: o módulo não muda nada.", e.text()),
            math(chain(vec![n.clone(), e.clone()])),
            Some(EVEN_WHY),
        ));
        return Ok(e.clone());
    }
    if let Node::Neg { e: p } = e
        && even_pow(p) {
            s.push(step(
                format!("Tirar o sinal de menos não muda o módulo, e {} nunca é negativo.", p.text()),
                math(chain(vec![n.clone(), abs((**p).clone()), (**p).clone()])),
                Some(OPP_WHY),
            ));
            return Ok((**p).clone());
        }
    if let Node::Frac { num, den } = e {
        let r = Node::Frac {
            num: Box::new(abs((**num).clone())),
            den: Box::new(abs((**den).clone())),
        };
        s.push(step(
            "O módulo de uma divisão é a divisão dos módulos.".into(),
            math(chain(vec![n.clone(), r.clone()])),
            Some(PROD_WHY),
        ));
        return Ok(r);
    }
    let (c, ls) = product(e).ok_or_else(|| format!("não sei simplificar {}", n.text()))?;
    if ls.is_empty() {
        return Err(format!("não sei simplificar {}", n.text()));
    }
    let ac = qabs(c);
    if ac == Q::int(1) && ls.len() == 1 && c.is_negative() {
        let r = abs(ls[0].clone());
        s.push(step(
            format!("{} e −{} estão à mesma distância do zero.", ls[0].text(), ls[0].text()),
            math(chain(vec![n.clone(), r.clone()])),
            Some(OPP_WHY),
        ));
        return Ok(r);
    }
    let mut mid = Vec::new();
    let mut end = Vec::new();
    if c != Q::int(1) {
        mid.push(abs(q_node(c)));
    }
    if ac != Q::int(1) {
        end.push(q_node(ac));
    }
    for l in &ls {
        mid.push(abs(l.clone()));
        end.push(abs(l.clone()));
    }
    let mul = |items: Vec<Node>, dot: bool| {
        if items.len() == 1 {
            items.into_iter().next().unwrap_or_else(x)
        } else {
            let dots = vec![dot; items.len() - 1];
            Node::Mul { items, dots }
        }
    };
    let r = mul(end, false);
    s.push(step(
        "O módulo de um produto é o produto dos módulos.".into(),
        math(chain(vec![n.clone(), mul(mid, true), r.clone()])),
        Some(PROD_WHY),
    ));
    Ok(r)
}

/// Um lado da equação: `k|e| + c` ou um número.
enum Side {
    Num(Q),
    Abs { k: Q, e: Node, c: Q, many: bool },
    /// `|e|²`.
    AbsSq(Node),
}

fn side(n: &Node) -> Option<Side> {
    if vars(n).is_empty() {
        return val(n).ok().map(Side::Num);
    }
    let one = |n: &Node| -> Option<(Q, Node)> {
        match n {
            Node::Abs { e } => Some((Q::int(1), e.inner().clone())),
            Node::Mul { items, .. } if items.len() == 2 => match (&items[0], &items[1]) {
                (Node::Num { .. }, Node::Abs { e }) => Some((val(&items[0]).ok()?, e.inner().clone())),
                _ => None,
            },
            _ => None,
        }
    };
    match n {
        Node::Pow { base, exp } if matches!(**exp, Node::Num { v: 2 }) => match &**base {
            Node::Abs { e } => Some(Side::AbsSq(e.inner().clone())),
            _ => None,
        },
        Node::Sum { items, ops } => {
            let mut k = Q::ZERO;
            let mut c = Q::ZERO;
            let mut e: Option<Node> = None;
            let mut count = 0;
            for (i, it) in items.iter().enumerate() {
                let plus = i == 0 || ops[i - 1] == "+";
                if let Some((kk, ee)) = one(it) {
                    if e.as_ref().is_some_and(|e0| e0.text() != ee.text()) {
                        return None;
                    }
                    e = Some(ee);
                    count += 1;
                    k = if plus { k.checked_add(kk)? } else { k.checked_sub(kk)? };
                } else {
                    let v = val(it).ok()?;
                    c = if plus { c.checked_add(v)? } else { c.checked_sub(v)? };
                }
            }
            Some(Side::Abs {
                k,
                e: e?,
                c,
                many: count > 1,
            })
        }
        _ => one(n).map(|(k, e)| Side::Abs {
            k,
            e,
            c: Q::ZERO,
            many: false,
        }),
    }
}

fn k_abs(k: Q, e: &Node) -> Node {
    if k == Q::int(1) {
        abs(e.clone())
    } else {
        Node::Mul {
            items: vec![q_node(k), abs(e.clone())],
            dots: vec![false],
        }
    }
}

/// Troca `√(E²)` por `|E|`.
fn unroot(n: &Node) -> Node {
    match n {
        Node::Root { index: 2, e } => match e.inner() {
            Node::Pow { base, exp } if matches!(**exp, Node::Num { v: 2 }) => abs(base.inner().clone()),
            _ => n.clone(),
        },
        _ => n.clone(),
    }
}

fn equation(item: &Item, l: Node, op: &'static str, r: Node, s: &mut Vec<Step>) -> Result<Set, String> {
    let (l2, r2) = (unroot(&l), unroot(&r));
    if l2 != l || r2 != r {
        s.push(step(
            "A raiz quadrada de um quadrado é o módulo.".into(),
            math(rel(l2.clone(), op, r2.clone())),
            Some(ROOT_WHY),
        ));
    }
    let (sl, sr) = (side(&l2), side(&r2));
    let set = match (sl, sr) {
        (Some(Side::Abs { k, e, c, many }), Some(Side::Num(n))) => {
            if many {
                s.push(step(
                    "Junte os módulos iguais.".into(),
                    math(chain(vec![l2.clone(), k_abs(k, &e)])),
                    None,
                ));
            }
            let mut m = n;
            if c != Q::ZERO {
                m = qs(n, c)?;
                let say = if c.is_negative() {
                    format!("Some {} aos dois lados.", q_node(-c).text())
                } else {
                    format!("Tire {} dos dois lados.", q_node(c).text())
                };
                let ops = vec![op.to_string(), "=".to_string()];
                let back = Node::Sum {
                    items: vec![q_node(n), q_node(qabs(c))],
                    ops: vec![if c.is_negative() { "+" } else { "−" }.to_string()],
                };
                s.push(step(
                    say,
                    math(Node::Rel {
                        items: vec![k_abs(k, &e), back, q_node(m)],
                        ops,
                    }),
                    None,
                ));
            }
            if k != Q::int(1) {
                if k.is_negative() || k == Q::ZERO {
                    return Err("coeficiente do módulo estranho".into());
                }
                let d = qd(m, k)?;
                let frac = Node::Frac {
                    num: Box::new(q_node(m)),
                    den: Box::new(q_node(k)),
                };
                s.push(step(
                    format!("Divida os dois lados por {}.", q_node(k).text()),
                    math(Node::Rel {
                        items: vec![abs(e.clone()), frac, q_node(d)],
                        ops: vec![op.to_string(), "=".to_string()],
                    }),
                    None,
                ));
                m = d;
            }
            abs_vs(&e, op, m, s)?
        }
        (Some(Side::AbsSq(e)), Some(Side::Num(n))) if op == "=" => {
            if n.is_negative() {
                s.push(step(format!("Nenhum quadrado é negativo, e {} é.", q_node(n).text()), None, Some(EVEN_WHY)));
                Set::Empty
            } else {
                let root = (0..=n.num.max(0))
                    .map(Q::int)
                    .find(|q| q.checked_mul(*q) == Some(n))
                    .ok_or("raiz que não é exata")?;
                s.push(step(
                    "Os dois lados não são negativos: tire a raiz quadrada.".into(),
                    math(Node::Eq {
                        items: vec![
                            abs(e.clone()),
                            Node::Root {
                                index: 2,
                                e: Box::new(q_node(n)),
                            },
                            q_node(root),
                        ],
                    }),
                    None,
                ));
                abs_vs(&e, op, root, s)?
            }
        }
        (Some(Side::Abs { k: k1, e: a, c: c1, many: false }), Some(Side::Abs { k: k2, e: b, c: c2, many: false }))
            if k1 == Q::int(1) && k2 == Q::int(1) && c1 == Q::ZERO && c2 == Q::ZERO =>
        {
            if op == "=" {
                abs_eq_abs(&a, &b, s)?
            } else {
                abs_sq(&a, op, &b, s)?
            }
        }
        _ => return Err(format!("não sei resolver {}", item.node.text())),
    };
    filter(item, set, s)
}

/// A condição do item (`x ≥ 0`) tira as soluções que não servem.
fn filter(item: &Item, set: Set, s: &mut Vec<Step>) -> Result<Set, String> {
    let (Set::Points(ps), Some((l, op, r))) = (&set, given_rel(item)) else {
        return Ok(set);
    };
    let ok = |p: Q| -> Result<bool, String> { Ok(holds(op, val(&put(&l, &[(X, p)], false))?, val(&put(&r, &[(X, p)], false))?)) };
    let mut keep = Vec::new();
    for p in ps {
        if ok(*p)? {
            keep.push(*p);
        }
    }
    if keep.len() == ps.len() {
        return Ok(set);
    }
    let out = if keep.is_empty() { Set::Empty } else { Set::Points(keep) };
    let cond = rel(l, op, r).text();
    let what = match &out {
        Set::Points(k) => format!("fica só {}", set_node(&Set::Points(k.clone())).map(|n| n.text()).unwrap_or_default()),
        _ => "nenhuma serve".into(),
    };
    s.push(step(format!("A condição pede {cond}: {what}."), None, None));
    Ok(out)
}

/// `|e| op c`, com c já isolado.
fn abs_vs(e: &Node, op: &'static str, c: Q, s: &mut Vec<Step>) -> Result<Set, String> {
    let l = lin(e).ok_or_else(|| format!("{} não é de grau 1", e.text()))?;
    let ae = abs(e.clone());
    let cn = q_node(c);
    let is_x = l == Lin {
        a: Q::int(1),
        b: Q::ZERO,
    };
    let sign = c.cmp_zero();
    let lhs = rel(ae.clone(), op, cn.clone()).text();
    match (op, sign) {
        ("=", Ordering::Less) | ("<", Ordering::Less | Ordering::Equal) | ("≤", Ordering::Less) => {
            let say = if op == "=" {
                format!("Um módulo nunca é negativo, e {} é: {lhs} não tem solução.", cn.text())
            } else {
                format!("Um módulo nunca é negativo: {lhs} nunca vale.")
            };
            s.push(step(say, None, Some(NONNEG_WHY)));
            Ok(Set::Empty)
        }
        (">" | "≥", Ordering::Less) | ("≥", Ordering::Equal) => {
            s.push(step(format!("Um módulo nunca é negativo: {lhs} vale sempre."), None, Some(NONNEG_WHY)));
            Ok(Set::All)
        }
        ("=", Ordering::Equal) | ("≤", Ordering::Equal) => {
            let say = if op == "=" {
                format!("Só o 0 tem módulo 0: {} = 0.", e.text())
            } else {
                format!("Um módulo nunca é negativo; então {lhs} só quando {} = 0.", e.text())
            };
            s.push(step(say, None, Some(NONNEG_WHY)));
            let (n, out, _) = solve_lin(l, "=", Lin { a: Q::ZERO, b: Q::ZERO }, rel(e.clone(), "=", q_node(Q::ZERO)))?;
            if !is_x {
                s.push(step("Resolva.".into(), math(n), None));
            }
            Ok(set_of(&out))
        }
        (">", Ordering::Equal) => {
            s.push(step(
                format!("Um módulo nunca é negativo, e só é 0 quando {} = 0. Então {lhs} vale para todo x, menos esse.", e.text()),
                None,
                Some(NONNEG_WHY),
            ));
            let (n, out, _) = solve_lin(l, "≠", Lin { a: Q::ZERO, b: Q::ZERO }, rel(e.clone(), "≠", q_node(Q::ZERO)))?;
            s.push(step("Resolva.".into(), math(n), None));
            Ok(set_of(&out))
        }
        ("=", _) => {
            let mc = q_node(-c);
            s.push(step(
                format!("Os números com módulo {} são {} e {}.", cn.text(), mc.text(), cn.text()),
                math(Node::Or {
                    items: vec![rel(e.clone(), "=", mc.clone()), rel(e.clone(), "=", cn.clone())],
                }),
                Some(EQ_WHY),
            ));
            let mut ps = Vec::new();
            let mut ns = Vec::new();
            for v in [-c, c] {
                let (n, out, _) = solve_lin(l, "=", Lin { a: Q::ZERO, b: v }, rel(e.clone(), "=", q_node(v)))?;
                ns.push(n);
                if let Out::Value(_, p) = out {
                    ps.push(p);
                }
            }
            if !is_x {
                s.push(step("Resolva cada uma.".into(), lines(ns), None));
            }
            ps.sort_by(|a, b| cmp(*a, *b));
            ps.dedup();
            Ok(Set::Points(ps))
        }
        ("<" | "≤", _) => {
            let mc = q_node(-c);
            let first = Node::Rel {
                items: vec![mc, e.clone(), cn.clone()],
                ops: vec![op.to_string(), op.to_string()],
            };
            s.push(step(
                format!("{} fica entre {} e {}.", e.text(), q_node(-c).text(), cn.text()),
                math(first.clone()),
                Some(LESS_WHY),
            ));
            double(-c, op, l, first, c, s)
        }
        _ => {
            let (o1, o2) = if op == ">" { ("<", ">") } else { ("≤", "≥") };
            let a = rel(e.clone(), o1, q_node(-c));
            let b = rel(e.clone(), o2, cn.clone());
            s.push(step(
                format!("{} fica antes de {} ou depois de {}.", e.text(), q_node(-c).text(), cn.text()),
                math(Node::Or {
                    items: vec![a.clone(), b.clone()],
                }),
                Some(MORE_WHY),
            ));
            let (n1, out1, f1) = solve_lin(l, o1, Lin { a: Q::ZERO, b: -c }, a)?;
            let (n2, out2, f2) = solve_lin(l, o2, Lin { a: Q::ZERO, b: c }, b)?;
            if !is_x {
                s.push(step("Resolva cada uma.".into(), lines(vec![n1, n2]), (f1 || f2).then_some(FLIP_WHY)));
            }
            let (Out::Value(p1, v1), Out::Value(p2, v2)) = (out1, out2) else {
                return Err("desigualdade estranha".into());
            };
            let ((_, lo), (ho, hi)) = if p1.starts_with('<') || p1 == "≤" { ((p1, v1), (p2, v2)) } else { ((p2, v2), (p1, v1)) };
            let closed = ho == "≥";
            Ok(Set::Outside {
                lo: (lo, closed),
                hi: (hi, closed),
            })
        }
    }
}

trait Zero {
    fn cmp_zero(self) -> Ordering;
}

impl Zero for Q {
    fn cmp_zero(self) -> Ordering {
        self.num.cmp(&0)
    }
}

/// `lo op e op hi` até isolar o x.
fn double(lo: Q, op: &str, l: Lin, first: Node, hi: Q, s: &mut Vec<Step>) -> Result<Set, String> {
    let dbl = |a: Q, m: Node, b: Q| Node::Rel {
        items: vec![q_node(a), m, q_node(b)],
        ops: vec![op.to_string(), op.to_string()],
    };
    let mut ns = vec![first];
    let (lo1, hi1) = (qs(lo, l.b)?, qs(hi, l.b)?);
    let ax = lin_node(Lin { a: l.a, b: Q::ZERO });
    ns.push(dbl(lo1, ax, hi1));
    let neg = l.a.is_negative();
    let (lo2, hi2) = if neg {
        (qd(hi1, l.a)?, qd(lo1, l.a)?)
    } else {
        (qd(lo1, l.a)?, qd(hi1, l.a)?)
    };
    ns.push(dbl(lo2, x(), hi2));
    if ns.len() > 1 && l != (Lin { a: Q::int(1), b: Q::ZERO }) {
        s.push(step("Isole o x no meio: a mesma conta nas três partes.".into(), math(imp(ns)), neg.then_some(FLIP_WHY)));
    }
    let closed = op == "≤";
    Ok(Set::Range {
        lo: Some((lo2, closed)),
        hi: Some((hi2, closed)),
    })
}

/// `|a| = |b|`: iguais ou opostos.
fn abs_eq_abs(a: &Node, b: &Node, s: &mut Vec<Step>) -> Result<Set, String> {
    let (la, lb) = (lin(a).ok_or("não é de grau 1")?, lin(b).ok_or("não é de grau 1")?);
    let e1 = rel(a.clone(), "=", b.clone());
    let e2 = rel(a.clone(), "=", minus(b));
    s.push(step(
        "Mesmo módulo: iguais ou opostos.".into(),
        math(Node::Or {
            items: vec![e1.clone(), e2.clone()],
        }),
        Some(SAME_WHY),
    ));
    let (n1, o1, _) = solve_lin(la, "=", lb, e1)?;
    let n2 = imp(vec![e2, rel(a.clone(), "=", lin_node(neg_lin(lb)))]);
    let (n2, o2, _) = solve_lin(la, "=", neg_lin(lb), n2)?;
    let mut say = "Resolva cada uma.".to_string();
    let mut ps = Vec::new();
    for (o, e) in [(&o1, rel(a.clone(), "=", b.clone())), (&o2, rel(a.clone(), "=", minus(b)))] {
        match o {
            Out::Value(_, v) => ps.push(*v),
            Out::Never => say.push_str(&format!(" Em {}, o x some e sobra uma conta falsa: essa não dá solução.", e.text())),
            Out::Always => return Err("vale para todo x".into()),
        }
    }
    s.push(step(say, lines(vec![n1, n2]), None));
    ps.sort_by(|a, b| cmp(*a, *b));
    ps.dedup();
    Ok(Set::Points(ps))
}

/// `|a| op |b|`: eleva ao quadrado; o x² some.
fn abs_sq(a: &Node, op: &'static str, b: &Node, s: &mut Vec<Step>) -> Result<Set, String> {
    let sq = |n: &Node| Node::Pow {
        base: Box::new(Node::Group { e: Box::new(n.clone()) }),
        exp: Box::new(Node::num(2)),
    };
    s.push(step(
        "Os dois lados não são negativos: eleve ao quadrado.".into(),
        math(rel(sq(a), op, sq(b))),
        Some(SQUARE_WHY),
    ));
    let (pa, pb) = (Poly::of(a)?.pow(2)?, Poly::of(b)?.pow(2)?);
    s.push(step("Desenvolva os quadrados.".into(), math(rel(pa.node(), op, pb.node())), None));
    let x2 = |p: &Poly| p.terms().iter().find(|t| t.1 == vec![(X, 2)]).map_or(Q::ZERO, |t| t.0);
    if x2(&pa) != x2(&pb) {
        return Err("o x² não some".into());
    }
    let strip = |p: &Poly| -> Result<Lin, String> {
        let k = Poly::from_terms(&[(-x2(p), vec![(X, 2)])])?;
        lin(&p.add(&k)?.node()).ok_or_else(|| "não é de grau 1".to_string())
    };
    let (la, lb) = (strip(&pa)?, strip(&pb)?);
    let (n, out, flipped) = solve_lin(la, op, lb, rel(lin_node(la), op, lin_node(lb)))?;
    s.push(step(
        "Tire o x² dos dois lados e isole o x.".into(),
        math(n),
        flipped.then_some(FLIP_WHY),
    ));
    Ok(set_of(&out))
}

/// `|x| = |y|`: duas letras, a resposta fica em casos.
fn cases(l: &Node, r: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let (Node::Abs { e: a }, Node::Abs { e: b }) = (l, r) else {
        return Err(format!("não sei resolver {} = {}", l.text(), r.text()));
    };
    let n = Node::Or {
        items: vec![rel((**a).clone(), "=", (**b).clone()), rel((**a).clone(), "=", minus(b))],
    };
    s.push(step("Mesmo módulo: iguais ou opostos.".into(), math(n.clone()), Some(SAME_WHY)));
    Ok(Answer::Cases(n))
}

const GRID: [i64; 5] = [1, -1, 2, -2, 0];

/// As perguntas: vale para esse x? Vale sempre?
fn question(item: &Item, l: &Node, op: &'static str, r: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    if let Some(xv) = given_value(item) {
        let (ls, rs) = (put(l, &[xv], false), put(r, &[xv], false));
        s.push(step(
            format!("Troque {} por {}.", xv.0, q_node(xv.1).text()),
            math(rel(ls.clone(), op, rs.clone())),
            None,
        ));
        let (lv, rv) = (val(&ls)?, val(&rs)?);
        let ok = holds(op, lv, rv);
        let res = rel(q_node(lv), op, q_node(rv));
        s.push(step(
            format!(
                "{} = {}, e {} é {}.",
                ls.text(),
                q_node(lv).text(),
                res.text(),
                if ok { "verdadeiro" } else { "falso" }
            ),
            math(res),
            (lv == rv).then_some(EDGE_WHY),
        ));
        return Ok(Answer::Verdict(if ok { Verdict::Yes } else { Verdict::No }));
    }
    if let (Some(c), Node::Abs { e }) = (given_rel(item), l) {
        let pos = sign_from(e, &c).ok_or("a condição não decide o sinal")?;
        let cond = rel(c.0.clone(), c.1, c.2.clone());
        let e = e.inner();
        let now = if pos { e.clone() } else { opposite(e)? };
        s.push(step(
            format!("Com {}, {} = {}.", cond.text(), l.text(), now.text()),
            math(rel(l.clone(), "=", now.clone())),
            Some(DEF_WHY),
        ));
        let (p, q) = (lin(&now).ok_or("não é de grau 1")?, lin(r).ok_or("não é de grau 1")?);
        let (n, out, _) = solve_lin(p, op, q, rel(now.clone(), op, r.clone()))?;
        let check = |v: Q| -> Result<bool, String> {
            Ok(holds(c.1, val(&put(&c.0, &[(X, v)], false))?, val(&put(&c.2, &[(X, v)], false))?))
        };
        let (say, v) = match out {
            Out::Value("=", v) if !check(v)? => (
                format!("Só valeria com x = {}, que não cumpre {}: nunca vale.", q_node(v).text(), cond.text()),
                Verdict::False,
            ),
            Out::Value("=", v) => (format!("Vale só com x = {}.", q_node(v).text()), Verdict::NotAlways),
            Out::Never => ("Nunca vale.".to_string(), Verdict::False),
            Out::Always => ("Vale sempre.".to_string(), Verdict::True),
            Out::Value(..) => return Err("desigualdade na pergunta".into()),
        };
        s.push(step(format!("A pergunta vira {}. {say}", rel(now, op, r.clone()).text()), math(n), None));
        return Ok(Answer::Verdict(v));
    }
    identity(l, op, r, s)
}

/// Testa os valores da grade; devolve um que dá falso e um que dá verdadeiro.
type Try = Vec<(char, Q)>;

fn probe(l: &Node, op: &str, r: &Node) -> Result<(Option<Try>, Option<Try>), String> {
    let vs: Vec<char> = vars(l).union(&vars(r)).copied().collect();
    let mut tries: Vec<Try> = vec![vec![]];
    for c in &vs {
        tries = tries
            .into_iter()
            .flat_map(|t| {
                GRID.iter().map(move |g| {
                    let mut t = t.clone();
                    t.push((*c, Q::int(*g)));
                    t
                })
            })
            .collect();
    }
    let (mut no, mut yes) = (None, None);
    for t in tries {
        let ok = holds(op, val(&put(l, &t, false))?, val(&put(r, &t, false))?);
        if ok && yes.is_none() {
            yes = Some(t);
        } else if !ok && no.is_none() {
            no = Some(t);
        }
    }
    Ok((no, yes))
}

fn try_text(t: &Try) -> String {
    let ps: Vec<String> = t.iter().map(|(c, q)| format!("{c} = {}", q_node(*q).text())).collect();
    ps.join(" e ")
}

/// Uma identidade com duas letras: vale sempre, às vezes ou nunca?
fn identity(l: &Node, op: &'static str, r: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let (no, yes) = probe(l, op, r)?;
    if let Some(t) = no {
        let (ls, rs) = (put(l, &t, false), put(r, &t, false));
        let mut lc = reduce(&ls)?;
        let lv = lc.pop().unwrap_or_else(x);
        let mut rc = reduce(&rs)?;
        let rv = rc.pop().unwrap_or_else(x);
        lc.push(lv.clone());
        rc.push(rv.clone());
        s.push(step(
            format!("Teste {}: {} dá {}, mas {} dá {}.", try_text(&t), l.text(), lv.text(), r.text(), rv.text()),
            lines(vec![chain(lc), chain(rc)]),
            None,
        ));
        return Ok(Answer::Verdict(match yes {
            Some(y) => {
                let ok = rel(put(l, &y, false), op, put(r, &y, false));
                s.push(step(
                    format!("Com {} vale. Então vale às vezes, mas não sempre.", try_text(&y)),
                    math(ok),
                    None,
                ));
                Verdict::NotAlways
            }
            None => Verdict::False,
        }));
    }
    // Nenhum contraexemplo: só digo "verdadeiro" quando sei mostrar por quê.
    if let (Node::Abs { e: a }, Node::Abs { e: b }, "=") = (l, r, op) {
        let (pa, pb) = (Poly::of(a)?, Poly::of(b)?);
        if pa == pb.neg() {
            let written = minus(a).text() == b.text();
            s.push(step(
                format!("{} é o oposto de {}.", b.text(), a.text()),
                (!written).then(|| Show::Math {
                    node: rel((**b).clone(), "=", minus(a)),
                }),
                None,
            ));
            s.push(step(
                "Opostos estão à mesma distância do zero: têm o mesmo módulo.".into(),
                math(chain(vec![r.clone(), abs(minus(a)), l.clone()])),
                Some(OPP_WHY),
            ));
            return Ok(Answer::Verdict(Verdict::True));
        }
    }
    if let (Node::Abs { e }, "≤", Node::Sum { items, ops }) = (l, op, r)
        && let (Node::Sum { items: is, ops: os }, [Node::Abs { e: a }, Node::Abs { e: b }]) = (&**e, items.as_slice())
            && ops == &["+"] && is.len() == 2 && is[0] == **a && is[1] == **b {
                let mut ns = Vec::new();
                if os[0] == "−" {
                    let plus = Node::Sum {
                        items: vec![(**a).clone(), Node::Group { e: Box::new(minus(b)) }],
                        ops: vec!["+".into()],
                    };
                    s.push(step(
                        format!("{} = {}, e |{}| = {}.", e.text(), plus.text(), minus(b).text(), Node::Abs { e: b.clone() }.text()),
                        math(rel((**e).clone(), "=", plus.clone())),
                        Some(OPP_WHY),
                    ));
                    ns.push(abs(plus));
                    ns.push(Node::Sum {
                        items: vec![abs((**a).clone()), abs(minus(b))],
                        ops: vec!["+".into()],
                    });
                }
                s.push(step(
                    "O módulo de uma soma nunca passa da soma dos módulos.".into(),
                    math(if ns.is_empty() {
                        rel(l.clone(), "≤", r.clone())
                    } else {
                        Node::Rel {
                            items: vec![ns[0].clone(), ns[1].clone(), r.clone()],
                            ops: vec!["≤".into(), "=".into()],
                        }
                    }),
                    Some(TRI_WHY),
                ));
                return Ok(Answer::Verdict(Verdict::True));
            }
    Err(format!("não sei mostrar que {} vale sempre", rel(l.clone(), op, r.clone()).text()))
}
