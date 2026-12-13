//! Identidades trigonométricas (tópico 08): soma e diferença, arco duplo e produto–soma, passo a passo.
//! As contas com letras viram polinômios em `sen a`, `cos a`, …; os valores da tabela vêm de `trig`.

use super::expand::chain;
use super::node::Node;
use super::poly::{Mono, Poly};
use super::radical::R;
use super::trig::{
    self, ang, args, eq, ev, fnode, fpow, group, lines, math, put, statement, step, Answer, At, F, PYTH_WHY,
    TABLE_WHY,
};
use super::typst::Item;
use super::Step;
use crate::engine::q::Q;

const SUM_WHY: &str = "Girar o ponto (cos a, sen a) do círculo por mais um ângulo b leva ao ponto de a + b. As contas \
                       desse giro dão sen(a + b) = sen a cos b + cos a sen b e cos(a + b) = cos a cos b − sen a sen b. \
                       Trocando b por −b, com cos(−b) = cos b e sen(−b) = −sen b, saem as fórmulas da diferença.";
const DOUBLE_WHY: &str = "2x é x + x: na fórmula da soma, com a = b = x, sen(2x) = sen x cos x + cos x sen x = \
                          2 sen x cos x e cos(2x) = cos x cos x − sen x sen x = cos²x − sen²x.";
const DIFF_SQ_WHY: &str = "(p + q)(p − q) = p² − pq + qp − q² = p² − q²: os termos do meio se cancelam.";
const TEST_WHY: &str = "Uma igualdade com letras só é identidade se valer para todos os valores. Basta um caso em que os \
                        dois lados dão diferente para ela não valer em geral.";

// ---------- Polinômios em sen e cos ----------

fn sin_of(v: char) -> char {
    v.to_ascii_uppercase()
}

fn cos_of(v: char) -> char {
    match v {
        'a' => 'α',
        'b' => 'β',
        'x' => 'ξ',
        _ => 'ψ',
    }
}

/// De volta: a letra e a função.
fn unletter(c: char) -> (char, F) {
    match c {
        'α' => ('a', F::Cos),
        'β' => ('b', F::Cos),
        'ξ' => ('x', F::Cos),
        'ψ' => ('y', F::Cos),
        c => (c.to_ascii_lowercase(), F::Sen),
    }
}

fn letter(c: char) -> Node {
    Node::Var { v: c }
}

fn one(c: char) -> Poly {
    Poly::from_terms(&[(Q::int(1), vec![(c, 1)])]).unwrap_or_default()
}

/// Uma conta com `sen v`, `cos v` (v uma letra), números e as operações; `None` se tiver outra coisa.
fn sym(n: &Node) -> Option<Poly> {
    match n {
        Node::Num { v } => Some(Poly::constant(Q::int(i64::try_from(*v).ok()?))),
        Node::Fun { name, arg } => {
            let Node::Var { v } = arg.inner() else { return None };
            if !"abxy".contains(*v) {
                return None;
            }
            match F::of(name)? {
                F::Sen => Some(one(sin_of(*v))),
                F::Cos => Some(one(cos_of(*v))),
                F::Tan => None,
            }
        }
        Node::Group { e } => sym(e),
        Node::Neg { e } => Some(sym(e)?.neg()),
        Node::Pow { base, exp } => {
            let Node::Num { v } = exp.inner() else { return None };
            sym(base)?.pow(*v).ok()
        }
        Node::Mul { items, .. } => items.iter().try_fold(Poly::constant(Q::int(1)), |p, i| p.mul(&sym(i)?).ok()),
        Node::Sum { items, ops } => {
            let mut p = sym(&items[0])?;
            for (op, i) in ops.iter().zip(&items[1..]) {
                let t = sym(i)?;
                p = p.add(&if op == "+" { t } else { t.neg() }).ok()?;
            }
            Some(p)
        }
        _ => None,
    }
}

/// `sen²a cos b`: os fatores em ordem de letra, seno antes do cosseno.
fn factors(m: &Mono) -> Vec<Node> {
    let mut fs: Vec<(char, F, u32)> = m
        .iter()
        .map(|(c, e)| {
            let (v, f) = unletter(*c);
            (v, f, *e)
        })
        .collect();
    fs.sort_by_key(|(v, f, _)| (*v, *f == F::Cos));
    fs.into_iter().map(|(v, f, e)| fpow(f, letter(v), u64::from(e))).collect()
}

fn mono_node(q: Q, m: &Mono) -> Node {
    let mut items = Vec::new();
    let a = if q.is_negative() { -q } else { q };
    if a != Q::int(1) || m.is_empty() {
        items.push(super::mono::q_node(a));
    }
    items.extend(factors(m));
    if items.len() == 1 {
        items.remove(0)
    } else {
        let dots = vec![false; items.len() - 1];
        Node::Mul { items, dots }
    }
}

/// O polinômio escrito: positivos primeiro.
fn unsym(p: &Poly) -> Node {
    let mut ts = p.terms();
    ts.sort_by_key(|t| t.0.is_negative());
    if ts.is_empty() {
        return Node::num(0);
    }
    let mut items = Vec::new();
    let mut ops = Vec::new();
    for (i, (q, m)) in ts.iter().enumerate() {
        let t = mono_node(*q, m);
        if i == 0 {
            items.push(if q.is_negative() { Node::minus(t) } else { t });
        } else {
            ops.push(if q.is_negative() { "−" } else { "+" }.to_string());
            items.push(t);
        }
    }
    if items.len() == 1 {
        items.remove(0)
    } else {
        Node::Sum { items, ops }
    }
}

// ---------- Fórmulas ----------

fn times(a: Node, b: Node) -> Node {
    Node::Mul {
        items: vec![a, b],
        dots: vec![false],
    }
}

fn two(a: Node, op: &str, b: Node) -> Node {
    Node::Sum {
        items: vec![a, b],
        ops: vec![op.to_string()],
    }
}

/// `f(u ± w)` aberto pela fórmula.
fn formula(f: F, u: &Node, plus: bool, w: &Node) -> Result<Node, String> {
    let (su, cu, sw, cw) = (
        fnode(F::Sen, u.clone()),
        fnode(F::Cos, u.clone()),
        fnode(F::Sen, w.clone()),
        fnode(F::Cos, w.clone()),
    );
    Ok(match (f, plus) {
        (F::Sen, true) => two(times(su, cw), "+", times(cu, sw)),
        (F::Sen, false) => two(times(su, cw), "−", times(cu, sw)),
        (F::Cos, true) => two(times(cu, cw), "−", times(su, sw)),
        (F::Cos, false) => two(times(cu, cw), "+", times(su, sw)),
        (F::Tan, _) => return Err("tangente da soma".into()),
    })
}

/// O argumento como `u ± w`.
fn split(arg: &Node) -> Option<(Node, bool, Node)> {
    match arg.inner() {
        Node::Sum { items, ops } if items.len() == 2 => Some((items[0].clone(), ops[0] == "+", items[1].clone())),
        _ => None,
    }
}

/// Um ângulo fora da tabela como soma ou diferença de dois dela: π/12 = π/4 − π/6.
fn table_split(q: Q) -> Option<(Q, bool, Q)> {
    let t = [Q::new(1, 4), Q::new(1, 3), Q::new(1, 6)];
    for p in t {
        for r in t {
            if p.checked_add(r) == Some(q) {
                return Some((p, true, r));
            }
            if p.checked_sub(r) == Some(q) {
                return Some((p, false, r));
            }
        }
    }
    None
}

fn is_number(n: &Node) -> bool {
    !"abxy".chars().any(|c| n.has_var(c))
}

/// Termos `número · função`: o número calculado na frente.
fn collect(n: &Node) -> Result<Node, String> {
    let Node::Sum { items, ops } = n else {
        return Err("conta estranha".into());
    };
    let mut out: Vec<(R, Node)> = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let Node::Mul { items: fs, .. } = it else {
            return Err("conta estranha".into());
        };
        let mut c = R::int(1);
        let mut rest = Vec::new();
        for f in fs {
            if is_number(f) {
                c = c.mul(&ev(f, &[])?.ok_or("valor que não existe")?)?;
            } else {
                rest.push(f.clone());
            }
        }
        if i > 0 && ops[i - 1] != "+" {
            c = c.neg();
        }
        if !c.is_zero() {
            let f = if rest.len() == 1 {
                rest.remove(0)
            } else {
                Node::Mul {
                    dots: vec![false; rest.len() - 1],
                    items: rest,
                }
            };
            out.push((c, f));
        }
    }
    let mut items = Vec::new();
    let mut ops = Vec::new();
    for (i, (c, f)) in out.into_iter().enumerate() {
        let neg = c.sign() == Some(std::cmp::Ordering::Less);
        let a = if neg { c.neg() } else { c };
        let t = if a == R::int(1) { f } else { times(a.node(), f) };
        if i == 0 {
            items.push(if neg { Node::minus(t) } else { t });
        } else {
            ops.push(if neg { "−" } else { "+" }.to_string());
            items.push(t);
        }
    }
    Ok(match items.len() {
        0 => Node::num(0),
        1 => items.remove(0),
        _ => Node::Sum { items, ops },
    })
}

/// Abre `f(u ± w)`: fórmula, e os valores da tabela quando há números.
fn open_sum(f: F, n: &Node, u: &Node, plus: bool, w: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let form = formula(f, u, plus, w)?;
    s.push(step(
        format!("Fórmula {} {}.", if plus { "da soma" } else { "da diferença" }, if f == F::Sen { "no seno" } else { "no cosseno" }),
        math(chain(vec![n.clone(), form.clone()])),
        Some(SUM_WHY),
    ));
    if is_number(u) && is_number(w) {
        return trig::numeric(&form, s);
    }
    if is_number(u) || is_number(w) {
        let mut fs = Vec::new();
        for a in [u, w] {
            if let Some(q) = trig::angle(a) {
                for g in [F::Sen, F::Cos] {
                    fs.push(eq(fnode(g, ang(q)), ev(&fnode(g, ang(q)), &[])?.ok_or("valor que não existe")?.node()));
                }
            }
        }
        s.push(step("Os valores da tabela.".into(), lines(fs), Some(TABLE_WHY)));
        let sub = put(&form, At::Free)?.ok_or("conta que não existe")?;
        let r = collect(&form)?;
        s.push(step("Troque os valores.".into(), math(chain(vec![sub, r.clone()])), None));
        return Ok(Answer::Expr(r));
    }
    Ok(Answer::Expr(form))
}

/// `sen(2x)` e `cos(2x)`.
fn double(f: F, v: char, n: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let x = letter(v);
    let form = formula(f, &x, true, &x)?;
    let r = match f {
        F::Sen => Node::Mul {
            items: vec![Node::num(2), fnode(F::Sen, x.clone()), fnode(F::Cos, x.clone())],
            dots: vec![false, false],
        },
        _ => two(fpow(F::Cos, x.clone(), 2), "−", fpow(F::Sen, x.clone(), 2)),
    };
    s.push(step(
        format!("2{v} = {v} + {v}: use a fórmula da soma com os dois ângulos iguais."),
        math(chain(vec![n.clone(), form, r.clone()])),
        Some(DOUBLE_WHY),
    ));
    Ok(Answer::Expr(r))
}

/// `sen(2x)`, com parênteses como no gabarito.
fn sen2(v: char) -> Node {
    fnode(F::Sen, group(times(Node::num(2), letter(v))))
}

fn cos2(v: char) -> Node {
    fnode(F::Cos, group(times(Node::num(2), letter(v))))
}

fn frac(a: Node, b: Node) -> Node {
    Node::Frac {
        num: Box::new(a),
        den: Box::new(b),
    }
}

/// As contas em sen x e cos x que viram arco duplo ou 1.
fn known(n: &Node, s: &mut Vec<Step>) -> Result<Option<Answer>, String> {
    let Some(p) = sym(n) else { return Ok(None) };
    let v = match n.has_var('x') {
        true => 'x',
        false => return Ok(None),
    };
    let (sx, cx) = (sin_of(v), cos_of(v));
    let poly = |ts: &[(i64, &[(char, u32)])]| {
        Poly::from_terms(&ts.iter().map(|(c, m)| (Q::int(*c), m.to_vec())).collect::<Vec<_>>()).unwrap_or_default()
    };
    let x = letter(v);
    let s_x = fnode(F::Sen, x.clone());
    let c_x = fnode(F::Cos, x.clone());
    let s2 = fpow(F::Sen, x.clone(), 2);
    let c2 = fpow(F::Cos, x.clone(), 2);
    let diff = two(c2.clone(), "−", s2.clone());
    let sc = Node::Mul {
        items: vec![s_x.clone(), c_x.clone()],
        dots: vec![false],
    };
    let two_sc = Node::Mul {
        items: vec![Node::num(2), s_x.clone(), c_x.clone()],
        dots: vec![false, false],
    };
    let r = if p == poly(&[(1, &[(sx, 2)]), (1, &[(cx, 2)])]) {
        s.push(step("sen²x + cos²x = 1.".into(), math(chain(vec![n.clone(), Node::num(1)])), Some(PYTH_WHY)));
        Node::num(1)
    } else if p == poly(&[(1, &[(cx, 2)]), (-1, &[(sx, 2)])]) {
        s.push(step(
            "É o cosseno do arco duplo.".into(),
            math(chain(vec![n.clone(), cos2(v)])),
            Some(DOUBLE_WHY),
        ));
        cos2(v)
    } else if p == poly(&[(-1, &[(cx, 2)]), (1, &[(sx, 2)])]) {
        let r = Node::minus(cos2(v));
        s.push(step(
            "Ponha o sinal de menos em evidência: sobra o cosseno do arco duplo.".into(),
            math(chain(vec![n.clone(), Node::minus(group(diff)), r.clone()])),
            Some(DOUBLE_WHY),
        ));
        r
    } else if p == poly(&[(2, &[(cx, 2)]), (-1, &[])]) {
        s.push(step(
            "Escreva 1 = sen²x + cos²x.".into(),
            math(chain(vec![
                n.clone(),
                two(times(Node::num(2), c2.clone()), "−", group(two(s2.clone(), "+", c2.clone()))),
                diff.clone(),
            ])),
            Some(PYTH_WHY),
        ));
        s.push(step("É o cosseno do arco duplo.".into(), math(chain(vec![diff, cos2(v)])), Some(DOUBLE_WHY)));
        cos2(v)
    } else if p == poly(&[(2, &[(sx, 1), (cx, 1)])]) {
        s.push(step("É o seno do arco duplo.".into(), math(chain(vec![n.clone(), sen2(v)])), Some(DOUBLE_WHY)));
        sen2(v)
    } else if p == poly(&[(1, &[(sx, 1), (cx, 1)])]) {
        let r = frac(sen2(v), Node::num(2));
        s.push(step(
            "Falta o 2 do arco duplo: multiplique e divida por 2.".into(),
            math(chain(vec![n.clone(), frac(two_sc, Node::num(2)), r.clone()])),
            Some(DOUBLE_WHY),
        ));
        r
    } else if p == poly(&[(1, &[(sx, 2), (cx, 2)])]) {
        let half = frac(sen2(v), Node::num(2));
        let r = frac(
            Node::Pow {
                base: Box::new(sen2(v)),
                exp: Box::new(Node::num(2)),
            },
            Node::num(4),
        );
        s.push(step(
            "É o quadrado de sen x cos x.".into(),
            math(chain(vec![
                n.clone(),
                Node::Pow {
                    base: Box::new(group(sc)),
                    exp: Box::new(Node::num(2)),
                },
            ])),
            None,
        ));
        s.push(step(
            "sen x cos x é metade de sen(2x).".into(),
            math(chain(vec![
                Node::Pow {
                    base: Box::new(group(half)),
                    exp: Box::new(Node::num(2)),
                },
                r.clone(),
            ])),
            Some(DOUBLE_WHY),
        ));
        r
    } else {
        return Ok(None);
    };
    Ok(Some(Answer::Expr(r)))
}

/// `f(u + w) ± f(u − w)`: abre os dois e junta.
fn pair(n: &Node, s: &mut Vec<Step>) -> Result<Option<Answer>, String> {
    let Node::Sum { items, ops } = n else { return Ok(None) };
    if items.len() != 2 {
        return Ok(None);
    }
    let mut opened = Vec::new();
    for it in items {
        let Node::Fun { name, arg } = it else { return Ok(None) };
        let (Some(f), Some((u, plus, w))) = (F::of(name), split(arg)) else {
            return Ok(None);
        };
        opened.push(formula(f, &u, plus, &w)?);
    }
    s.push(step(
        "Abra cada parcela pela fórmula da soma ou da diferença.".into(),
        lines(items.iter().zip(&opened).map(|(i, o)| eq(i.clone(), o.clone())).collect()),
        Some(SUM_WHY),
    ));
    let total = Node::Sum {
        items: opened.iter().map(|o| group(o.clone())).collect(),
        ops: ops.clone(),
    };
    let p = sym(&total).ok_or("conta estranha")?;
    let r = unsym(&p);
    s.push(step(
        "Some: os termos com sinais opostos se cancelam.".into(),
        math(chain(vec![total, r.clone()])),
        None,
    ));
    Ok(Some(Answer::Expr(r)))
}

/// Troca `cos²v` por `1 − sen²v` em todos os termos.
fn no_cos2(p: &Poly, v: char) -> Result<Poly, String> {
    let (sv, cv) = (sin_of(v), cos_of(v));
    let mut out = Poly::default();
    for (q, m) in p.terms() {
        let e = m.iter().find(|t| t.0 == cv).map_or(0, |t| t.1);
        let rest: Mono = m.iter().filter(|t| t.0 != cv).cloned().collect();
        let mut t = Poly::from_terms(&[(q, rest)])?;
        let base = Poly::from_terms(&[(Q::int(1), vec![]), (Q::int(-1), vec![(sv, 2)])])?;
        for _ in 0..e / 2 {
            t = t.mul(&base)?;
        }
        if e % 2 == 1 {
            t = t.mul(&one(cv))?;
        }
        out = out.add(&t)?;
    }
    Ok(out)
}

/// `m·sen²v + m·cos²v` vira `m`: devolve o novo polinômio e o `m`.
fn pyth(p: &Poly, v: char) -> Result<Option<(Poly, Mono)>, String> {
    let (sv, cv) = (sin_of(v), cos_of(v));
    let ts = p.terms();
    for (q, m) in &ts {
        if m.contains(&(sv, 2)) {
            let rest: Mono = m.iter().filter(|t| t.0 != sv).cloned().collect();
            let mut twin = rest.clone();
            twin.push((cv, 2));
            twin.sort();
            if ts.iter().any(|(q2, m2)| q2 == q && *m2 == twin) {
                let drop = Poly::from_terms(&[(-*q, m.clone()), (-*q, twin)])?;
                let back = Poly::from_terms(&[(*q, rest.clone())])?;
                return Ok(Some((p.add(&drop)?.add(&back)?, rest)));
            }
        }
    }
    Ok(None)
}

/// `f(a + b) · f(a − b)`: soma vezes diferença, depois Pitágoras.
fn product(n: &Node, s: &mut Vec<Step>) -> Result<Option<Answer>, String> {
    let Node::Mul { items, .. } = n else { return Ok(None) };
    if items.len() != 2 {
        return Ok(None);
    }
    let mut opened = Vec::new();
    let mut vs = Vec::new();
    for it in items {
        let Node::Fun { name, arg } = it else { return Ok(None) };
        let (Some(f), Some((u, plus, w))) = (F::of(name), split(arg)) else {
            return Ok(None);
        };
        if let (Node::Var { v: a }, Node::Var { v: b }) = (u.inner(), w.inner()) {
            vs = vec![*a, *b];
        }
        opened.push(group(formula(f, &u, plus, &w)?));
    }
    if vs.len() != 2 {
        return Ok(None);
    }
    let prod = Node::Mul {
        items: opened,
        dots: vec![false],
    };
    s.push(step("Abra os dois fatores pelas fórmulas.".into(), math(chain(vec![n.clone(), prod.clone()])), Some(SUM_WHY)));
    let p = sym(&prod).ok_or("conta estranha")?;
    s.push(step(
        "É a soma vezes a diferença dos mesmos termos: quadrado do primeiro menos quadrado do segundo.".into(),
        math(chain(vec![prod, unsym(&p)])),
        Some(DIFF_SQ_WHY),
    ));
    let b = vs[1];
    let p2 = no_cos2(&p, b)?;
    let c2b = fpow(F::Cos, letter(b), 2);
    let one_minus = group(two(Node::num(1), "−", fpow(F::Sen, letter(b), 2)));
    s.push(step(
        format!("Troque {} por {} e distribua.", c2b.text(), one_minus.text()),
        math(chain(vec![unsym(&p), unsym(&p2)])),
        Some(PYTH_WHY),
    ));
    let a = vs[0];
    let Some((p3, m)) = pyth(&p2, a)? else {
        return Ok(Some(Answer::Expr(unsym(&p2))));
    };
    let mm = mono_node(Q::int(1), &m);
    let r = unsym(&p3);
    s.push(step(
        format!(
            "Ponha {} em evidência nos dois últimos termos: sobra sen²{a} + cos²{a} = 1.",
            mm.text()
        ),
        math(chain(vec![unsym(&p2), r.clone()])),
        Some(PYTH_WHY),
    ));
    Ok(Some(Answer::Expr(r)))
}

/// `sen(x + y) = sen x + sen y?`: procura um caso que dá diferente.
fn test(n: &Node, s: &mut Vec<Step>) -> Result<Answer, String> {
    let Node::Eq { items } = n else {
        return Err("pergunta estranha".into());
    };
    let tries = [Q::new(1, 2), Q::ZERO, Q::new(1, 6), Q::new(1, 3), Q::new(1, 4)];
    for t in tries {
        let env = [('x', t), ('y', t), ('a', t), ('b', t)];
        let (Some(l), Some(r)) = (ev(&items[0], &env)?, ev(&items[1], &env)?) else {
            continue;
        };
        if l != r {
            let sub = |n: &Node| subst(n, &ang(t));
            s.push(step(
                format!("Teste com x = y = {}.", ang(t).text()),
                lines(vec![
                    chain(vec![sub(&items[0]), l.node()]),
                    chain(vec![sub(&items[1]), r.node()]),
                ]),
                Some(TEST_WHY),
            ));
            s.push(step(
                format!("{} ≠ {}: a igualdade não vale sempre.", l.node().text(), r.node().text()),
                None,
                None,
            ));
            return Ok(Answer::Word("não em geral".into()));
        }
    }
    Err("não achei um contraexemplo".into())
}

/// Troca x e y pelo ângulo.
fn subst(n: &Node, a: &Node) -> Node {
    match n {
        Node::Var { v: 'x' | 'y' } => a.clone(),
        Node::Fun { name, arg } => {
            let inner = subst(arg, a);
            let inner = match inner {
                Node::Group { e } => *e,
                e => e,
            };
            fnode(F::of(name).unwrap_or(F::Sen), inner)
        }
        Node::Group { e } => group(subst(e, a)),
        Node::Sum { items, ops } => Node::Sum {
            items: items.iter().map(|i| subst(i, a)).collect(),
            ops: ops.clone(),
        },
        Node::Mul { items, dots } => Node::Mul {
            items: items.iter().map(|i| subst(i, a)).collect(),
            dots: dots.clone(),
        },
        n => n.clone(),
    }
}

pub fn solve(item: &Item) -> Result<(Answer, Vec<Step>), String> {
    let (text, maths) = statement(item);
    if text.contains("resolva") {
        return trig::solve(item);
    }
    let n = maths.first().cloned().ok_or("item sem conta")?;
    let mut s = Vec::new();
    let ans = if text.contains('?') {
        test(&n, &mut s)?
    } else if let Some(a) = known(&n, &mut s)? {
        a
    } else if let Some(a) = pair(&n, &mut s)? {
        a
    } else if let Some(a) = product(&n, &mut s)? {
        a
    } else if let Node::Fun { name, arg } = &n {
        let f = F::of(name).ok_or("função estranha")?;
        let l = args(arg).ok_or("ângulo estranho")?;
        if let Some((u, plus, w)) = split(arg) {
            open_sum(f, &n, &u, plus, &w, &mut s)?
        } else if l.len() == 1 && l.values().all(|c| *c == Q::int(2)) && !l.contains_key(&'π') {
            double(f, *l.keys().next().unwrap_or(&'x'), &n, &mut s)?
        } else if let Some((p, plus, q)) = trig::angle(arg).and_then(table_split) {
            let (u, w) = (ang(p), ang(q));
            s.push(step(
                format!("{} não está na tabela, mas é {} {} {}.", ang(trig::angle(arg).unwrap_or(Q::ZERO)).text(), u.text(), if plus { "+" } else { "−" }, w.text()),
                math(eq(arg.inner().clone(), two(u.clone(), if plus { "+" } else { "−" }, w.clone()))),
                None,
            ));
            let n2 = fnode(f, two(u.clone(), if plus { "+" } else { "−" }, w.clone()));
            open_sum(f, &n2, &u, plus, &w, &mut s)?
        } else {
            return Err(format!("não sei abrir {}", n.text()));
        }
    } else {
        return Err(format!("não sei resolver {}", n.text()));
    };
    let ans = match ans {
        Answer::Expr(n) if is_number(&n) => Answer::Num(R::of(&n)?),
        a => a,
    };
    let text = trig::answer_text(&ans);
    s.push(step(
        format!("Resposta: {text}."),
        Some(super::Show::Answer {
            text,
            node: trig::answer_node(&ans),
        }),
        None,
    ));
    Ok((ans, s))
}
