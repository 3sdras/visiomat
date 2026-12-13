//! Função exponencial (tópico 09) e logaritmos (09.1), passo a passo: potências, equações de mesma
//! base, propriedades e equações com logaritmos.

use super::expand::chain;
use super::expo;
use super::mono::q_node;
use super::node::Node;
use super::poly::Poly;
use super::trig::{eq, group, lines, math, statement, step};
use super::typst::Item;
use super::{Show, Step};
use crate::engine::q::Q;

#[derive(Clone, Debug)]
pub enum Answer {
    Num(Q),
    Word(String),
    /// Uma conta ou relação escrita; compara pelo texto.
    Expr(Node),
}

impl PartialEq for Answer {
    fn eq(&self, o: &Answer) -> bool {
        match (self, o) {
            (Answer::Num(a), Answer::Num(b)) => a == b,
            (Answer::Word(a), Answer::Word(b)) => a == b,
            (Answer::Expr(a), Answer::Expr(b)) => a.text() == b.text(),
            _ => false,
        }
    }
}

const WORDS: [&str; 6] = ["sem solução", "nunca", "cresce", "decresce", "não existe", "sim"];

pub fn answer_text(a: &Answer) -> String {
    match a {
        Answer::Num(q) => q_node(*q).text(),
        Answer::Word(w) => w.clone(),
        Answer::Expr(n) => n.text(),
    }
}

fn answer_node(a: &Answer) -> Option<Node> {
    match a {
        Answer::Num(q) => Some(q_node(*q)),
        Answer::Word(_) => None,
        Answer::Expr(n) => Some(n.clone()),
    }
}

/// Um número racional escrito: `3`, `−2`, `1/8`.
fn rational(n: &Node) -> Option<Q> {
    match n {
        Node::Num { v } => Some(Q::int(i64::try_from(*v).ok()?)),
        Node::Neg { e } => rational(e).map(|q| -q),
        Node::Group { e } => rational(e),
        Node::Frac { num, den } => qd(rational(num)?, rational(den)?).ok(),
        _ => None,
    }
}

pub fn parse_answer(s: &str) -> Result<Answer, String> {
    let t = s.trim();
    if WORDS.contains(&t) {
        return Ok(Answer::Word(t.into()));
    }
    let n = super::typst::expr(t.trim_matches('$'))?;
    // `x = 3` é o número 3.
    if let Node::Eq { items } = &n
        && items.len() == 2 && items[0] == x()
            && let Some(q) = rational(&items[1]) {
                return Ok(Answer::Num(q));
            }
    Ok(match rational(&n) {
        Some(q) => Answer::Num(q),
        None => Answer::Expr(n),
    })
}

// ---------- Números ----------

fn big() -> String {
    "número grande demais".to_string()
}

fn qm(a: Q, b: Q) -> Result<Q, String> {
    a.checked_mul(b).ok_or_else(big)
}

fn qs(a: Q, b: Q) -> Result<Q, String> {
    a.checked_sub(b).ok_or_else(big)
}

fn qa(a: Q, b: Q) -> Result<Q, String> {
    a.checked_add(b).ok_or_else(big)
}

fn qd(a: Q, b: Q) -> Result<Q, String> {
    if b == Q::ZERO {
        return Err("divisão por zero".into());
    }
    let den = i64::try_from(b.den).map_err(|_| big())?;
    qm(a, Q::new(b.num.signum() * den, b.num.unsigned_abs()))
}

fn qpow(q: Q, k: i64) -> Result<Q, String> {
    let mut r = Q::int(1);
    for _ in 0..k.unsigned_abs() {
        r = qm(r, q)?;
    }
    if k < 0 { qd(Q::int(1), r) } else { Ok(r) }
}

/// `n = c^k` com k ≥ 0.
fn log_int(n: u64, c: u64) -> Option<i64> {
    let (mut v, mut k) = (1u64, 0i64);
    while v < n {
        v = v.checked_mul(c)?;
        k += 1;
    }
    (v == n).then_some(k)
}

/// `q = c^k`, k inteiro (negativo para frações `1/c^k`).
fn log_q(q: Q, c: u64) -> Option<i64> {
    if q.num <= 0 {
        return None;
    }
    match (q.num, q.den) {
        (n, 1) => log_int(n as u64, c),
        (1, d) => log_int(d, c).map(|k| -k),
        _ => None,
    }
}

/// A menor base inteira em que `a` e `b` são potências: `(c, m, n)` com `a = c^m`, `b = c^n`.
fn common(a: Q, b: Q) -> Option<(u64, i64, i64)> {
    (2..=1000u64).find_map(|c| {
        let m = log_q(a, c)?;
        let n = log_q(b, c)?;
        (m != 0).then_some((c, m, n))
    })
}

fn x() -> Node {
    Node::Var { v: 'x' }
}

fn num(q: Q) -> Node {
    q_node(q)
}

fn pow(base: Node, exp: Node) -> Node {
    let base = match base {
        Node::Frac { .. } | Node::Neg { .. } | Node::Pow { .. } => group(base),
        b => b,
    };
    Node::Pow {
        base: Box::new(base),
        exp: Box::new(exp),
    }
}

fn log(base: Node, arg: Node) -> Node {
    let arg = match arg {
        Node::Num { .. } | Node::Var { .. } | Node::Group { .. } => arg,
        a => group(a),
    };
    Node::Log {
        base: Box::new(base),
        arg: Box::new(arg),
    }
}

/// `px + q` escrito.
fn lin_node(p: Q, q: Q) -> Result<Node, String> {
    Ok(Poly::from_terms(&[(p, vec![('x', 1)]), (q, vec![])])?.node())
}

/// `px + q` de uma conta de 1º grau.
fn lin(n: &Node) -> Option<(Q, Q)> {
    let p = Poly::of(n).ok()?;
    let mut a = Q::ZERO;
    let mut b = Q::ZERO;
    for (c, m) in p.terms() {
        match m.as_slice() {
            [] => b = c,
            [('x', 1)] => a = c,
            _ => return None,
        }
    }
    Some((a, b))
}

const SAME_BASE_WHY: &str = "Com base positiva e diferente de 1, a potência é crescente ou decrescente: expoentes \
                             diferentes dão valores diferentes. Por isso, se as bases são iguais, os expoentes também são.";
const POW_POW_WHY: &str = "(cᵐ)ᵉ é cᵐ multiplicado por si mesmo e vezes: os expoentes se multiplicam.";
const ZERO_WHY: &str = "Qualquer base diferente de zero elevada a 0 dá 1.";
const FACTOR_WHY: &str = "c^(x + k) = cᵏ · cˣ: somar expoentes é multiplicar potências de mesma base. Assim todos os \
                          termos ficam múltiplos de cˣ.";
const EXP_POS_WHY: &str = "Com base positiva, aˣ é sempre positivo: nunca chega a 0 nem fica negativo.";
const LOG_WHY: &str = "log_a b é o expoente que se põe em a para obter b: log_a b = x quer dizer aˣ = b.";
const LOG_RULES_WHY: &str = "Como aᵐ · aⁿ = aᵐ⁺ⁿ, o logaritmo de um produto é a soma dos logaritmos; do quociente, a \
                             diferença; e de uma potência, o expoente vezes o logaritmo.";
const LOG_ONE_WHY: &str = "Logaritmo é injetivo: com a mesma base, log_a u = log_a v só quando u = v.";

/// Resolve `px + q = r`, mostrando a conta.
fn solve_lin(p: Q, q: Q, r: Q, s: &mut Vec<Step>) -> Result<Q, String> {
    let v = qd(qs(r, q)?, p)?;
    if p == Q::int(1) && q == Q::ZERO {
        return Ok(v);
    }
    s.push(step(
        "Resolva a equação do 1º grau.".into(),
        lines(vec![eq(lin_node(p, q)?, num(r)), eq(x(), num(v))]),
        None,
    ));
    Ok(v)
}

/// `a^(px + q) = b`: mesma base nos dois lados e iguala os expoentes.
fn same_base(a: Q, p: Q, q: Q, b: Q, s: &mut Vec<Step>) -> Result<Q, String> {
    let e = lin_node(p, q)?;
    if b == Q::int(1) {
        s.push(step(
            format!("1 = {}: o expoente tem de ser 0.", pow(num(a), Node::num(0)).text()),
            math(eq(e, Node::num(0))),
            Some(ZERO_WHY),
        ));
        return solve_lin(p, q, Q::ZERO, s);
    }
    let (c, m, n) = common(a, b).ok_or_else(|| format!("{} e {} não têm base comum", num(a).text(), num(b).text()))?;
    let cn = Node::num(c);
    let mut ls = Vec::new();
    if m != 1 {
        ls.push(eq(num(a), pow(cn.clone(), num(Q::int(m)))));
    }
    if n != 1 || ls.is_empty() {
        ls.push(eq(num(b), pow(cn.clone(), num(Q::int(n)))));
    }
    s.push(step(format!("Escreva tudo como potência de {c}."), lines(ls), None));
    let (mp, mq) = (qm(Q::int(m), p)?, qm(Q::int(m), q)?);
    if m != 1 {
        let left = pow(pow(cn.clone(), num(Q::int(m))), e.clone());
        s.push(step(
            "Potência de potência: multiplique os expoentes.".into(),
            math(eq(
                chain(vec![left, pow(cn.clone(), lin_node(mp, mq)?)]),
                pow(cn.clone(), num(Q::int(n))),
            )),
            Some(POW_POW_WHY),
        ));
    }
    s.push(step(
        "Mesma base: iguale os expoentes.".into(),
        math(eq(lin_node(mp, mq)?, num(Q::int(n)))),
        Some(SAME_BASE_WHY),
    ));
    solve_lin(mp, mq, Q::int(n), s)
}

/// Uma parcela `k · a^(x + j)`: (k, a, p, q) com expoente px + q.
fn exp_term(n: &Node) -> Option<(Q, Q, Q, Q)> {
    match n {
        Node::Pow { base, exp } => {
            let a = rational(base)?;
            let (p, q) = lin(exp)?;
            Some((Q::int(1), a, p, q))
        }
        Node::Group { e } => exp_term(e),
        Node::Neg { e } => exp_term(e).map(|(k, a, p, q)| (-k, a, p, q)),
        Node::Mul { items, .. } if items.len() == 2 => {
            let c = rational(&items[0])?;
            let (k, a, p, q) = exp_term(&items[1])?;
            Some((c.checked_mul(k)?, a, p, q))
        }
        Node::Frac { num, den } => {
            let d = rational(den)?;
            let (k, a, p, q) = exp_term(num)?;
            Some((qd(k, d).ok()?, a, p, q))
        }
        _ => None,
    }
}

/// `Σ kᵢ · a^(x + jᵢ) = b`.
fn exp_equation(l: &Node, b: Q, s: &mut Vec<Step>) -> Result<Q, String> {
    let ts: Vec<(Q, Q, Q, Q)> = match l {
        Node::Sum { items, ops } => items
            .iter()
            .enumerate()
            .map(|(i, it)| {
                let (k, a, p, q) = exp_term(it)?;
                Some((if i > 0 && ops[i - 1] != "+" { -k } else { k }, a, p, q))
            })
            .collect::<Option<_>>()
            .ok_or("equação estranha")?,
        n => vec![exp_term(n).ok_or("equação estranha")?],
    };
    if ts.len() == 1 && ts[0].0 == Q::int(1) {
        let (_, a, p, q) = ts[0];
        return same_base(a, p, q, b, s);
    }
    // Todas as parcelas com a mesma base e expoente x + j: põe aˣ em evidência.
    let a = ts[0].1;
    if ts.iter().any(|t| t.1 != a || t.2 != Q::int(1)) {
        return Err("parcelas de bases diferentes".into());
    }
    let ax = pow(num(a), x());
    let mut k = Q::ZERO;
    let mut parts = Vec::new();
    let mut ops = Vec::new();
    for (i, (c, _, _, q)) in ts.iter().enumerate() {
        let w = qm(*c, qpow(a, floor_int(*q)?)?)?;
        k = qa(k, w)?;
        let abs = if w.is_negative() { -w } else { w };
        let t = if abs == Q::int(1) {
            ax.clone()
        } else {
            Node::Mul {
                items: vec![num(abs), ax.clone()],
                dots: vec![true],
            }
        };
        if i == 0 {
            parts.push(if w.is_negative() { Node::minus(t) } else { t });
        } else {
            ops.push(if w.is_negative() { "−" } else { "+" }.to_string());
            parts.push(t);
        }
    }
    let written = Node::Sum { items: parts, ops };
    if written.text() != l.text() {
        s.push(step(
            format!("Escreva cada parcela como número vezes {}.", ax.text()),
            math(chain(vec![l.clone(), written])),
            Some(FACTOR_WHY),
        ));
    }
    let v = qd(b, k)?;
    let mut ls = Vec::new();
    if k != Q::int(1) {
        ls.push(eq(
            Node::Mul {
                items: vec![num(k), ax.clone()],
                dots: vec![true],
            },
            num(b),
        ));
    }
    ls.push(eq(ax.clone(), num(v)));
    s.push(step(
        if k == Q::int(1) {
            format!("Junte os {}: sobra um {}.", ax.text(), ax.text())
        } else {
            format!("Junte os {}: o total é {} vezes {}.", ax.text(), num(k).text(), ax.text())
        },
        lines(ls),
        None,
    ));
    same_base(a, Q::int(1), Q::ZERO, v, s)
}

fn floor_int(q: Q) -> Result<i64, String> {
    if q.den == 1 { Ok(q.num) } else { Err("expoente fracionário".into()) }
}

/// Uma potência de números (Diagnóstico): os passos do tópico 05.
fn power_value(item: &Item, s: &mut Vec<Step>) -> Result<Answer, String> {
    let (v, steps) = expo::solve(item)?;
    s.extend(steps.into_iter().filter(|st| !matches!(st.show, Some(Show::Answer { .. }))));
    Ok(Answer::Num(expo::number(&v).ok_or("potência que não é um número")?))
}

/// A função `a^x` do enunciado: a base.
fn exp_base(n: &Node) -> Option<Q> {
    match n {
        Node::Pow { base, exp } if **exp == x() => rational(base),
        Node::Eq { items } => exp_base(&items[0]),
        Node::Rel { items, .. } => exp_base(&items[0]),
        _ => None,
    }
}

pub fn solve_exp(item: &Item) -> Result<(Answer, Vec<Step>), String> {
    let (text, maths) = statement(item);
    let n = maths.first().cloned().ok_or("item sem conta")?;
    let mut s = Vec::new();
    let has = |w: &str| text.contains(w);
    let base = exp_base(&n);
    let ans = if has("domínio") {
        s.push(step(
            "Qualquer expoente real serve: 2ˣ existe para todo x.".into(),
            None,
            Some("Para x inteiro, 2ˣ é multiplicação repetida; para frações, raízes; e os outros reais completam a curva sem buracos."),
        ));
        Answer::Expr(Node::Var { v: 'ℝ' })
    } else if has("imagem") {
        s.push(step(
            "aˣ é sempre positivo e assume todos os valores positivos: chega perto de 0 sem tocá-lo e cresce sem limite."
                .into(),
            None,
            Some(EXP_POS_WHY),
        ));
        Answer::Expr(Node::Tuple {
            items: vec![Node::num(0), Node::Var { v: '∞' }],
        })
    } else if has("intercepto") {
        let p = Node::Tuple {
            items: vec![Node::num(0), Node::num(1)],
        };
        s.push(step(
            format!("O gráfico corta o eixo y em x = 0, e {} = 1.", pow(num(base.unwrap_or(Q::int(2))), Node::num(0)).text()),
            math(p.clone()),
            Some(ZERO_WHY),
        ));
        Answer::Expr(p)
    } else if has("assíntota") {
        let y0 = eq(Node::Var { v: 'y' }, Node::num(0));
        s.push(step(
            "Para x muito negativo, 2ˣ = 1/2⁻ˣ fica cada vez mais perto de 0, sem chegar: a reta y = 0.".into(),
            math(y0.clone()),
            Some(EXP_POS_WHY),
        ));
        Answer::Expr(y0)
    } else if has("cresce") {
        let a = base.ok_or("base estranha")?;
        let up = a.num > a.den as i64;
        s.push(step(
            if up {
                format!("A base {} é maior que 1: cada passo de x multiplica por {}, e o valor aumenta.", num(a).text(), num(a).text())
            } else {
                format!("A base {} está entre 0 e 1: cada passo de x multiplica por {}, e o valor diminui.", num(a).text(), num(a).text())
            },
            None,
            None,
        ));
        Answer::Word(if up { "cresce" } else { "decresce" }.into())
    } else if let Node::Rel { ops, .. } = &n {
        s.push(step(
            format!("{} é sempre positivo: nunca fica {}.", pow(num(base.unwrap_or(Q::int(2))), x()).text(), if ops[0] == "<" { "negativo" } else { "assim" }),
            None,
            Some(EXP_POS_WHY),
        ));
        Answer::Word("nunca".into())
    } else if let Node::Eq { items } = &n {
        let r = rational(&items[1]);
        match (exp_term(&items[0]), r) {
            (_, Some(b)) if b.num <= 0 => {
                s.push(step(
                    format!("{} é sempre positivo: nunca dá {}.", items[0].text(), num(b).text()),
                    None,
                    Some(EXP_POS_WHY),
                ));
                Answer::Word("sem solução".into())
            }
            (_, Some(b)) => Answer::Num(exp_equation(&items[0], b, &mut s)?),
            (Some(_), None) => {
                // `2^x = 2^y`: mesma base.
                let (Node::Pow { exp: e1, .. }, Node::Pow { exp: e2, .. }) = (items[0].inner(), items[1].inner()) else {
                    return Err("equação estranha".into());
                };
                let r = eq((**e1).clone(), (**e2).clone());
                s.push(step("Mesma base: os expoentes são iguais.".into(), math(r.clone()), Some(SAME_BASE_WHY)));
                Answer::Expr(r)
            }
            _ => return Err(format!("não sei resolver {}", n.text())),
        }
    } else {
        power_value(item, &mut s)?
    };
    finish(ans, s)
}

fn finish(ans: Answer, mut s: Vec<Step>) -> Result<(Answer, Vec<Step>), String> {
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

// ---------- Logaritmos ----------

/// `log_a b` com números: o expoente, pela base comum.
fn log_value(a: Q, b: Q, s: &mut Vec<Step>) -> Result<Q, String> {
    let l = log(num(a), num(b));
    let y = Node::Var { v: 'y' };
    s.push(step(
        format!("{} é o expoente y com {} = {}.", l.text(), pow(num(a), y.clone()).text(), num(b).text()),
        math(eq(pow(num(a), y.clone()), num(b))),
        Some(LOG_WHY),
    ));
    if b == Q::int(1) {
        s.push(step(format!("{} = 1: y = 0.", pow(num(a), Node::num(0)).text()), None, Some(ZERO_WHY)));
        return Ok(Q::ZERO);
    }
    let (c, m, n) = common(a, b).ok_or("sem base comum")?;
    let cn = Node::num(c);
    let v = qd(Q::int(n), Q::int(m))?;
    let my = if m == 1 {
        y.clone()
    } else {
        Node::Mul {
            items: vec![num(Q::int(m)), y.clone()],
            dots: vec![false],
        }
    };
    let mut ls = vec![eq(pow(cn.clone(), my.clone()), pow(cn.clone(), num(Q::int(n))))];
    ls.push(eq(my, num(Q::int(n))));
    if m != 1 {
        ls.push(eq(y, num(v)));
    }
    s.push(step(
        format!("Escreva os dois lados como potência de {c} e iguale os expoentes."),
        lines(ls),
        Some(SAME_BASE_WHY),
    ));
    Ok(v)
}

/// `log_a b` de um nó com números.
fn num_log(n: &Node) -> Option<(Q, Q)> {
    match n {
        Node::Log { base, arg } => Some((rational(base)?, rational(arg)?)),
        _ => None,
    }
}

/// `c · log_a b`, com c inteiro.
fn scaled_log(n: &Node) -> Option<(Q, Node, Node)> {
    match n {
        Node::Log { base, arg } => Some((Q::int(1), (**base).clone(), (**arg).clone())),
        Node::Mul { items, .. } if items.len() == 2 => {
            let c = rational(&items[0])?;
            let (k, b, a) = scaled_log(&items[1])?;
            Some((c.checked_mul(k)?, b, a))
        }
        _ => None,
    }
}

/// Parcelas `±c · log_a(E)` e números de um lado de uma equação.
/// Uma parcela: coeficiente e, se for logaritmo, (base, logaritmando).
type Part = (Q, Option<(Node, Node)>);

fn sides(n: &Node) -> Option<Vec<Part>> {
    let one = |it: &Node| -> Option<Part> {
        if let Some(q) = rational(it) {
            return Some((q, None));
        }
        let (c, b, a) = scaled_log(it)?;
        Some((c, Some((b, a))))
    };
    match n {
        Node::Sum { items, ops } => items
            .iter()
            .enumerate()
            .map(|(i, it)| {
                let (c, l) = one(it)?;
                Some((if i > 0 && ops[i - 1] != "+" { -c } else { c }, l))
            })
            .collect(),
        n => Some(vec![one(n)?]),
    }
}

/// O logaritmando como conta em x, sem os parênteses.
fn inside(a: &Node) -> Node {
    a.inner().clone()
}

/// `log_a(E) = c` (E em x): `E = a^c`.
fn log_equation(l: &Node, r: &Node, given: &[Node], s: &mut Vec<Step>) -> Result<Q, String> {
    let (ls, rs) = (sides(l).ok_or("equação estranha")?, sides(r).ok_or("equação estranha")?);
    // Dois logaritmos de mesma base, um de cada lado: os logaritmandos são iguais.
    if let ([(c1, Some((b1, a1)))], [(c2, Some((b2, a2)))]) = (ls.as_slice(), rs.as_slice())
        && c1 == c2 && b1 == b2 {
            let (u, v) = (inside(a1), inside(a2));
            s.push(step(
                "Mesma base dos dois lados: os logaritmandos são iguais.".into(),
                math(eq(u.clone(), v.clone())),
                Some(LOG_ONE_WHY),
            ));
            let (p1, q1) = lin(&u).ok_or("logaritmando estranho")?;
            let (p2, q2) = lin(&v).ok_or("logaritmando estranho")?;
            // x de um lado, números do outro.
            let x0 = solve_lin(qs(p1, p2)?, Q::ZERO, qs(q2, q1)?, s)?;
            check(&[u, v], x0, s)?;
            return Ok(x0);
        }
    // Um logaritmo com x; o resto são números ou logaritmos de números.
    let mut k = Q::ZERO;
    let mut unknown: Option<(Q, Node, Node)> = None;
    let mut evals = Vec::new();
    for (sg, side) in [(Q::int(1), &ls), (Q::int(-1), &rs)] {
        for (c, lg) in side {
            match lg {
                None => k = qa(k, qm(-sg, *c)?)?,
                Some((b, a)) if !a.has_var('x') => {
                    let (bq, aq) = (rational(b).ok_or("base estranha")?, rational(a).ok_or("logaritmando estranho")?);
                    let mut sub = Vec::new();
                    let v = log_value(bq, aq, &mut sub)?;
                    evals.push(eq(log(b.clone(), a.clone()), num(v)));
                    k = qa(k, qm(-sg, qm(*c, v)?)?)?;
                }
                Some((b, a)) => {
                    if unknown.is_some() {
                        return Err("dois logaritmos com x".into());
                    }
                    unknown = Some((qm(sg, *c)?, b.clone(), a.clone()));
                }
            }
        }
    }
    let (c, b, a) = unknown.ok_or("sem x")?;
    if !evals.is_empty() {
        s.push(step("Calcule o logaritmo que só tem números.".into(), lines(evals), Some(LOG_WHY)));
    }
    let t = qd(k, c)?;
    let lg = log(b.clone(), a.clone());
    if !(ls.len() == 1 && rs.len() == 1 && c == Q::int(1)) {
        s.push(step("Isole o logaritmo.".into(), math(eq(lg.clone(), num(t))), None));
    }
    let bq = rational(&b).ok_or("base estranha")?;
    let e = inside(&a);
    let val = if t.den == 1 { qpow(bq, t.num)? } else { return Err("expoente fracionário".into()) };
    s.push(step(
        format!("Pela definição: {} = {}.", lg.text(), num(t).text()),
        math(eq(e.clone(), chain(vec![pow(num(bq), num(t)), num(val)]))),
        Some(LOG_WHY),
    ));
    let x0 = match lin(&e) {
        Some((p, q)) if p == Q::int(1) && q == Q::ZERO => val,
        Some((p, q)) => solve_lin(p, q, val, s)?,
        None => {
            // `x² = 64` com x > 0.
            let Node::Pow { exp, .. } = &e else { return Err("logaritmando estranho".into()) };
            let Node::Num { v: 2 } = **exp else { return Err("logaritmando estranho".into()) };
            let r = Q::int(i64::try_from(super::mono::iroot(u64::try_from(val.num).map_err(|_| big())?, 2).ok_or("raiz não exata")?).map_err(|_| big())?);
            let pos = given.iter().any(|g| matches!(g, Node::Gt { .. }));
            s.push(step(
                format!(
                    "x = {} ou x = −{}; {}",
                    num(r).text(),
                    num(r).text(),
                    if pos { "como x > 0, fica o positivo." } else { "os dois servem." }
                ),
                math(eq(x(), num(r))),
                None,
            ));
            r
        }
    };
    check(&[e], x0, s)?;
    Ok(x0)
}

/// Confere que os logaritmandos ficam positivos.
fn check(es: &[Node], x0: Q, s: &mut Vec<Step>) -> Result<(), String> {
    let mut ls = Vec::new();
    for e in es {
        if !e.has_var('x') || *e == x() {
            continue;
        }
        let p = Poly::of(e)?;
        let mut v = Q::ZERO;
        for (c, m) in p.terms() {
            let k = m.first().map_or(0, |t| t.1);
            v = qa(v, qm(c, qpow(x0, i64::from(k))?)?)?;
        }
        if v.num <= 0 {
            return Err("logaritmando não positivo".into());
        }
        ls.push(eq(e.clone(), num(v)));
    }
    if !ls.is_empty() {
        s.push(step("Confira: os logaritmandos ficam positivos.".into(), lines(ls), Some(LOG_WHY)));
    }
    Ok(())
}

/// As propriedades: desmontar `log(xy)`, `log(x/y)`, `log(x³)` ou juntar `log x ± log y`.
fn rules(n: &Node, s: &mut Vec<Step>) -> Option<Node> {
    let r = match n {
        Node::Log { base, arg } => match arg.inner() {
            Node::Mul { items, .. } if items.len() == 2 => Node::Sum {
                items: items.iter().map(|i| log((**base).clone(), i.clone())).collect(),
                ops: vec!["+".into()],
            },
            Node::Frac { num: a, den: b } => Node::Sum {
                items: vec![log((**base).clone(), (**a).clone()), log((**base).clone(), (**b).clone())],
                ops: vec!["−".into()],
            },
            Node::Pow { base: v, exp } => Node::Mul {
                items: vec![(**exp).clone(), log((**base).clone(), (**v).clone())],
                dots: vec![false],
            },
            _ => return None,
        },
        Node::Sum { items, ops } if items.len() == 2 => {
            let (Node::Log { base: b1, arg: a1 }, Node::Log { base: b2, arg: a2 }) = (&items[0], &items[1]) else {
                return None;
            };
            if b1 != b2 {
                return None;
            }
            let inner = if ops[0] == "+" {
                Node::Mul {
                    items: vec![inside(a1), inside(a2)],
                    dots: vec![false],
                }
            } else {
                Node::Frac {
                    num: Box::new(inside(a1)),
                    den: Box::new(inside(a2)),
                }
            };
            log((**b1).clone(), group(inner))
        }
        _ => return None,
    };
    s.push(step(
        "Propriedades: produto vira soma, quociente vira diferença, potência vira multiplicação.".into(),
        math(chain(vec![n.clone(), r.clone()])),
        Some(LOG_RULES_WHY),
    ));
    Some(r)
}

pub fn solve_log(item: &Item) -> Result<(Answer, Vec<Step>), String> {
    let (text, maths) = statement(item);
    let n = maths.first().cloned().ok_or("item sem conta")?;
    let mut s = Vec::new();
    let has = |w: &str| text.contains(w);
    let ans = if has("domínio") {
        let r = Node::Gt {
            a: Box::new(x()),
            b: Box::new(Node::num(0)),
        };
        s.push(step(
            "log₂ x é o expoente y com 2ʸ = x, e 2ʸ é sempre positivo: só existe para x positivo.".into(),
            math(r.clone()),
            Some(EXP_POS_WHY),
        ));
        Answer::Expr(r)
    } else if has("forma logarítmica") {
        let Node::Eq { items } = &n else { return Err("enunciado estranho".into()) };
        let Node::Pow { base, exp } = &items[0] else { return Err("enunciado estranho".into()) };
        let r = eq(log((**base).clone(), items[1].clone()), (**exp).clone());
        s.push(step("O expoente é o logaritmo: aˣ = b quer dizer log_a b = x.".into(), math(r.clone()), Some(LOG_WHY)));
        Answer::Expr(r)
    } else if has("forma exponencial") {
        let Node::Eq { items } = &n else { return Err("enunciado estranho".into()) };
        let Node::Log { base, arg } = &items[0] else { return Err("enunciado estranho".into()) };
        let r = eq(pow((**base).clone(), items[1].clone()), (**arg).clone());
        s.push(step("log_a b = x quer dizer aˣ = b.".into(), math(r.clone()), Some(LOG_WHY)));
        Answer::Expr(r)
    } else if has("?") {
        let Node::Log { base, arg } = &n else { return Err("pergunta estranha".into()) };
        let b = rational(base).ok_or("base estranha")?;
        let a = rational(arg).ok_or("logaritmando estranho")?;
        let say = if b == Q::int(1) {
            format!("A base 1 não serve: 1ʸ = 1 para todo y, nunca dá {}.", num(a).text())
        } else {
            format!(
                "Seria o expoente y com {} = {}, mas {} é sempre positivo.",
                pow(num(b), Node::Var { v: 'y' }).text(),
                num(a).text(),
                pow(num(b), Node::Var { v: 'y' }).text()
            )
        };
        s.push(step(say, None, Some(EXP_POS_WHY)));
        Answer::Word("não existe".into())
    } else if let Node::Eq { items } = &n {
        Answer::Num(log_equation(&items[0], &items[1], &maths[1..], &mut s)?)
    } else if let Some((b, a)) = num_log(&n) {
        Answer::Num(log_value(b, a, &mut s)?)
    } else if let Some(r) = (n.has_var('x') || n.has_var('y')).then(|| rules(&n, &mut s)).flatten() {
        Answer::Expr(r)
    } else if let Some((c, b, a)) = scaled_log(&n).filter(|t| t.0 != Q::int(1)) {
        // `2log₂ 3 = log₂(3²) = log₂ 9`.
        let aq = rational(&a).ok_or("logaritmando estranho")?;
        let k = floor_int(c)?;
        let r = log(b.clone(), num(qpow(aq, k)?));
        s.push(step(
            "O número da frente vira expoente do logaritmando.".into(),
            math(chain(vec![n.clone(), log(b, pow(num(aq), num(c))), r.clone()])),
            Some(LOG_RULES_WHY),
        ));
        Answer::Expr(r)
    } else if let Some(ts) = sides(&n) {
        // Soma de logaritmos de números: calcula cada um.
        let mut total = Q::ZERO;
        let mut ls = Vec::new();
        for (c, lg) in ts {
            let (b, a) = lg.ok_or("conta estranha")?;
            let v = log_value(rational(&b).ok_or("base estranha")?, rational(&a).ok_or("logaritmando estranho")?, &mut Vec::new())?;
            ls.push(eq(log(b, a), num(v)));
            total = qa(total, qm(c, v)?)?;
        }
        s.push(step("Calcule cada logaritmo: o expoente que leva a base ao número.".into(), lines(ls), Some(LOG_WHY)));
        s.push(step("Faça a conta.".into(), math(num(total)), None));
        Answer::Num(total)
    } else {
        return Err(format!("não sei resolver {}", n.text()));
    };
    finish(ans, s)
}
