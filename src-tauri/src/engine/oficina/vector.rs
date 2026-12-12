//! Componentes de um vetor (ESPEC-v7): módulo, ângulo e componentes, com números exatos e a tabela dos
//! ângulos notáveis. O enunciado diz o que é dado e o que se pede; cada valor que falta sai de uma conta.

use std::cmp::Ordering;

use super::expand::{chain, group};
use super::node::Node;
use super::radical::R;
use super::typst::{self, Item, Part};
use super::{Show, Step};
use crate::engine::q::Q;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Qty {
    M,
    X,
    Y,
    T,
    Cos,
    Sin,
    Tan,
}

/// Um valor da resposta.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Num(R),
    Angle(u32),
    No,
    Yes,
    Quadrant(u8),
}

impl Val {
    fn text(&self) -> String {
        match self {
            Val::Num(r) => r.node().text(),
            Val::Angle(a) => format!("{a}°"),
            Val::No => "não".to_string(),
            Val::Yes => "sim".to_string(),
            Val::Quadrant(q) => format!("{q}º quadrante"),
        }
    }

    fn node(&self) -> Option<Node> {
        match self {
            Val::Num(r) => Some(r.node()),
            Val::Angle(a) => Some(deg(*a)),
            _ => None,
        }
    }
}

/// `(6√3, 6)`, `30°`, `não; (5√3, 5)`, `13; 2º quadrante`.
pub fn answer_text(vs: &[Val]) -> String {
    let tuple = |vs: &[Val]| match vs {
        [v] => v.text(),
        vs => format!("({})", vs.iter().map(Val::text).collect::<Vec<_>>().join(", ")),
    };
    match vs {
        [Val::Yes] => "sim".to_string(),
        [Val::No, rest @ ..] => format!("não; {}", tuple(rest)),
        [m, q @ Val::Quadrant(_)] => format!("{}; {}", m.text(), q.text()),
        vs => tuple(vs),
    }
}

fn answer_node(vs: &[Val]) -> Option<Node> {
    let ns: Option<Vec<Node>> = vs.iter().map(Val::node).collect();
    match ns?.as_slice() {
        [n] => Some(n.clone()),
        ns => Some(Node::Tuple { items: ns.to_vec() }),
    }
}

/// Uma resposta do gabarito: `$(6sqrt(3),6)$`, `$(4sqrt(2),45°)$`, `não; $(5sqrt(3),5)$`, `$13$; 2º quadrante`.
pub fn parse_answer(s: &str) -> Result<Vec<Val>, String> {
    let t = s.trim();
    let mut out = Vec::new();
    if t.starts_with("não") {
        out.push(Val::No);
    } else if t.starts_with("sim") {
        out.push(Val::Yes);
    }
    for p in typst::parts(t)? {
        if let Part::Math { node } = p {
            let items = match node {
                Node::Tuple { items } => items,
                n => vec![n],
            };
            for n in items {
                out.push(match n {
                    Node::Deg { e } => match *e {
                        Node::Num { v } => Val::Angle(v as u32),
                        _ => return Err("ângulo estranho".into()),
                    },
                    n => Val::Num(R::of(&n)?),
                });
            }
        }
    }
    if let Some(i) = t.find('º') {
        let q = t[..i].chars().last().and_then(|c| c.to_digit(10)).ok_or("quadrante estranho")?;
        out.push(Val::Quadrant(q as u8));
    }
    Ok(out)
}

// ---------- Nomes e números na tela ----------

fn var(c: char) -> Node {
    Node::Var { v: c }
}

fn theta() -> Node {
    var('θ')
}

fn deg(a: u32) -> Node {
    Node::Deg {
        e: Box::new(Node::num(a as u64)),
    }
}

fn fun(name: &str, arg: Node) -> Node {
    Node::Fun {
        name: name.to_string(),
        arg: Box::new(arg),
    }
}

fn fname(f: Qty) -> &'static str {
    match f {
        Qty::Cos => "cos",
        Qty::Sin => "sin",
        _ => "tan",
    }
}

fn qnode(q: Qty) -> Node {
    let sub = |c| Node::Sub {
        base: Box::new(var('v')),
        sub: Box::new(var(c)),
    };
    match q {
        Qty::M => Node::Abs {
            e: Box::new(Node::Bold { e: Box::new(var('v')) }),
        },
        Qty::X => sub('x'),
        Qty::Y => sub('y'),
        Qty::T => theta(),
        f => fun(fname(f), theta()),
    }
}

fn name(q: Qty) -> String {
    qnode(q).text()
}

fn qty(n: &Node) -> Option<Qty> {
    [Qty::M, Qty::X, Qty::Y, Qty::T, Qty::Cos, Qty::Sin, Qty::Tan]
        .into_iter()
        .find(|q| qnode(*q).text() == n.text())
}

/// Um número como fator: negativo ou soma entre parênteses.
fn factor(r: &R) -> Node {
    match r.node() {
        n @ (Node::Neg { .. } | Node::Sum { .. }) => group(n),
        n => n,
    }
}

/// Uma base de potência: só número sozinho fica sem parênteses.
fn base(n: Node) -> Node {
    match n {
        Node::Num { .. } | Node::Var { .. } | Node::Sub { .. } | Node::Abs { .. } => n,
        n => group(n),
    }
}

fn sq(n: Node) -> Node {
    Node::Pow {
        base: Box::new(base(n)),
        exp: Box::new(Node::num(2)),
    }
}

fn root(n: Node) -> Node {
    Node::Root {
        index: 2,
        e: Box::new(n),
    }
}

fn two(a: Node, op: &str, b: Node) -> Node {
    Node::Sum {
        items: vec![a, b],
        ops: vec![op.to_string()],
    }
}

fn frac(a: Node, b: Node) -> Node {
    Node::Frac {
        num: Box::new(a),
        den: Box::new(b),
    }
}

fn times(a: Node, b: Node, dot: bool) -> Node {
    Node::Mul {
        items: vec![a, b],
        dots: vec![dot],
    }
}

fn math(n: Node) -> Option<Show> {
    Some(Show::Math { node: n })
}

const ANGLES: [u32; 5] = [0, 30, 45, 60, 90];

/// A tabela do Diagnóstico.
fn table(f: Qty, a: u32) -> Option<R> {
    let half = |k| R::rad(Q::new(1, 2), k);
    Some(match (f, a) {
        (Qty::Cos, 0) | (Qty::Sin, 90) | (Qty::Tan, 45) => R::int(1),
        (Qty::Cos, 30) | (Qty::Sin, 60) => half(3),
        (Qty::Cos, 45) | (Qty::Sin, 45) => half(2),
        (Qty::Cos, 60) | (Qty::Sin, 30) => R::q(Q::new(1, 2)),
        (Qty::Cos, 90) | (Qty::Sin, 0) | (Qty::Tan, 0) => R::int(0),
        (Qty::Tan, 30) => R::rad(Q::new(1, 3), 3),
        (Qty::Tan, 60) => R::rad(Q::int(1), 3),
        _ => return None,
    })
}

fn look(f: Qty, a: u32) -> Result<R, String> {
    table(f, a).ok_or_else(|| format!("{} {a}° não existe", fname(f)))
}

const NO_DATA: &str = "faltam dados";

// ---------- O enunciado ----------

struct Task {
    givens: Vec<Node>,
    asked: Vec<Node>,
    check: bool,
    quadrant: bool,
}

/// O que vem antes do `:` é dado; o que vem depois é pedido. `Determine tan 30°.` só pede.
fn task(parts: &[Part]) -> Task {
    let mut t = Task {
        givens: Vec::new(),
        asked: Vec::new(),
        check: false,
        quadrant: false,
    };
    let mut given = true;
    for p in parts {
        match p {
            Part::Text { t: s } => {
                if s.contains(':') || s.trim_start().starts_with("Determine") {
                    given = false;
                }
                t.check |= s.contains("correto");
                t.quadrant |= s.contains("quadrante");
            }
            Part::Math { node } if given => t.givens.push(node.clone()),
            Part::Math { node } => t.asked.push(node.clone()),
        }
    }
    t
}

#[derive(Default)]
struct Solver {
    m: Option<R>,
    x: Option<R>,
    y: Option<R>,
    t: Option<u32>,
    /// As componentes que o enunciado diz serem positivas: `vᵧ > 0`.
    pos: Vec<Qty>,
    steps: Vec<Step>,
}

/// A resposta e os passos.
pub fn solve(item: &Item) -> Result<(Vec<Val>, Vec<Step>), String> {
    let parts = item.parts.as_deref().ok_or("item sem enunciado")?;
    let mut task = task(parts);
    let mut s = Solver::default();
    let claim = if task.check { task.givens.pop() } else { None };
    for g in &task.givens {
        s.give(g)?;
    }
    for a in &task.asked {
        if let Node::Gt { a, .. } = a
            && let Some(q) = qty(a)
        {
            s.pos.push(q);
        }
    }
    let mut vals = Vec::new();
    if let Some(c) = claim {
        vals = s.check(&c)?;
    }
    for a in &task.asked {
        vals.extend(s.ask(a)?);
    }
    if task.quadrant {
        vals.push(s.quadrant()?);
    }
    let text = answer_text(&vals);
    s.steps.push(Step {
        say: format!("Resposta: {text}."),
        show: Some(Show::Answer {
            text,
            node: answer_node(&vals),
        }),
        why: None,
    });
    Ok((vals, s.steps))
}

impl Solver {
    fn push(&mut self, say: String, show: Option<Show>, why: &str) {
        self.steps.push(Step {
            say,
            show,
            why: (!why.is_empty()).then(|| why.to_string()),
        });
    }

    fn known(&self, q: Qty) -> Option<R> {
        match q {
            Qty::M => self.m,
            Qty::X => self.x,
            Qty::Y => self.y,
            _ => None,
        }
    }

    fn set(&mut self, q: Qty, r: R) {
        match q {
            Qty::M => self.m = Some(r),
            Qty::X => self.x = Some(r),
            _ => self.y = Some(r),
        }
    }

    /// `|v| = 8`, `θ = 30°`, `(vₓ, vᵧ) = (3, 4)`, `vₓ = vᵧ = 4`.
    fn give(&mut self, n: &Node) -> Result<(), String> {
        let Node::Eq { items } = n else {
            return Err(format!("dado estranho: {}", n.text()));
        };
        let (val, lhs) = items.split_last().ok_or("dado vazio")?;
        for l in lhs {
            self.assign(l, val)?;
        }
        Ok(())
    }

    fn assign(&mut self, l: &Node, val: &Node) -> Result<(), String> {
        if let (Node::Tuple { items: ls }, Node::Tuple { items: vs }) = (l, val) {
            for (l, v) in ls.iter().zip(vs) {
                self.assign(l, v)?;
            }
            return Ok(());
        }
        match qty(l) {
            Some(Qty::T) => match val {
                Node::Deg { e } => match **e {
                    Node::Num { v } => self.t = Some(v as u32),
                    _ => return Err("ângulo estranho".into()),
                },
                _ => return Err("ângulo sem graus".into()),
            },
            Some(q @ (Qty::M | Qty::X | Qty::Y)) => self.set(q, R::of(val)?),
            _ => return Err(format!("dado estranho: {}", l.text())),
        }
        Ok(())
    }

    fn ask(&mut self, n: &Node) -> Result<Vec<Val>, String> {
        if let Node::Tuple { items } = n {
            let mut out = Vec::new();
            for i in items {
                out.extend(self.ask(i)?);
            }
            return Ok(out);
        }
        if let Node::Gt { a, .. } = n {
            return self.ask(a);
        }
        if let Node::Fun { name, arg } = n
            && let Node::Deg { e } = &**arg
            && let Node::Num { v } = **e
            && name == "tan"
        {
            return Ok(vec![Val::Num(self.tan_of(v as u32)?)]);
        }
        Ok(vec![match qty(n) {
            Some(Qty::T) => Val::Angle(self.theta()?),
            Some(q) => Val::Num(self.get(q)?),
            None => Val::Num(self.combo(n)?),
        }])
    }

    fn get(&mut self, q: Qty) -> Result<R, String> {
        match q {
            Qty::M => self.m(),
            Qty::X | Qty::Y => self.comp(q),
            Qty::T => Err("o ângulo não é um número".into()),
            f => self.ratio(f),
        }
    }

    // ---------- Módulo ----------

    fn m(&mut self) -> Result<R, String> {
        if let Some(m) = self.m {
            return Ok(m);
        }
        let r = match (self.x, self.y, self.t) {
            (Some(x), Some(y), _) => self.pythagoras(x, y)?,
            (Some(x), _, Some(t)) if t != 90 => self.by_ratio(Qty::X, x, t)?,
            (_, Some(y), Some(t)) if t != 0 => self.by_ratio(Qty::Y, y, t)?,
            _ => return Err(NO_DATA.into()),
        };
        self.m = Some(r);
        Ok(r)
    }

    fn pythagoras(&mut self, x: R, y: R) -> Result<R, String> {
        let (x2, y2) = (x.mul(&x)?, y.mul(&y)?);
        let s = x2.add(&y2)?;
        let (m, simple) = s.sqrt()?;
        let mut items = vec![
            qnode(Qty::M),
            root(two(sq(qnode(Qty::X)), "+", sq(qnode(Qty::Y)))),
            root(two(sq(x.node()), "+", sq(y.node()))),
            root(two(x2.node(), "+", y2.node())),
            root(s.node()),
        ];
        items.extend(simple.clone());
        items.push(m.node());
        let mut say =
            "Pitágoras: vₓ e vᵧ são os catetos e |v| é a hipotenusa, então |v| = √(vₓ² + vᵧ²).".to_string();
        let negs: Vec<String> = [x, y]
            .iter()
            .filter(|r| r.sign() == Some(Ordering::Less))
            .map(|r| format!("{} = {}", sq(r.node()).text(), r.mul(r).map(|p| p.node().text()).unwrap_or_default()))
            .collect();
        if !negs.is_empty() {
            say.push_str(&format!(
                " O sinal da componente não importa: ao quadrado fica positivo, {}.",
                negs.join(" e ")
            ));
        }
        if simple.is_some() {
            say.push_str(" No fim, tire da raiz o quadrado perfeito.");
        }
        self.push(
            say,
            math(chain(items)),
            "O vetor e as suas componentes formam um triângulo retângulo: vₓ e vᵧ são os catetos e o vetor é a \
             hipotenusa. O módulo é um comprimento, então nunca é negativo.",
        );
        Ok(m)
    }

    /// `|v| = vₓ / cos θ` ou `|v| = vᵧ / sin θ`.
    fn by_ratio(&mut self, axis: Qty, v: R, t: u32) -> Result<R, String> {
        let f = if axis == Qty::X { Qty::Cos } else { Qty::Sin };
        let c = look(f, t)?;
        let m = v.div(&c)?;
        self.push(
            format!(
                "De {a} = |v| {fs}, tire |v|: |v| = {a}/{fs}. Na tabela, {} = {}.",
                fun(fname(f), deg(t)).text(),
                c.node().text(),
                a = name(axis),
                fs = name(f),
            ),
            math(chain(vec![
                qnode(Qty::M),
                frac(qnode(axis), qnode(f)),
                frac(v.node(), fun(fname(f), deg(t))),
                frac(v.node(), c.node()),
                m.node(),
            ])),
            "Dividir por uma fração é multiplicar pelo inverso dela. Se sobrar raiz embaixo, multiplique em cima \
             e embaixo por ela: 1/√3 = √3/3.",
        );
        Ok(m)
    }

    // ---------- Componentes ----------

    fn comp(&mut self, axis: Qty) -> Result<R, String> {
        if let Some(v) = self.known(axis) {
            return Ok(v);
        }
        let other = if axis == Qty::X { Qty::Y } else { Qty::X };
        let r = if self.m.is_some_and(|m| m.is_zero()) {
            self.push(
                format!("|v| = 0: o vetor é nulo, e {} = 0.", name(axis)),
                math(chain(vec![qnode(axis), Node::num(0)])),
                "|v|² = vₓ² + vᵧ², e uma soma de quadrados só dá 0 quando os dois são 0.",
            );
            R::int(0)
        } else if let Some(t) = self.t {
            let m = self.m()?;
            self.component(axis, m, t)?
        } else if let (Some(m), Some(o)) = (self.m, self.known(other)) {
            self.back(axis, m, other, o)?
        } else {
            return Err(NO_DATA.into());
        };
        self.set(axis, r);
        Ok(r)
    }

    /// `vₓ = |v| cos θ`, `vᵧ = |v| sin θ`.
    fn component(&mut self, axis: Qty, m: R, t: u32) -> Result<R, String> {
        let f = if axis == Qty::X { Qty::Cos } else { Qty::Sin };
        let c = look(f, t)?;
        let r = m.mul(&c)?;
        self.push(
            format!(
                "{} = |v| {}. Na tabela, {} = {}.",
                name(axis),
                name(f),
                fun(fname(f), deg(t)).text(),
                c.node().text()
            ),
            math(chain(vec![
                qnode(axis),
                times(qnode(Qty::M), qnode(f), false),
                times(factor(&m), fun(fname(f), deg(t)), true),
                times(factor(&m), factor(&c), true),
                r.node(),
            ])),
            "No triângulo retângulo de hipotenusa |v|, o cateto junto ao ângulo θ é |v| cos θ e o cateto oposto a \
             θ é |v| sin θ.",
        );
        Ok(r)
    }

    /// Pitágoras ao contrário: `vᵧ² = |v|² − vₓ²`, com o sinal que o enunciado pede.
    fn back(&mut self, axis: Qty, m: R, other: Qty, o: R) -> Result<R, String> {
        if !self.pos.contains(&axis) {
            return Err(format!("falta o sinal de {}", name(axis)));
        }
        let (m2, o2) = (m.mul(&m)?, o.mul(&o)?);
        let d = m2.sub(&o2)?;
        let (r, simple) = d.sqrt()?;
        let first = chain(vec![
            sq(qnode(axis)),
            two(sq(qnode(Qty::M)), "−", sq(qnode(other))),
            two(sq(m.node()), "−", sq(o.node())),
            two(m2.node(), "−", o2.node()),
            d.node(),
        ]);
        let mut second = vec![qnode(axis), root(d.node())];
        second.extend(simple);
        second.push(r.node());
        self.push(
            format!(
                "Pitágoras ao contrário: {a}² = |v|² − {o}². Das duas raízes, fica a positiva, porque o enunciado \
                 pede {a} > 0.",
                a = name(axis),
                o = name(other)
            ),
            Some(Show::Lines {
                nodes: vec![first, chain(second)],
            }),
            "De |v|² = vₓ² + vᵧ², passe o outro quadrado para o outro lado. Um número ao quadrado dá o mesmo que \
             o seu oposto ao quadrado: por isso há duas raízes, e o enunciado escolhe uma.",
        );
        Ok(r)
    }

    // ---------- Ângulo e razões ----------

    fn theta(&mut self) -> Result<u32, String> {
        if let Some(t) = self.t {
            return Ok(t);
        }
        let (x, y) = (self.x.ok_or(NO_DATA)?, self.y.ok_or(NO_DATA)?);
        if x.sign() != Some(Ordering::Greater) || y.sign() == Some(Ordering::Less) {
            return Err("o ângulo só sai da tabela com vₓ > 0 e vᵧ ≥ 0".into());
        }
        let tn = y.div(&x)?;
        let a = ANGLES
            .into_iter()
            .find(|a| table(Qty::Tan, *a) == Some(tn))
            .ok_or("tangente fora da tabela")?;
        self.push(
            format!(
                "tan θ = vᵧ/vₓ = {}. Na tabela, tan {a}° = {}: θ = {a}°.",
                tn.node().text(),
                tn.node().text()
            ),
            math(chain(vec![
                qnode(Qty::Tan),
                frac(qnode(Qty::Y), qnode(Qty::X)),
                frac(y.node(), x.node()),
                tn.node(),
            ])),
            "vᵧ/vₓ = (|v| sin θ)/(|v| cos θ) = sin θ/cos θ = tan θ. Com vₓ e vᵧ positivos, θ está entre 0° e 90°, e \
             cada tangente da tabela é de um ângulo só. Se sobrar raiz embaixo, multiplique em cima e embaixo por \
             ela: 1/√3 = √3/3.",
        );
        self.t = Some(a);
        Ok(a)
    }

    /// `cos θ = vₓ/|v|`, `sin θ = vᵧ/|v|`, `tan θ = vᵧ/vₓ`.
    fn ratio(&mut self, f: Qty) -> Result<R, String> {
        if let Some(t) = self.t {
            let r = look(f, t)?;
            self.push(
                format!("Na tabela, {} = {}.", fun(fname(f), deg(t)).text(), r.node().text()),
                math(chain(vec![fun(fname(f), deg(t)), r.node()])),
                "",
            );
            return Ok(r);
        }
        let (top, bottom) = match f {
            Qty::Cos => (Qty::X, Qty::M),
            Qty::Sin => (Qty::Y, Qty::M),
            _ => (Qty::Y, Qty::X),
        };
        let a = self.get(top)?;
        let b = self.get(bottom)?;
        let r = a.div(&b)?;
        let why = match f {
            Qty::Cos => "De vₓ = |v| cos θ, divida os dois lados por |v|.",
            Qty::Sin => "De vᵧ = |v| sin θ, divida os dois lados por |v|.",
            _ => "vᵧ/vₓ = (|v| sin θ)/(|v| cos θ) = sin θ/cos θ = tan θ.",
        };
        self.push(
            format!("{} = {}/{}.", name(f), name(top), name(bottom)),
            math(chain(vec![qnode(f), frac(qnode(top), qnode(bottom)), frac(a.node(), b.node()), r.node()])),
            why,
        );
        Ok(r)
    }

    /// `tan 30°`, da tabela, conferido com sin/cos.
    fn tan_of(&mut self, a: u32) -> Result<R, String> {
        let tn = look(Qty::Tan, a)?;
        let (s, c) = (look(Qty::Sin, a)?, look(Qty::Cos, a)?);
        self.push(
            format!(
                "Na tabela, tan {a}° = {}. Dá para conferir com tan θ = sin θ/cos θ.",
                tn.node().text()
            ),
            math(chain(vec![
                fun("tan", deg(a)),
                frac(fun("sin", deg(a)), fun("cos", deg(a))),
                frac(s.node(), c.node()),
                tn.node(),
            ])),
            "tan θ = vᵧ/vₓ = (|v| sin θ)/(|v| cos θ) = sin θ/cos θ. Dividir por uma fração é multiplicar pelo \
             inverso dela; se sobrar raiz embaixo, multiplique em cima e embaixo por ela: 1/√3 = √3/3.",
        );
        Ok(tn)
    }

    // ---------- Contas com os valores ----------

    /// `vₓ − vᵧ`, `cos θ + sin θ`, `vₓ · vᵧ`: acha cada valor e faz a conta.
    fn combo(&mut self, n: &Node) -> Result<R, String> {
        let (r, shown) = self.value(n)?;
        let mut say = format!("Agora a conta pedida: {}.", n.text());
        if r.is_mixed() {
            say.push_str(" Número com raiz e número sem raiz não se juntam: a resposta fica com os dois termos.");
        }
        self.push(say, math(chain(vec![n.clone(), shown, r.node()])), "");
        Ok(r)
    }

    /// O valor e a conta com os valores no lugar dos nomes.
    fn value(&mut self, n: &Node) -> Result<(R, Node), String> {
        if let Some(q) = qty(n) {
            let r = self.get(q)?;
            return Ok((r, factor(&r)));
        }
        match n {
            Node::Num { v } => Ok((R::int(*v as i64), n.clone())),
            Node::Sum { items, ops } => {
                let (mut r, first) = self.value(&items[0])?;
                let mut shown = vec![first];
                for (op, i) in ops.iter().zip(&items[1..]) {
                    let (v, s) = self.value(i)?;
                    r = if op == "+" { r.add(&v)? } else { r.sub(&v)? };
                    shown.push(s);
                }
                Ok((
                    r,
                    Node::Sum {
                        items: shown,
                        ops: ops.clone(),
                    },
                ))
            }
            Node::Mul { items, dots } => {
                let mut r = R::int(1);
                let mut shown = Vec::new();
                for i in items {
                    let (v, s) = self.value(i)?;
                    r = r.mul(&v)?;
                    shown.push(s);
                }
                Ok((
                    r,
                    Node::Mul {
                        items: shown,
                        dots: dots.iter().map(|_| true).collect(),
                    },
                ))
            }
            n => Err(format!("não sei calcular {}", n.text())),
        }
    }

    /// `θ = 30°, |v| = 10, (vₓ, vᵧ) = (5, 5√3): correto?`
    fn check(&mut self, claim: &Node) -> Result<Vec<Val>, String> {
        let Node::Eq { items } = claim else {
            return Err("afirmação estranha".into());
        };
        let Some(Node::Tuple { items: said }) = items.last() else {
            return Err("afirmação estranha".into());
        };
        let said: Vec<R> = said.iter().map(R::of).collect::<Result<_, _>>()?;
        let (x, y) = (self.comp(Qty::X)?, self.comp(Qty::Y)?);
        if said == [x, y] {
            self.push(format!("Confere: (vₓ, vᵧ) = ({}, {}).", x.node().text(), y.node().text()), None, "");
            return Ok(vec![Val::Yes]);
        }
        let mut say = format!(
            "Não confere: o certo é (vₓ, vᵧ) = ({}, {}), e não {}.",
            x.node().text(),
            y.node().text(),
            items.last().map(|n| n.text()).unwrap_or_default()
        );
        if said == [y, x] {
            say.push_str(" A afirmação trocou as componentes: vₓ vem do cosseno e vᵧ vem do seno.");
        }
        self.push(say, None, "");
        Ok(vec![Val::No, Val::Num(x), Val::Num(y)])
    }

    fn quadrant(&mut self) -> Result<Val, String> {
        let (x, y) = (self.x.ok_or(NO_DATA)?, self.y.ok_or(NO_DATA)?);
        let (sx, sy) = (x.sign(), y.sign());
        let (q, h, v) = match (sx, sy) {
            (Some(Ordering::Greater), Some(Ordering::Greater)) => (1, "a direita", "cima"),
            (Some(Ordering::Less), Some(Ordering::Greater)) => (2, "a esquerda", "cima"),
            (Some(Ordering::Less), Some(Ordering::Less)) => (3, "a esquerda", "baixo"),
            (Some(Ordering::Greater), Some(Ordering::Less)) => (4, "a direita", "baixo"),
            _ => return Err("vetor sobre um eixo: não está em quadrante nenhum".into()),
        };
        let rel = |o| if o == Some(Ordering::Less) { "<" } else { ">" };
        self.push(
            format!(
                "O quadrante sai dos sinais: vₓ {} 0 e vᵧ {} 0, o vetor aponta para {h} e para {v}: {q}º quadrante.",
                rel(sx),
                rel(sy)
            ),
            None,
            "Os quadrantes contam no sentido anti-horário, a partir do eixo x positivo: 1º (+, +), 2º (−, +), \
             3º (−, −) e 4º (+, −).",
        );
        Ok(Val::Quadrant(q))
    }
}
