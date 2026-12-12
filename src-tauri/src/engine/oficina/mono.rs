//! Monômios (ESPEC-v7 §3.2): somar semelhantes, multiplicar, dividir, elevar e tirar raiz, passo a passo.

use std::collections::BTreeMap;

use super::expand::{chain, group, inside, list, neg, times, wrap};
use super::node::Node;
use super::poly::{Poly, Term, add_q, mono_node, mul_q, mul_term, seq_node, term_node};
use super::typst::{self, Item};
use super::{Show, Step};
use crate::engine::q::Q;

/// Uma resposta do gabarito: `$-10a^3b$`, `$2x + 3y$`.
pub fn parse_answer(s: &str) -> Result<Poly, String> {
    Poly::of(&typst::expr(s.trim().trim_matches('$'))?)
}

/// A resposta e os passos.
pub fn solve(item: &Item) -> Result<(Poly, Vec<Step>), String> {
    let n = &item.node;
    let mut s = Vec::new();
    let p = eval(n, &mut s)?;
    if s.is_empty() {
        s.push(step(already(n), None, None));
    }
    let text = p.node().text();
    s.push(step(
        format!("Resposta: {text}."),
        Some(Show::Answer {
            text,
            node: Some(p.node()),
        }),
        None,
    ));
    Ok((p, s))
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

/// Um monômio escrito, sem conta a fazer: `5a²b`, `−4m`, `0x⁵`. O coeficiente pode ser zero.
fn written(n: &Node) -> Option<Term> {
    match n {
        Node::Neg { e } => written(e).map(|t| neg(&t)),
        Node::Mul { items, dots } if dots.iter().all(|d| !d) => {
            let mut t: Term = (Q::int(1), vec![]);
            for (i, it) in items.iter().enumerate() {
                if i > 0 && matches!(it, Node::Num { .. }) {
                    return None;
                }
                t = mul_term(&t, &atom(it)?).ok()?;
            }
            Some(t)
        }
        n => atom(n),
    }
}

fn atom(n: &Node) -> Option<Term> {
    match n {
        Node::Num { v } => Some((Q::int(i64::try_from(*v).ok()?), vec![])),
        Node::Var { v } => Some((Q::int(1), vec![(*v, 1)])),
        Node::Pow { base, exp } => match (&**base, &**exp) {
            (Node::Var { v }, Node::Num { v: e }) => Some((Q::int(1), vec![(*v, u32::try_from(*e).ok()?)])),
            _ => None,
        },
        _ => None,
    }
}

/// Um monômio escrito, talvez entre parênteses: aparece como está.
fn ready(n: &Node) -> Option<Term> {
    written(n.inner())
}

fn one(p: &Poly) -> Result<Term, String> {
    match p.terms().as_slice() {
        [] => Ok((Q::ZERO, vec![])),
        [t] => Ok(t.clone()),
        _ => Err(format!("{} não é um monômio", p.node().text())),
    }
}

fn term_poly(t: &Term) -> Result<Poly, String> {
    Poly::from_terms(std::slice::from_ref(t))
}

/// Um operando: o valor e como aparece na conta seguinte.
fn operand(n: &Node, s: &mut Vec<Step>) -> Result<(Term, Option<Node>), String> {
    match ready(n) {
        Some(t) => Ok((t, Some(n.clone()))),
        None => Ok((one(&eval(n, s)?)?, None)),
    }
}

fn eval(n: &Node, s: &mut Vec<Step>) -> Result<Poly, String> {
    if let Some(t) = written(n) {
        if t.0 == Q::ZERO && !t.1.is_empty() {
            s.push(step(
                format!("{} = 0: zero vezes qualquer coisa dá zero.", n.text()),
                math(chain(vec![n.clone(), Node::num(0)])),
                None,
            ));
        }
        return term_poly(&t);
    }
    match n {
        Node::Group { e } => eval(e, s),
        Node::Neg { e } => negate(e, s),
        Node::Sum { items, ops } => add(n, items, ops, s),
        Node::Mul { items, dots } => multiply(n, items, dots, s),
        Node::Pow { base, exp } => power(base, exp, s),
        Node::Frac { num, den } => divide(num, den, s),
        Node::Root { index, e } => root(n, *index, e, s),
        _ => Err(format!("não sei simplificar {}", n.text())),
    }
}

/// O que dizer quando já não há conta: `−3x²` (o expoente pega só o x).
fn already(n: &Node) -> String {
    let mut say = format!("{} já está simplificado.", n.text());
    if let Node::Neg { e } = n
        && let Node::Mul { items, .. } = &**e
        && let Some(Node::Pow { base, exp }) = items.iter().find(|i| matches!(i, Node::Pow { .. }))
    {
        say.push_str(&format!(
            " Cuidado: o expoente {} pega só o {}; o −{} não vai à potência.",
            exp.text(),
            base.text(),
            items[0].text()
        ));
    }
    say
}

// ---------- Números ----------

pub(super) fn q_node(q: Q) -> Node {
    let m = Node::num(q.num.unsigned_abs());
    let m = if q.den == 1 {
        m
    } else {
        Node::Frac {
            num: Box::new(m),
            den: Box::new(Node::num(q.den)),
        }
    };
    if q.is_negative() { Node::minus(m) } else { m }
}

fn q_text(q: Q) -> String {
    q_node(q).text()
}

/// Um número como fator: negativo entre parênteses, `(−2)`.
fn q_factor(q: Q) -> String {
    if q.is_negative() { format!("({})", q_text(q)) } else { q_text(q) }
}

fn pow_q(q: Q, k: u32) -> Result<Q, String> {
    let mut r = Q::int(1);
    for _ in 0..k {
        r = mul_q(r, q)?;
    }
    Ok(r)
}

/// `k`-ésima raiz inteira exata, por busca binária.
pub(super) fn iroot(n: u64, k: u32) -> Option<u64> {
    let (mut lo, mut hi) = (0u64, n.min(1 << 32) + 1);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        match mid.checked_pow(k) {
            Some(p) if p <= n => lo = mid,
            _ => hi = mid,
        }
    }
    (lo.checked_pow(k) == Some(n)).then_some(lo)
}

fn var_pow(v: char, e: u32) -> Node {
    mono_node(Q::int(1), &vec![(v, e)])
}

/// `(−3)²`, `7²`.
fn q_pow_text(q: Q, k: u32) -> String {
    let base = if q.is_negative() { group(q_node(q)) } else { q_node(q) };
    Node::Pow {
        base: Box::new(base),
        exp: Box::new(Node::num(k as u64)),
    }
    .text()
}

// ---------- O − da frente ----------

fn negate(e: &Node, s: &mut Vec<Step>) -> Result<Poly, String> {
    let p = eval(e, s)?;
    let m = p.neg();
    let both = p.terms().first().is_some_and(|t| t.0.is_negative());
    let why = match e.inner() {
        Node::Pow { .. } => Some("O − de fora não entra na potência: só o que está entre parênteses é elevado."),
        Node::Root { .. } => Some("O − está fora da raiz: tire a raiz primeiro e ponha o − depois."),
        _ => None,
    };
    let shown = Node::minus(group(p.node()));
    s.push(step(
        format!(
            "Agora o − da frente troca o sinal{}: {} = {}.",
            if both { "; menos com menos dá mais" } else { "" },
            shown.text(),
            m.node().text()
        ),
        math(chain(vec![shown, m.node()])),
        why,
    ));
    Ok(m)
}

// ---------- Somar ----------

fn add(n: &Node, items: &[Node], ops: &[String], s: &mut Vec<Step>) -> Result<Poly, String> {
    let mut flat: Vec<Term> = Vec::new();
    let mut shown = Vec::new();
    let mut shown_ops = Vec::new();
    let mut notes = Vec::new();
    let mut worked = false;
    for (i, it) in items.iter().enumerate() {
        let op = if i == 0 { "+" } else { ops[i - 1].as_str() };
        let t = if let Some(t) = written(it) {
            t
        } else if let Node::Group { e } = it
            && let Some(t) = written(e)
        {
            if i > 0 {
                let signed = if op == "+" { t.clone() } else { neg(&t) };
                let rule = match (op == "+", t.0.is_negative()) {
                    (false, true) => ", menos com menos dá mais",
                    (true, true) => ", mais com menos dá menos",
                    (false, false) => ", o − troca o sinal",
                    (true, false) => "",
                };
                notes.push(format!(
                    "{op}{} = {}{}{rule}",
                    it.text(),
                    if signed.0.is_negative() { "−" } else { "+" },
                    mono_node(signed.0, &signed.1).text()
                ));
            }
            t
        } else {
            worked = true;
            one(&eval(it, s)?)?
        };
        if i == 0 {
            shown.push(term_node(&t));
        } else {
            shown_ops.push(op);
            shown.push(inside(&t));
        }
        flat.push(if op == "+" { t } else { neg(&t) });
    }
    let flat_node = seq_node(&flat);
    if worked {
        let mut say = "Troque cada parte pelo que deu.".to_string();
        if !notes.is_empty() {
            say.push_str(&format!(" Tirando os parênteses: {}.", notes.join("; ")));
        }
        s.push(step(say, math(chain(vec![sum_node(shown, shown_ops), flat_node])), None));
    } else if !notes.is_empty() {
        s.push(step(
            format!("Tire os parênteses: {}.", notes.join("; ")),
            math(chain(vec![n.clone(), flat_node])),
            None,
        ));
    }
    combine(&flat, s)
}

fn sum_node(items: Vec<Node>, ops: Vec<&str>) -> Node {
    if items.len() == 1 {
        return items.into_iter().next().unwrap_or(Node::num(0));
    }
    Node::Sum {
        items,
        ops: ops.into_iter().map(String::from).collect(),
    }
}

const LIKE_WHY: &str = "Distributiva ao contrário: 3x + 5x = (3 + 5)x = 8x. Só dá para fazer isso com termos \
                        semelhantes, que têm as mesmas letras com os mesmos expoentes.";

/// Junta os termos semelhantes de uma soma já sem parênteses.
fn combine(flat: &[Term], s: &mut Vec<Step>) -> Result<Poly, String> {
    let ts: Vec<Term> = flat.iter().filter(|t| t.0 != Q::ZERO).cloned().collect();
    let p = Poly::from_terms(&ts)?;
    let mut groups: Vec<Vec<Term>> = Vec::new();
    for t in &ts {
        match groups.iter_mut().find(|g| g[0].1 == t.1) {
            Some(g) => g.push(t.clone()),
            None => groups.push(vec![t.clone()]),
        }
    }
    if ts.len() <= 1 {
        return Ok(p);
    }
    if groups.len() == ts.len() {
        let names: Vec<String> = ts.iter().map(|t| term_node(t).text()).collect();
        s.push(step(
            format!(
                "{} não são semelhantes: as letras ou os expoentes não são os mesmos. Não dá para juntar; fica {}.",
                list(&names),
                p.node().text()
            ),
            None,
            Some(
                "Só se juntam termos semelhantes, com as mesmas letras e os mesmos expoentes. x³ + x² não é x⁵: \
                 somar não junta expoentes; isso só acontece ao multiplicar.",
            ),
        ));
        return Ok(p);
    }
    if let [g] = groups.as_slice() {
        let mono = &g[0].1;
        let coefs = coef_sum(g);
        let total = g.iter().try_fold(Q::ZERO, |a, t| add_q(a, t.0))?;
        let mid = if mono.is_empty() {
            group(coefs.clone())
        } else {
            Node::Mul {
                items: vec![group(coefs.clone()), mono_node(Q::int(1), mono)],
                dots: vec![false],
            }
        };
        let lit = mono_node(Q::int(1), mono).text();
        let end = if total == Q::ZERO {
            format!(" Dá 0{lit}, que é 0.")
        } else {
            String::new()
        };
        s.push(step(
            format!(
                "São termos semelhantes: todos têm a parte literal {lit}. Some os números e conserve a parte \
                 literal: {} = {}.{end}",
                coefs.text(),
                q_text(total)
            ),
            math(chain(vec![seq_node(&ts), mid, p.node()])),
            Some(LIKE_WHY),
        ));
        return Ok(p);
    }
    let joins: Vec<String> = groups
        .iter()
        .filter(|g| g.len() > 1)
        .map(|g| {
            let total = Poly::from_terms(g).map(|q| q.node().text()).unwrap_or_default();
            format!("{} = {total}", seq_node(g).text())
        })
        .collect();
    s.push(step(
        format!(
            "Junte os termos semelhantes, os que têm as mesmas letras com os mesmos expoentes: {}.",
            joins.join("; ")
        ),
        math(chain(vec![seq_node(&ts), p.node()])),
        Some(LIKE_WHY),
    ));
    Ok(p)
}

/// Os coeficientes com os sinais: `3 + 5`, `−4 + 9`, `8 − 1`.
fn coef_sum(g: &[Term]) -> Node {
    let mut items = vec![q_node(g[0].0)];
    let mut ops = Vec::new();
    for t in &g[1..] {
        ops.push(if t.0.is_negative() { "−" } else { "+" });
        items.push(q_node(if t.0.is_negative() { -t.0 } else { t.0 }));
    }
    sum_node(items, ops)
}

// ---------- Multiplicar ----------

/// Os fatores separados pelos `·`; sem nenhum `·`, cada item é um fator.
pub(super) fn factors(items: &[Node], dots: &[bool]) -> Vec<Node> {
    if dots.iter().all(|d| !d) {
        return items.to_vec();
    }
    let mut out = Vec::new();
    let mut cur = vec![items[0].clone()];
    for (d, it) in dots.iter().zip(&items[1..]) {
        if *d {
            out.push(glue(std::mem::take(&mut cur)));
        }
        cur.push(it.clone());
    }
    out.push(glue(cur));
    out
}

pub(super) fn glue(mut v: Vec<Node>) -> Node {
    if v.len() == 1 {
        return v.remove(0);
    }
    let dots = vec![false; v.len() - 1];
    Node::Mul { items: v, dots }
}

fn multiply(n: &Node, items: &[Node], dots: &[bool], s: &mut Vec<Step>) -> Result<Poly, String> {
    let fs = factors(items, dots);
    let mut ts = Vec::new();
    let mut shown = Vec::new();
    let mut all_ready = true;
    for f in &fs {
        let (t, orig) = operand(f, s)?;
        all_ready &= orig.is_some();
        shown.push(orig.unwrap_or_else(|| inside(&t)));
        ts.push(t);
    }
    let mut r: Term = (Q::int(1), vec![]);
    for t in &ts {
        r = mul_term(&r, t)?;
    }
    let shown = if all_ready { n.clone() } else { times(shown) };
    if ts.iter().any(|t| t.0 == Q::ZERO) {
        s.push(step(
            "Um fator é zero: o produto é 0.".to_string(),
            math(chain(vec![shown, Node::num(0)])),
            None,
        ));
        return Ok(Poly::default());
    }
    s.push(step(
        product_say(&ts)?,
        math(chain(vec![shown, term_node(&r)])),
        Some(
            "Numa multiplicação a ordem não importa: dá para juntar número com número e letra com letra. \
             Mesma letra, multiplicando: some os expoentes, porque x² · x³ = (x · x) · (x · x · x) = x⁵.",
        ),
    ));
    term_poly(&r)
}

fn product_say(ts: &[Term]) -> Result<String, String> {
    let nums: Vec<Q> = ts.iter().map(|t| t.0).filter(|q| *q != Q::int(1)).collect();
    let mut say = if nums.is_empty() {
        "Multiplique letra com letra.".to_string()
    } else {
        "Multiplique número com número e letra com letra.".to_string()
    };
    if nums.len() > 1 {
        let total = nums.iter().try_fold(Q::int(1), |a, q| mul_q(a, *q))?;
        let ps: Vec<String> = nums.iter().map(|q| q_factor(*q)).collect();
        say.push_str(&format!(" Números: {} = {}.", ps.join(" · "), q_text(total)));
    } else if let [q] = nums.as_slice() {
        say.push_str(&format!(" O número fica {}.", q_text(*q)));
    }
    let mut letters: BTreeMap<char, Vec<u32>> = BTreeMap::new();
    for t in ts {
        for (v, e) in &t.1 {
            letters.entry(*v).or_default().push(*e);
        }
    }
    let mut parts = Vec::new();
    for (v, es) in &letters {
        let total: u32 = es.iter().sum();
        if es.len() == 1 {
            parts.push(format!("{} fica como está", var_pow(*v, total).text()));
        } else {
            let ps: Vec<String> = es.iter().map(|e| var_pow(*v, *e).text()).collect();
            parts.push(format!("{} = {}", ps.join(" · "), var_pow(*v, total).text()));
        }
    }
    if !parts.is_empty() {
        say.push_str(&format!(" Letras, somando os expoentes: {}.", parts.join("; ")));
    }
    Ok(say)
}

// ---------- Dividir ----------

fn divide(num: &Node, den: &Node, s: &mut Vec<Step>) -> Result<Poly, String> {
    let (a, an) = operand(num, s)?;
    let (b, bn) = operand(den, s)?;
    if b.0 == Q::ZERO {
        return Err("divisão por zero".into());
    }
    let shown = Node::Frac {
        num: Box::new(an.unwrap_or_else(|| term_node(&a))),
        den: Box::new(bn.unwrap_or_else(|| term_node(&b))),
    };
    let coef = a.0.checked_mul(Q::new(b.0.num.signum() * b.0.den as i64, b.0.num.unsigned_abs()))
        .ok_or("número grande demais")?;
    let mut say = "Divida número por número e letra por letra.".to_string();
    if a.0 != Q::int(1) || b.0 != Q::int(1) {
        say.push_str(&format!(" Números: {} ÷ {} = {}.", q_factor(a.0), q_factor(b.0), q_text(coef)));
    }
    let mut mono = Vec::new();
    let mut parts = Vec::new();
    for (v, ea) in &a.1 {
        let eb = b.1.iter().find(|(x, _)| x == v).map_or(0, |(_, e)| *e);
        let (pa, pb) = (var_pow(*v, *ea).text(), var_pow(*v, eb).text());
        if eb == 0 {
            parts.push(format!("{pa} fica como está"));
        } else if eb == *ea {
            parts.push(format!("{pa} ÷ {pb} = 1, e o {v} some"));
        } else if eb < *ea {
            parts.push(format!("{pa} ÷ {pb} = {}", var_pow(*v, ea - eb).text()));
        }
        if eb > *ea {
            return Err(format!("{pb} não divide {pa}"));
        }
        if ea > &eb {
            mono.push((*v, ea - eb));
        }
    }
    if b.1.iter().any(|(v, _)| !a.1.iter().any(|(x, _)| x == v)) {
        return Err("letra só no denominador".into());
    }
    if !parts.is_empty() {
        say.push_str(&format!(" Letras, subtraindo os expoentes: {}.", parts.join("; ")));
    }
    let r: Term = (coef, mono);
    s.push(step(
        say,
        math(chain(vec![shown, term_node(&r)])),
        Some(
            "Mesma letra, dividindo: subtraia os expoentes, porque x⁵/x² = (x · x · x · x · x)/(x · x): dois x se \
             cancelam e sobra x³.",
        ),
    ));
    term_poly(&r)
}

// ---------- Potência ----------

fn power(base: &Node, exp: &Node, s: &mut Vec<Step>) -> Result<Poly, String> {
    let k = match exp.inner() {
        Node::Num { v } if *v <= 12 => *v as u32,
        _ => return Err("expoente que não é um número pequeno".into()),
    };
    let (t, orig) = operand(base, s)?;
    let shown = Node::Pow {
        base: Box::new(orig.unwrap_or_else(|| wrap(&term_node(&t)))),
        exp: Box::new(exp.clone()),
    };
    let coef = pow_q(t.0, k)?;
    let mono: Vec<(char, u32)> = t.1.iter().map(|(v, e)| (*v, e * k)).collect();
    let mut say = format!("Cada fator vai à potência {k}.");
    if t.0 != Q::int(1) {
        let label = if t.0 == Q::int(-1) { "Sinal" } else { "Número" };
        say.push_str(&format!(" {label}: {} = {}", q_pow_text(t.0, k), q_text(coef)));
        if t.0.is_negative() {
            say.push_str(if k.is_multiple_of(2) {
                " (expoente par: o − some)"
            } else {
                " (expoente ímpar: o − fica)"
            });
        }
        say.push('.');
    }
    if !t.1.is_empty() {
        let ps: Vec<String> = t
            .1
            .iter()
            .map(|(v, e)| format!("{} vira {}", var_pow(*v, *e).text(), var_pow(*v, e * k).text()))
            .collect();
        say.push_str(&format!(" Letras, multiplicando cada expoente por {k}: {}.", ps.join(", ")));
    }
    let r: Term = (coef, mono);
    s.push(step(
        say,
        math(chain(vec![shown, term_node(&r)])),
        Some(
            "Potência de um produto: (2x)³ = 2x · 2x · 2x = 8x³, cada fator vai à potência. Potência de potência: \
             (x²)³ = x² · x² · x² = x⁶, os expoentes se multiplicam.",
        ),
    ));
    term_poly(&r)
}

// ---------- Raiz ----------

fn root_sign(k: u32) -> String {
    match k {
        2 => "√".to_string(),
        3 => "∛".to_string(),
        4 => "∜".to_string(),
        k => format!("{k}√"),
    }
}

fn root(n: &Node, k: u32, e: &Node, s: &mut Vec<Step>) -> Result<Poly, String> {
    let (t, orig) = operand(e, s)?;
    let shown = Node::Root {
        index: k,
        e: Box::new(orig.unwrap_or_else(|| term_node(&t))),
    };
    if t.0 == Q::ZERO {
        let say = if t.1.is_empty() {
            format!("{}0 = 0.", root_sign(k))
        } else {
            format!(
                "{} = 0: zero vezes qualquer coisa dá zero; e {}0 = 0.",
                e.text(),
                root_sign(k)
            )
        };
        s.push(step(say, math(chain(vec![n.clone(), Node::num(0)])), None));
        return Ok(Poly::default());
    }
    if k.is_multiple_of(2) && t.0.is_negative() {
        return Err("raiz de índice par de um número negativo".into());
    }
    let rn = iroot(t.0.num.unsigned_abs(), k).ok_or("o número não é uma potência exata")?;
    let rd = iroot(t.0.den, k).ok_or("o número não é uma potência exata")?;
    let coef = Q::new(if t.0.is_negative() { -(rn as i64) } else { rn as i64 }, rd);
    let mut mono = Vec::new();
    let mut parts = Vec::new();
    for (v, ex) in &t.1 {
        if !ex.is_multiple_of(k) {
            return Err(format!("o expoente de {v} não é múltiplo de {k}"));
        }
        mono.push((*v, ex / k));
        parts.push(format!(
            "{}({}) = {}",
            root_sign(k),
            var_pow(*v, *ex).text(),
            var_pow(*v, ex / k).text()
        ));
    }
    let name = match k {
        2 => "Raiz quadrada",
        3 => "Raiz cúbica",
        _ => "Raiz",
    };
    let mut say = if t.0 == Q::int(1) {
        format!("{name}: divida cada expoente por {k}.")
    } else {
        format!("{name}: tire a raiz do número e divida cada expoente por {k}.")
    };
    if t.0 != Q::int(1) {
        let rad = if t.0.is_negative() { format!("({})", q_text(t.0)) } else { q_text(t.0) };
        say.push_str(&format!(
            " Número: {}{rad} = {}, porque {} = {}.",
            root_sign(k),
            q_text(coef),
            q_pow_text(coef, k),
            q_text(t.0)
        ));
    }
    if !parts.is_empty() {
        say.push_str(&format!(" Letras: {}.", parts.join(", ")));
    }
    let why = if k == 2 {
        "√(x⁴) = x², porque (x²)² = x⁴: dividir o expoente por 2 desfaz o quadrado. As letras são positivas, então \
         √(x²) = x, sem módulo."
    } else {
        "∛(x⁶) = x², porque (x²)³ = x⁶: dividir o expoente por 3 desfaz o cubo. A raiz cúbica de um número \
         negativo existe e é negativa: ∛(−8) = −2."
    };
    let r: Term = (coef, mono);
    s.push(step(say, math(chain(vec![shown, term_node(&r)])), Some(why)));
    term_poly(&r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_roots() {
        assert_eq!(iroot(27, 3), Some(3));
        assert_eq!(iroot(144, 2), Some(12));
        assert_eq!(iroot(50, 2), None);
        assert_eq!(iroot(0, 3), Some(0));
        assert_eq!(iroot(1, 2), Some(1));
    }

    #[test]
    fn written_monomials() {
        let t = written(&typst::expr("-5a^2b").unwrap()).unwrap();
        assert_eq!(term_node(&t).text(), "−5a²b");
        assert!(written(&typst::expr("4x dot 3x").unwrap()).is_none());
        assert_eq!(written(&typst::expr("0x^5").unwrap()).unwrap().0, Q::ZERO);
    }
}
