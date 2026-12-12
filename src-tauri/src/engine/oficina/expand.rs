//! Produtos notáveis (ESPEC-v7 §3.3): desenvolver os produtos e fatorar o que já vem desenvolvido,
//! passo a passo.

use super::node::Node;
use super::poly::{
    Poly, Term, div_term, is_term, mono_node, mul_q, mul_term, seq_node, sqrt_term, term_node,
    written_terms,
};
use super::typst::{self, Item};
use super::{Show, Step};
use crate::engine::q::Q;

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Poly(Poly),
    Factored(Node),
    NotTqp,
}

impl Answer {
    pub fn text(&self) -> String {
        match self {
            Answer::Poly(p) => p.node().text(),
            Answer::Factored(n) => n.text(),
            Answer::NotTqp => "não é TQP".to_string(),
        }
    }

    pub fn node(&self) -> Option<Node> {
        match self {
            Answer::Poly(p) => Some(p.node()),
            Answer::Factored(n) => Some(n.clone()),
            Answer::NotTqp => None,
        }
    }
}

/// Uma resposta do gabarito: `$x^2+4x+4$`, `$(x+3)^2$`, `não é TQP`, `$a^2-2a b+b^2 = (a-b)^2$`.
pub fn parse_answer(s: &str) -> Result<Answer, String> {
    let t = s.trim();
    if t.contains("não é") {
        return Ok(Answer::NotTqp);
    }
    let first = t.trim_matches('$').split('=').next().unwrap_or_default();
    let n = typst::expr(first)?;
    Ok(if written_terms(&n).is_some() {
        Answer::Poly(Poly::of(&n)?)
    } else {
        Answer::Factored(n)
    })
}

/// Uma soma de termos, sem nenhum produto a fazer: é para fatorar.
fn developed(n: &Node) -> bool {
    matches!(n, Node::Sum { .. }) && written_terms(n).is_some()
}

/// A resposta e os passos.
pub fn solve(item: &Item) -> Result<(Answer, Vec<Step>), String> {
    let n = &item.node;
    let mut ctx = Ctx::default();
    if developed(n) {
        let a = factor(n, &mut ctx)?;
        let say = match &a {
            Answer::NotTqp => {
                "Resposta: não é TQP nem diferença de quadrados; fica como está.".to_string()
            }
            a => format!("Resposta: {}.", a.text()),
        };
        ctx.answer(say, &a);
        return Ok((a, ctx.steps));
    }
    let p = expand_top(n, &mut ctx)?;
    let mut say = format!("Resposta: {}.", p.node().text());
    if matches!(n, Node::Sum { .. }) {
        // O resultado de uma soma de partes às vezes é um produto notável de novo.
        if let Ok(Answer::Factored(f)) = factor(&p.node(), &mut Ctx::default()) {
            say.push_str(&format!(" Repare que {} = {}.", p.node().text(), f.text()));
        }
    }
    let a = Answer::Poly(p);
    ctx.answer(say, &a);
    Ok((a, ctx.steps))
}

#[derive(Default)]
struct Ctx {
    steps: Vec<Step>,
    /// "Parte 2, (x − 2)²:" na frente da próxima frase.
    prefix: Option<String>,
}

impl Ctx {
    fn push(&mut self, say: String, show: Option<Show>, why: Option<String>) {
        let say = match self.prefix.take() {
            Some(p) => {
                let mut cs = say.chars();
                let first: String = cs.next().map(|c| c.to_lowercase().collect()).unwrap_or_default();
                format!("{p} {first}{}", cs.as_str())
            }
            None => say,
        };
        self.steps.push(Step { say, show, why });
    }

    fn answer(&mut self, say: String, a: &Answer) {
        self.push(
            say,
            Some(Show::Answer {
                text: a.text(),
                node: a.node(),
            }),
            None,
        );
    }
}

fn math(n: Node) -> Option<Show> {
    Some(Show::Math { node: n })
}

/// `a = b = c`, sem repetir o que ficou igual.
pub(super) fn chain(ns: Vec<Node>) -> Node {
    let mut out: Vec<Node> = Vec::new();
    for n in ns {
        if out.last().map(|l| l.text()) != Some(n.text()) {
            out.push(n);
        }
    }
    if out.len() == 1 {
        out.remove(0)
    } else {
        Node::Eq { items: out }
    }
}

/// Entre parênteses quando não é uma letra ou um número sozinhos: `(2x)`, `(−x)`, `(x²)`.
pub(super) fn wrap(n: &Node) -> Node {
    match n {
        Node::Var { .. } | Node::Num { .. } | Node::Group { .. } => n.clone(),
        n => Node::Group {
            e: Box::new(n.clone()),
        },
    }
}

/// Um fator numa multiplicação: potências não precisam de parênteses, `2 · x² · 3`.
fn factor_of(n: &Node) -> Node {
    match n {
        Node::Pow { .. } => n.clone(),
        n => wrap(n),
    }
}

fn squared(n: &Node) -> Node {
    Node::Pow {
        base: Box::new(wrap(n)),
        exp: Box::new(Node::num(2)),
    }
}

pub(super) fn times(items: Vec<Node>) -> Node {
    let dots = vec![true; items.len() - 1];
    Node::Mul { items, dots }
}

fn sum(items: Vec<Node>, ops: Vec<&str>) -> Node {
    if items.len() == 1 {
        return items.into_iter().next().unwrap_or(Node::num(0));
    }
    Node::Sum {
        items,
        ops: ops.into_iter().map(String::from).collect(),
    }
}

pub(super) fn group(n: Node) -> Node {
    Node::Group { e: Box::new(n) }
}

/// Um termo dentro de uma conta: negativo vai entre parênteses.
pub(super) fn inside(t: &Term) -> Node {
    if t.0.is_negative() {
        group(term_node(t))
    } else {
        term_node(t)
    }
}

fn single(n: &Node) -> Result<Term, String> {
    match written_terms(n).as_deref() {
        Some([t]) => Ok(t.clone()),
        _ => Err(format!("{} não é um termo", n.text())),
    }
}

fn double(a: &Term, b: &Term) -> Result<Term, String> {
    let ab = mul_term(a, b)?;
    Ok((mul_q(Q::int(2), ab.0)?, ab.1))
}

pub(super) fn neg(t: &Term) -> Term {
    (-t.0, t.1.clone())
}

fn square_why(n: &Node, sq: &Term) -> Option<String> {
    if matches!(n, Node::Var { .. } | Node::Num { .. }) {
        return None;
    }
    let w = wrap(n).text();
    let rule = if matches!(n, Node::Neg { .. }) {
        "menos com menos dá mais"
    } else {
        "multiplique os números e some os expoentes de cada letra"
    };
    Some(format!("{w}² = {w} · {w} = {}: {rule}.", term_node(sq).text()))
}

// ---------- Fatorar ----------

const NO_ROOT: &str = "sem raiz";

fn factor(n: &Node, ctx: &mut Ctx) -> Result<Answer, String> {
    let ts = written_terms(n).ok_or("não é uma soma de termos")?;
    ctx.push(
        format!(
            "{} já está desenvolvida. Veja se é um trinômio quadrado perfeito (TQP), que vem de \
             (A + B)² ou (A − B)², ou uma diferença de quadrados, que vem de (A + B)(A − B).",
            n.text()
        ),
        None,
        None,
    );
    match ts.len() {
        3 => tqp(n, &ts, ctx),
        2 => difference(n, &ts, ctx),
        k => {
            ctx.push(
                format!("Tem {k} termos: um TQP tem 3 e uma diferença de quadrados tem 2."),
                None,
                None,
            );
            Ok(Answer::NotTqp)
        }
    }
}

fn root_line(t: &Term, r: &Term) -> Node {
    chain(vec![term_node(t), squared(&term_node(r))])
}

fn tqp(n: &Node, ts: &[Term], ctx: &mut Ctx) -> Result<Answer, String> {
    let squares: Vec<usize> = (0..3).filter(|&i| sqrt_term(&ts[i]).is_some()).collect();
    if squares.len() < 2 {
        let mut say = match squares.as_slice() {
            [] => "Nenhum dos termos é um quadrado perfeito.".to_string(),
            [s] => format!(
                "Só {} é um quadrado, de {}.",
                term_node(&ts[*s]).text(),
                term_node(&sqrt_term(&ts[*s]).ok_or(NO_ROOT)?).text()
            ),
            _ => String::new(),
        };
        // Com o único quadrado A², o termo do meio dá B; aí o último teria de ser B².
        if let [s] = squares.as_slice() {
            let a = sqrt_term(&ts[*s]).ok_or(NO_ROOT)?;
            for m in (0..3).filter(|i| i != s) {
                let r = (0..3).find(|i| i != s && *i != m).unwrap_or(0);
                let two_a = (mul_q(Q::int(2), a.0)?, a.1.clone());
                if let Some(b) = div_term(&ts[m], &two_a) {
                    let b2 = mul_term(&b, &b)?;
                    say.push_str(&format!(
                        " Se fosse TQP, o termo {} seria 2 · {} · B, com B = {}; aí o outro teria de ser \
                         B² = {}, mas é {}.",
                        term_node(&ts[m]).text(),
                        wrap(&term_node(&a)).text(),
                        term_node(&b).text(),
                        term_node(&b2).text(),
                        term_node(&ts[r]).text()
                    ));
                    break;
                }
            }
        }
        say.push_str(" Não é TQP; e também não é diferença de quadrados, que tem só 2 termos.");
        ctx.push(say, None, None);
        return Ok(Answer::NotTqp);
    }
    let (i, j) = (squares[0], squares[squares.len() - 1]);
    let k = (0..3).find(|x| *x != i && *x != j).unwrap_or(1);
    let a = sqrt_term(&ts[i]).ok_or(NO_ROOT)?;
    let b = sqrt_term(&ts[j]).ok_or(NO_ROOT)?;
    ctx.push(
        format!(
            "Os quadrados: {} e {}. Então A = {} e B = {}.",
            root_line(&ts[i], &a).text(),
            root_line(&ts[j], &b).text(),
            term_node(&a).text(),
            term_node(&b).text()
        ),
        Some(Show::Lines {
            nodes: vec![root_line(&ts[i], &a), root_line(&ts[j], &b)],
        }),
        None,
    );
    let two_ab = double(&a, &b)?;
    let mid = &ts[k];
    let line = chain(vec![
        times(vec![Node::num(2), factor_of(&term_node(&a)), factor_of(&term_node(&b))]),
        term_node(&two_ab),
    ]);
    let plus = *mid == two_ab;
    if !plus && *mid != neg(&two_ab) {
        ctx.push(
            format!(
                "Num TQP, o outro termo teria de ser ±2AB = ±{}. Ele é {}: não é TQP.",
                term_node(&two_ab).text(),
                term_node(mid).text()
            ),
            math(line),
            None,
        );
        return Ok(Answer::NotTqp);
    }
    ctx.push(
        format!(
            "O outro termo tem de ser ±2AB = ±{}. Ele é {}: confere{}.",
            term_node(&two_ab).text(),
            term_node(mid).text(),
            if plus { "" } else { ", com o sinal de menos" }
        ),
        math(line),
        None,
    );
    let op = if plus { "+" } else { "−" };
    let result = Node::Pow {
        base: Box::new(group(sum(vec![mono_node(a.0, &a.1), mono_node(b.0, &b.1)], vec![op]))),
        exp: Box::new(Node::num(2)),
    };
    ctx.push(
        format!("É o quadrado da {}: {} = {}.", if plus { "soma" } else { "diferença" }, n.text(), result.text()),
        math(chain(vec![n.clone(), result.clone()])),
        Some(format!(
            "(A {op} B)² = A² {op} 2AB + B², lido de trás para frente."
        )),
    );
    Ok(Answer::Factored(result))
}

fn difference(n: &Node, ts: &[Term], ctx: &mut Ctx) -> Result<Answer, String> {
    let (p, q) = (&ts[0], &ts[1]);
    if !p.0.is_negative() && !q.0.is_negative() {
        ctx.push(
            format!(
                "É uma soma de dois termos, {}. A soma de dois quadrados não vem de nenhum produto notável: \
                 (A + B)² tem também o termo 2AB. Não é TQP nem diferença de quadrados.",
                n.text()
            ),
            None,
            None,
        );
        return Ok(Answer::NotTqp);
    }
    let (pos, negt) = if q.0.is_negative() { (p, q) } else { (q, p) };
    let (Some(a), Some(b)) = (sqrt_term(pos), sqrt_term(&neg(negt))) else {
        ctx.push(
            "Os dois termos não são quadrados perfeitos: não é diferença de quadrados nem TQP."
                .to_string(),
            None,
            None,
        );
        return Ok(Answer::NotTqp);
    };
    ctx.push(
        format!(
            "Dois termos com um menos: pode ser uma diferença de quadrados, A² − B². Os quadrados: {} e \
             {}. Então A = {} e B = {}.",
            root_line(pos, &a).text(),
            root_line(&neg(negt), &b).text(),
            term_node(&a).text(),
            term_node(&b).text()
        ),
        Some(Show::Lines {
            nodes: vec![root_line(pos, &a), root_line(&neg(negt), &b)],
        }),
        None,
    );
    let (an, bn) = (mono_node(a.0, &a.1), mono_node(b.0, &b.1));
    let result = Node::Mul {
        items: vec![
            group(sum(vec![an.clone(), bn.clone()], vec!["+"])),
            group(sum(vec![an, bn], vec!["−"])),
        ],
        dots: vec![false],
    };
    ctx.push(
        format!("A² − B² = (A + B)(A − B): {} = {}.", n.text(), result.text()),
        math(chain(vec![n.clone(), result.clone()])),
        Some("(A + B)(A − B) = A² − AB + BA − B² = A² − B², lido de trás para frente.".to_string()),
    );
    Ok(Answer::Factored(result))
}

// ---------- Desenvolver ----------

fn expand_top(n: &Node, ctx: &mut Ctx) -> Result<Poly, String> {
    if let Node::Neg { e } = n {
        ctx.push(
            format!(
                "O − da frente está fora dos parênteses: primeiro desenvolva {}; depois troque os sinais.",
                e.text()
            ),
            None,
            None,
        );
        let p = expand(e, ctx)?;
        let m = p.neg();
        ctx.push(
            "O − da frente troca o sinal de cada termo.".to_string(),
            math(chain(vec![Node::minus(group(p.node())), m.node()])),
            Some("−(A + B) = −A − B: o menos multiplica cada termo por −1.".to_string()),
        );
        return Ok(m);
    }
    expand(n, ctx)
}

fn expand(n: &Node, ctx: &mut Ctx) -> Result<Poly, String> {
    if is_term(n) {
        return Poly::of(n);
    }
    match n {
        Node::Group { e } if written_terms(e).is_some() => Poly::of(e),
        Node::Group { e } => expand(e, ctx),
        Node::Neg { e } => Ok(expand(e, ctx)?.neg()),
        Node::Sum { .. } => expand_sum(n, ctx),
        Node::Mul { items, .. } => expand_mul(items, ctx),
        Node::Pow { base, exp } => {
            let k = match exp.inner() {
                Node::Num { v } => *v,
                _ => return Poly::of(n),
            };
            match base.inner() {
                Node::Sum { items, ops } if k == 2 && items.len() == 2 => {
                    binomial_square(base, &items[0], &items[1], &ops[0], ctx)
                }
                Node::Sum { items, ops } if k == 2 => multinomial_square(base, items, ops, ctx),
                _ => {
                    let p = Poly::of(n)?;
                    ctx.push(
                        format!("{} é {} multiplicado por ele mesmo {k} vezes.", n.text(), base.text()),
                        math(chain(vec![n.clone(), p.node()])),
                        None,
                    );
                    Ok(p)
                }
            }
        }
        _ => Poly::of(n),
    }
}

fn binomial_square(base: &Node, an: &Node, bn: &Node, op: &str, ctx: &mut Ctx) -> Result<Poly, String> {
    let (a, b) = (single(an)?, single(bn)?);
    let plus = op == "+";
    let (name, formula, why) = if plus {
        (
            "soma",
            "(A + B)² = A² + 2AB + B²",
            "(A + B)² = (A + B)(A + B) = A² + AB + BA + B²; como AB = BA, fica A² + 2AB + B².",
        )
    } else {
        (
            "diferença",
            "(A − B)² = A² − 2AB + B²",
            "(A − B)² = (A − B)(A − B) = A² − AB − BA + B²; como AB = BA, fica A² − 2AB + B².",
        )
    };
    ctx.push(
        format!(
            "{}² é o quadrado da {name}: {formula}, com A = {} e B = {}.",
            wrap(base).text(),
            an.text(),
            bn.text()
        ),
        None,
        Some(why.to_string()),
    );
    let a2 = mul_term(&a, &a)?;
    ctx.push(
        "A²:".to_string(),
        math(chain(vec![squared(an), term_node(&a2)])),
        square_why(an, &a2),
    );
    let ab2 = double(&a, &b)?;
    ctx.push(
        "2AB:".to_string(),
        math(chain(vec![times(vec![Node::num(2), factor_of(an), factor_of(bn)]), term_node(&ab2)])),
        Some("Multiplique os números entre si e junte as letras.".to_string()),
    );
    let b2 = mul_term(&b, &b)?;
    ctx.push(
        "B²:".to_string(),
        math(chain(vec![squared(bn), term_node(&b2)])),
        square_why(bn, &b2),
    );
    let mid = if plus { ab2.clone() } else { neg(&ab2) };
    let terms = vec![a2.clone(), mid, b2.clone()];
    let p = Poly::from_terms(&terms)?;
    let mut say = format!("Juntando: A² {op} 2AB + B².");
    if !plus && ab2.0.is_negative() {
        say.push_str(&format!(
            " Menos com menos: −({}) = +{}.",
            term_node(&ab2).text(),
            mono_node(ab2.0, &ab2.1).text()
        ));
    }
    if seq_node(&terms).text() != p.node().text() {
        say.push_str(" Depois, em ordem.");
    }
    ctx.push(
        say,
        math(chain(vec![
            sum(vec![term_node(&a2), inside(&ab2), term_node(&b2)], vec![op, "+"]),
            seq_node(&terms),
            p.node(),
        ])),
        None,
    );
    Ok(p)
}

const LETTERS: [char; 6] = ['A', 'B', 'C', 'D', 'E', 'F'];

fn multinomial_square(base: &Node, items: &[Node], ops: &[String], ctx: &mut Ctx) -> Result<Poly, String> {
    let k = items.len();
    let mut ts = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let t = single(it)?;
        ts.push(if i > 0 && ops[i - 1] == "−" { neg(&t) } else { t });
    }
    let names: Vec<String> = ts
        .iter()
        .zip(LETTERS)
        .map(|(t, l)| format!("{l} = {}", term_node(t).text()))
        .collect();
    ctx.push(
        format!(
            "{}² é o quadrado de uma soma de {k} termos: cada termo ao quadrado, mais o dobro de cada produto \
             de dois deles. Aqui {}.",
            wrap(base).text(),
            list(&names)
        ),
        None,
        Some(
            "(A + B + C)² = (A + B + C)(A + B + C): cada termo vezes cada termo. Os quadrados aparecem uma \
             vez; AB e BA são iguais, então cada produto de dois termos aparece duas vezes."
                .to_string(),
        ),
    );
    let mut squares = Vec::new();
    let mut lines = Vec::new();
    for t in &ts {
        let s = mul_term(t, t)?;
        lines.push(chain(vec![squared(&term_node(t)), term_node(&s)]));
        squares.push(s);
    }
    ctx.push("Os quadrados:".to_string(), Some(Show::Lines { nodes: lines }), None);
    let mut doubles = Vec::new();
    let mut lines = Vec::new();
    for i in 0..k {
        for j in i + 1..k {
            let d = double(&ts[i], &ts[j])?;
            lines.push(chain(vec![
                times(vec![Node::num(2), factor_of(&term_node(&ts[i])), factor_of(&term_node(&ts[j]))]),
                term_node(&d),
            ]));
            doubles.push(d);
        }
    }
    ctx.push("Os dobros dos produtos de dois termos:".to_string(), Some(Show::Lines { nodes: lines }), None);
    let mut all = squares;
    all.extend(doubles);
    let p = Poly::from_terms(&all)?;
    ctx.push("Juntando tudo, em ordem:".to_string(), math(chain(vec![seq_node(&all), p.node()])), None);
    Ok(p)
}

/// Um fator já desenvolvido: o que mostrar e os termos.
struct Factor {
    node: Node,
    terms: Vec<Term>,
}

fn expand_mul(items: &[Node], ctx: &mut Ctx) -> Result<Poly, String> {
    if items.len() > 2 {
        ctx.push(
            format!(
                "São {} fatores: multiplique dois de cada vez, da esquerda para a direita.",
                items.len()
            ),
            None,
            None,
        );
    }
    let first = expand(&items[0], ctx)?;
    let mut cur = Factor {
        node: if written_terms(&items[0]).is_some() || matches!(items[0], Node::Group { .. }) {
            items[0].clone()
        } else {
            group(first.node())
        },
        terms: written_terms(&items[0]).unwrap_or_else(|| first.terms()),
    };
    let mut p = first;
    for it in &items[1..] {
        let q = expand(it, ctx)?;
        let next = Factor {
            node: if matches!(it, Node::Group { .. }) || is_term(it) { it.clone() } else { group(q.node()) },
            terms: written_terms(it).unwrap_or_else(|| q.terms()),
        };
        p = multiply(&cur, &next, ctx)?;
        cur = Factor {
            node: group(p.node()),
            terms: p.terms(),
        };
    }
    Ok(p)
}

fn multiply(f: &Factor, g: &Factor, ctx: &mut Ctx) -> Result<Poly, String> {
    if let Some((a, b, reordered)) = sum_difference(&f.terms, &g.terms) {
        let (an, bn) = (term_node(&a), term_node(&b));
        let mut say = format!(
            "{}{} é o produto da soma pela diferença dos mesmos termos: (A + B)(A − B) = A² − B², com A = {} e \
             B = {}.",
            f.node.text(),
            g.node.text(),
            an.text(),
            bn.text()
        );
        if reordered {
            say.push_str(" A ordem dos termos dentro dos parênteses não importa.");
        }
        ctx.push(
            say,
            None,
            Some("(A + B)(A − B) = A² − AB + BA − B²; −AB e +BA se cancelam, e sobra A² − B².".to_string()),
        );
        let a2 = mul_term(&a, &a)?;
        ctx.push("A²:".to_string(), math(chain(vec![squared(&an), term_node(&a2)])), square_why(&an, &a2));
        let b2 = mul_term(&b, &b)?;
        ctx.push("B²:".to_string(), math(chain(vec![squared(&bn), term_node(&b2)])), square_why(&bn, &b2));
        let p = Poly::from_terms(&[a2.clone(), neg(&b2)])?;
        ctx.push(
            "A² − B²:".to_string(),
            math(chain(vec![sum(vec![term_node(&a2), inside(&b2)], vec!["−"]), p.node()])),
            None,
        );
        return Ok(p);
    }
    // Distributiva: cada termo de um vezes cada termo do outro.
    let mut prods = Vec::new();
    let mut ops = Vec::new();
    let mut res = Vec::new();
    for a in &f.terms {
        for b in &g.terms {
            if !prods.is_empty() {
                ops.push("+");
            }
            prods.push(times(vec![inside(a), inside(b)]));
            res.push(mul_term(a, b)?);
        }
    }
    let p = Poly::from_terms(&res)?;
    let say = if f.terms.len() == 1 || g.terms.len() == 1 {
        let (m, other) = if f.terms.len() == 1 { (f, g) } else { (g, f) };
        format!(
            "Distribua {}: multiplique cada termo de {} por {}.",
            m.node.text(),
            other.node.text(),
            m.node.text()
        )
    } else {
        format!("Multiplique cada termo de {} por cada termo de {}.", f.node.text(), g.node.text())
    };
    ctx.push(
        say,
        math(chain(vec![sum(prods, ops), seq_node(&res), p.node()])),
        Some("Distributiva: A(B + C) = AB + AC.".to_string()),
    );
    Ok(p)
}

/// `(A + B)(A − B)` em qualquer ordem: devolve A, B (positivo) e se os termos estavam fora de ordem.
fn sum_difference(f: &[Term], g: &[Term]) -> Option<(Term, Term, bool)> {
    if f.len() != 2 || g.len() != 2 {
        return None;
    }
    for (i, j) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let (fo, go) = (&f[1 - i], &g[1 - j]);
        if f[i] == g[j] && *fo == neg(go) {
            let b = if fo.0.is_negative() { go.clone() } else { fo.clone() };
            return Some((f[i].clone(), b, i != 0 || j != 0));
        }
    }
    None
}

pub(super) fn list(xs: &[String]) -> String {
    match xs.len() {
        0 => String::new(),
        1 => xs[0].clone(),
        k => format!("{} e {}", xs[..k - 1].join(", "), xs[k - 1]),
    }
}

const ORDINAL: [&str; 6] = ["Primeira", "Segunda", "Terceira", "Quarta", "Quinta", "Sexta"];

fn expand_sum(n: &Node, ctx: &mut Ctx) -> Result<Poly, String> {
    let Node::Sum { items, ops } = n else {
        return Poly::of(n);
    };
    // As partes, cada uma com o sinal que vem antes dela.
    let mut parts: Vec<(bool, &Node)> = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let mut plus = i == 0 || ops[i - 1] == "+";
        let mut node = it;
        if let Node::Neg { e } = it
            && !is_term(it)
        {
            plus = !plus;
            node = e;
        }
        parts.push((plus, node));
    }
    let ready = |m: &Node| is_term(m) || matches!(m, Node::Group { e } if written_terms(e).is_some());
    let todo = parts.iter().filter(|(_, m)| !ready(m)).count();
    if todo > 0 {
        ctx.push(
            format!(
                "São {} partes ligadas por + e −. Desenvolva separadamente {}; os sinais entre as partes ficam \
                 para depois.",
                parts.len(),
                if todo == 1 { "a parte que tem produto ou potência" } else { "cada parte que tem produto ou potência" }
            ),
            None,
            None,
        );
    }
    let mut polys = Vec::new();
    for (i, (_, m)) in parts.iter().enumerate() {
        if ready(m) {
            polys.push(Poly::of(m)?);
        } else {
            ctx.prefix = Some(format!("{} parte:", ORDINAL[i.min(5)]));
            polys.push(expand(m, ctx)?);
            ctx.prefix = None;
        }
    }
    // Trocar cada parte pelo que deu.
    let mut shown = Vec::new();
    let mut sops = Vec::new();
    for (i, (plus, _)) in parts.iter().enumerate() {
        let p = &polys[i];
        let mut node = if p.terms().len() > 1 || (i > 0 && p.terms().first().is_some_and(|t| t.0.is_negative())) {
            group(p.node())
        } else {
            p.node()
        };
        if i == 0 && !plus {
            node = Node::minus(node);
        }
        if i > 0 {
            sops.push(if *plus { "+" } else { "−" });
        }
        shown.push(node);
    }
    let replaced = sum(shown, sops);
    if todo > 0 {
        ctx.push("Troque cada parte pelo que deu, entre parênteses:".to_string(), math(replaced.clone()), None);
    }
    // Tirar os parênteses.
    let mut flat: Vec<Term> = Vec::new();
    let mut flips = Vec::new();
    for (i, (plus, _)) in parts.iter().enumerate() {
        let ts = polys[i].terms();
        if !plus && ts.len() > 1 {
            flips.push(format!(
                "−({}) vira {}",
                polys[i].node().text(),
                seq_node(&ts.iter().map(neg).collect::<Vec<_>>()).text()
            ));
        }
        flat.extend(ts.into_iter().map(|t| if *plus { t } else { neg(&t) }));
    }
    if replaced.text() != seq_node(&flat).text() {
        let say = if flips.is_empty() {
            "Tire os parênteses: depois de um +, os sinais de dentro ficam.".to_string()
        } else {
            format!(
                "Tire os parênteses: depois de um +, os sinais de dentro ficam; depois de um −, todos trocam. \
                 Aqui, {}.",
                list(&flips)
            )
        };
        ctx.push(say, math(chain(vec![replaced, seq_node(&flat)])), None);
    }
    // Juntar os semelhantes.
    let p = Poly::from_terms(&flat)?;
    let mut groups: Vec<Vec<Term>> = Vec::new();
    for t in &flat {
        match groups.iter_mut().find(|g| g[0].1 == t.1) {
            Some(g) => g.push(t.clone()),
            None => groups.push(vec![t.clone()]),
        }
    }
    let joins: Vec<String> = groups
        .iter()
        .filter(|g| g.len() > 1)
        .map(|g| {
            let total = Poly::from_terms(g).map(|q| q.node().text()).unwrap_or_default();
            format!("{} = {total}", seq_node(g).text())
        })
        .collect();
    let say = if joins.is_empty() {
        "Não há termos semelhantes (mesmas letras com os mesmos expoentes) para juntar.".to_string()
    } else {
        format!(
            "Junte os termos semelhantes, os que têm as mesmas letras com os mesmos expoentes: {}.",
            joins.join("; ")
        )
    };
    ctx.push(say, math(chain(vec![seq_node(&flat), p.node()])), None);
    Ok(p)
}
