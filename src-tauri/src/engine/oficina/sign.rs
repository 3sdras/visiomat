//! Jogo de sinais (ESPEC-v7 §3.1): o sinal de cada item e a solução passo a passo.

use super::node::Node;
use super::typst::{Cond, Item};
use super::{Chip, Show, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Pos,
    Neg,
    Zero,
}

impl Sign {
    fn times(self, o: Sign) -> Sign {
        match (self, o) {
            (Sign::Zero, _) | (_, Sign::Zero) => Sign::Zero,
            (a, b) if a == b => Sign::Pos,
            _ => Sign::Neg,
        }
    }

    fn flip(self) -> Sign {
        match self {
            Sign::Pos => Sign::Neg,
            Sign::Neg => Sign::Pos,
            Sign::Zero => Sign::Zero,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Sign::Pos => "+",
            Sign::Neg => "−",
            Sign::Zero => "0",
        }
    }

    fn word(self) -> &'static str {
        match self {
            Sign::Pos => "positivo",
            Sign::Neg => "negativo",
            Sign::Zero => "zero",
        }
    }
}

/// A paridade de `n` num caso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Even,
    Odd,
}

impl Case {
    fn word(self) -> &'static str {
        parity_word(self == Case::Odd)
    }
}

fn parity_word(odd: bool) -> &'static str {
    if odd { "ímpar" } else { "par" }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    One(Sign),
    ByParity { even: Sign, odd: Sign },
}

impl Answer {
    pub fn text(self) -> String {
        match self {
            Answer::One(s) => s.symbol().to_string(),
            Answer::ByParity { even, odd } => {
                format!("n par: {}; n ímpar: {}", even.symbol(), odd.symbol())
            }
        }
    }
}

/// Uma resposta do gabarito do professor: `$-$`, `$+$`, `$0$` ou `$n$ par: $+$; ímpar: $-$`.
pub fn parse_answer(s: &str) -> Option<Answer> {
    fn one(s: &str) -> Option<Sign> {
        match s.trim().trim_matches('$').trim() {
            "+" => Some(Sign::Pos),
            "-" => Some(Sign::Neg),
            "0" => Some(Sign::Zero),
            _ => None,
        }
    }
    if let Some((even, odd)) = s.split_once(';') {
        let even = one(even.rsplit_once(':')?.1)?;
        let odd = one(odd.rsplit_once(':')?.1)?;
        return Some(Answer::ByParity { even, odd });
    }
    one(s).map(Answer::One)
}

/// `n` aparece em algum expoente.
fn exp_has_n(node: &Node) -> bool {
    match node {
        Node::Num { .. } | Node::Var { .. } => false,
        Node::Pow { base, exp } => exp.has_var('n') || exp_has_n(base),
        Node::Neg { e } | Node::Group { e } | Node::Root { e, .. } => exp_has_n(e),
        Node::Mul { items, .. } | Node::Sum { items, .. } | Node::Eq { items } => {
            items.iter().any(exp_has_n)
        }
        Node::Frac { num, den } => exp_has_n(num) || exp_has_n(den),
        // Só nas listas de vetores, que não passam por aqui.
        Node::Gt { .. }
        | Node::Rel { .. }
        | Node::Or { .. }
        | Node::Interval { .. }
            | Node::Log { .. }
            | Node::Compose { .. }
            | Node::List { .. }
        | Node::Sub { .. }
        | Node::Bold { .. }
        | Node::Abs { .. }
        | Node::Deg { .. }
        | Node::Tuple { .. }
        | Node::Fun { .. } => false,
    }
}

/// Os casos que o item pede: um só quando não há `n` nos expoentes ou o enunciado diz a paridade.
fn cases(item: &Item) -> Vec<Case> {
    if !exp_has_n(&item.node) {
        return vec![Case::Even];
    }
    match item.cond {
        Cond::Even => vec![Case::Even],
        Cond::Odd => vec![Case::Odd],
        Cond::Any | Cond::None => vec![Case::Even, Case::Odd],
    }
}

fn const_exp(e: &Node) -> Option<u64> {
    match e.inner() {
        Node::Num { v } => Some(*v),
        _ => None,
    }
}

/// Paridade de um expoente: `true` é ímpar.
fn odd(e: &Node, c: Case) -> Result<bool, String> {
    Ok(match e {
        Node::Num { v } => v % 2 == 1,
        Node::Var { v: 'n' } => c == Case::Odd,
        Node::Neg { e } | Node::Group { e } => odd(e, c)?,
        Node::Sum { items, .. } => {
            let mut acc = false;
            for i in items {
                acc ^= odd(i, c)?;
            }
            acc
        }
        Node::Mul { items, .. } => {
            let mut acc = true;
            for i in items {
                acc &= odd(i, c)?;
            }
            acc
        }
        Node::Pow { base, exp } => match const_exp(exp) {
            Some(0) => true,
            Some(_) => odd(base, c)?,
            None => return Err("expoente dentro de expoente".into()),
        },
        _ => return Err(format!("não sei a paridade de {}", e.text())),
    })
}

/// O sinal com as letras positivas e `n` com a paridade do caso.
pub fn sign(node: &Node, c: Case) -> Result<Sign, String> {
    Ok(match node {
        Node::Num { v } => {
            if *v == 0 {
                Sign::Zero
            } else {
                Sign::Pos
            }
        }
        Node::Var { .. } => Sign::Pos,
        Node::Neg { e } => sign(e, c)?.flip(),
        Node::Group { e } => sign(e, c)?,
        Node::Mul { items, .. } => {
            let mut s = Sign::Pos;
            for i in items {
                s = s.times(sign(i, c)?);
            }
            s
        }
        Node::Frac { num, den } => {
            let d = sign(den, c)?;
            if d == Sign::Zero {
                return Err("divisão por zero".into());
            }
            sign(num, c)?.times(d)
        }
        Node::Pow { base, exp } => {
            let b = sign(base, c)?;
            if const_exp(exp) == Some(0) {
                if b == Sign::Zero {
                    return Err("0⁰ não tem valor".into());
                }
                Sign::Pos
            } else if b == Sign::Neg && !odd(exp, c)? {
                Sign::Pos
            } else {
                b
            }
        }
        Node::Root { index, e } => {
            let s = sign(e, c)?;
            if s == Sign::Neg && index % 2 == 0 {
                return Err("raiz de índice par de um negativo".into());
            }
            s
        }
        Node::Sum { .. } | Node::Eq { .. } => {
            return Err("o sinal de uma soma depende dos valores".into());
        }
        Node::Gt { .. }
        | Node::Rel { .. }
        | Node::Or { .. }
        | Node::Interval { .. }
            | Node::Log { .. }
            | Node::Compose { .. }
            | Node::List { .. }
        | Node::Sub { .. }
        | Node::Bold { .. }
        | Node::Abs { .. }
        | Node::Deg { .. }
        | Node::Tuple { .. }
        | Node::Fun { .. } => return Err("não é uma conta de sinais".into()),
    })
}

pub fn answer(item: &Item) -> Result<Answer, String> {
    let cs = cases(item);
    let mut signs = Vec::new();
    for c in &cs {
        signs.push(sign(&item.node, *c)?);
    }
    Ok(if cs.len() == 2 && signs[0] != signs[1] {
        Answer::ByParity {
            even: signs[0],
            odd: signs[1],
        }
    } else {
        Answer::One(signs[0])
    })
}

/// Sem nenhum menos e sem zero: positivo de cara (`5`, `x`, `p²`, `(cd)²`, `s³ⁿ`).
fn plain(n: &Node) -> bool {
    match n {
        Node::Num { v } => *v != 0,
        Node::Var { .. } => true,
        Node::Neg { .. } => false,
        Node::Group { e } | Node::Root { e, .. } => plain(e),
        Node::Mul { items, .. } => items.iter().all(plain),
        Node::Sum { items, ops } => items.iter().all(plain) && ops.iter().all(|o| o == "+"),
        Node::Pow { base, .. } => plain(base),
        Node::Frac { num, den } => plain(num) && plain(den),
        Node::Eq { .. } => false,
        Node::Gt { .. }
        | Node::Rel { .. }
        | Node::Or { .. }
        | Node::Interval { .. }
            | Node::Log { .. }
            | Node::Compose { .. }
            | Node::List { .. }
        | Node::Sub { .. }
        | Node::Bold { .. }
        | Node::Abs { .. }
        | Node::Deg { .. }
        | Node::Tuple { .. }
        | Node::Fun { .. } => false,
    }
}

/// Fator que se resolve só de olhar: positivo sem menos, `0`, ou um menos na frente de algo positivo.
fn simple(n: &Node) -> Option<Sign> {
    if plain(n) {
        return Some(Sign::Pos);
    }
    match n.inner() {
        Node::Num { v: 0 } => Some(Sign::Zero),
        Node::Neg { e } if plain(e) => Some(Sign::Neg),
        _ => None,
    }
}

/// Os fatores como a expressão é lida; o menos da frente vira um fator −1.
fn factors(n: &Node) -> (Vec<Node>, bool) {
    match n {
        Node::Neg { e } => {
            let (mut fs, _) = factors(e);
            fs.insert(0, Node::minus(Node::num(1)));
            (fs, true)
        }
        Node::Mul { items, .. } => (items.clone(), false),
        n => (vec![n.clone()], false),
    }
}

fn list(xs: &[String]) -> String {
    match xs.len() {
        0 => String::new(),
        1 => xs[0].clone(),
        k => format!("{} e {}", xs[..k - 1].join(", "), xs[k - 1]),
    }
}

fn count(k: usize, one: &str, many: &str) -> String {
    if k == 1 {
        format!("1 {one}")
    } else {
        format!("{k} {many}")
    }
}

fn chips(fs: &[Node], signs: &[Option<String>], marks: &[bool]) -> Show {
    Show::Chips {
        chips: fs
            .iter()
            .enumerate()
            .map(|(i, f)| Chip {
                node: f.clone(),
                sign: signs[i].clone(),
                mark: marks[i],
            })
            .collect(),
    }
}

/// A paridade de um expoente com `n`, explicada; devolve a frase e se é ímpar em cada caso.
fn parity_say(e: &Node, cs: &[Case]) -> Result<(String, Vec<bool>), String> {
    let mut odds = Vec::new();
    for c in cs {
        odds.push(odd(e, *c)?);
    }
    let et = e.text();
    if let Node::Var { v: 'n' } = e {
        let say = if cs.len() == 1 {
            format!("O expoente n é {}, como diz o enunciado.", cs[0].word())
        } else {
            "O expoente é n: par quando n é par, ímpar quando n é ímpar.".to_string()
        };
        return Ok((say, odds));
    }
    let (terms, ops): (Vec<&Node>, Vec<&str>) = match e {
        Node::Sum { items, ops } => (
            items.iter().collect(),
            ops.iter().map(|o| o.as_str()).collect(),
        ),
        e => (vec![e], vec![]),
    };
    // Notas sobre os termos com n: `2n` é par; `3n` e `n²` têm a paridade de n.
    let mut notes = Vec::new();
    let mut fixed = true;
    for t in &terms {
        if !t.has_var('n') {
            continue;
        }
        let even = |c| odd(t, c).map(|o| !o);
        if even(Case::Even)? && even(Case::Odd)? {
            let why = match t {
                Node::Mul { items, .. } if items.first() == Some(&Node::num(2)) => {
                    "é o dobro de n".to_string()
                }
                Node::Mul { items, .. } => match items.first() {
                    Some(Node::Num { v }) => format!("é múltiplo de {v}, que é par"),
                    _ => "é par".to_string(),
                },
                _ => "é par".to_string(),
            };
            notes.push(format!("{} é par ({why})", t.text()));
        } else {
            fixed = cs.len() == 1;
            if !matches!(t, Node::Var { .. }) {
                notes.push(format!("{} tem a mesma paridade de n", t.text()));
            }
        }
    }
    let words = |c: Case| -> Result<String, String> {
        let mut s = parity_word(odd(terms[0], c)?).to_string();
        for (op, t) in ops.iter().zip(&terms[1..]) {
            s.push_str(&format!(" {op} {}", parity_word(odd(t, c)?)));
        }
        Ok(s)
    };
    let mut say = String::new();
    if !notes.is_empty() {
        say.push_str(&format!("Repare que {}. ", list(&notes)));
    }
    if fixed && terms.len() == 1 && !notes.is_empty() {
        // A nota já disse tudo: `2n é par`.
    } else if fixed {
        let c = cs[0];
        if cs.len() == 1 && terms.iter().any(|t| t.has_var('n')) {
            say.push_str(&format!("Com n {}, ", c.word()));
        } else {
            say.push_str("Para qualquer n, ");
        }
        if terms.len() > 1 {
            say.push_str(&format!(
                "{et} fica {} = {}.",
                words(c)?,
                parity_word(odds[0])
            ));
        } else {
            say.push_str(&format!("{et} é {}.", parity_word(odds[0])));
        }
    } else {
        let mut parts = Vec::new();
        for (i, c) in cs.iter().enumerate() {
            if terms.len() > 1 {
                parts.push(format!(
                    "se n é {}, {et} fica {} = {}",
                    c.word(),
                    words(*c)?,
                    parity_word(odds[i])
                ));
            } else {
                parts.push(format!(
                    "se n é {}, {et} é {}",
                    c.word(),
                    parity_word(odds[i])
                ));
            }
        }
        let p = capital(&parts.join("; "));
        say.push_str(&format!("{p}."));
        if odds.iter().all(|o| *o == odds[0]) {
            say.push_str(&format!(" Nos dois casos, {}.", parity_word(odds[0])));
        }
    }
    Ok((say, odds))
}

const PARITY_RULES: &str = "Par + par = par; ímpar + ímpar = par; par + ímpar = ímpar. Um produto só é ímpar \
     quando todos os fatores são ímpares.";

/// Por que um fator que não é simples tem o sinal que tem.
fn explain(f: &Node, cs: &[Case]) -> Result<(String, Option<String>), String> {
    let ft = f.text();
    let s0 = sign(f, cs[0])?;
    let Node::Pow { base, exp } = f else {
        return Ok((format!("{ft} é {}.", s0.word()), None));
    };
    let bt = base.text();
    let b = sign(base, cs[0])?;
    if const_exp(exp) == Some(0) {
        return Ok((
            format!(
                "{ft}: o expoente é 0. Todo número diferente de zero elevado a 0 dá 1, que é positivo."
            ),
            Some("Por exemplo, 5³ ÷ 5³ = 5⁰, e um número dividido por ele mesmo dá 1.".to_string()),
        ));
    }
    if b == Sign::Zero {
        return Ok((format!("{ft}: a base é 0, e 0 vezes 0 dá 0."), None));
    }
    if b == Sign::Pos {
        return Ok((
            format!("{ft}: a base {bt} é positiva, e potência de base positiva é sempre positiva."),
            None,
        ));
    }
    // Base negativa: decide a paridade do expoente.
    let note = match base.inner() {
        Node::Mul { items, .. } => {
            let k = items
                .iter()
                .filter(|i| sign(i, cs[0]) == Ok(Sign::Neg))
                .count();
            format!(
                " (dentro dela há {})",
                count(k, "fator negativo", "fatores negativos")
            )
        }
        Node::Neg { e } if !plain(e) => " (é o oposto de um positivo)".to_string(),
        _ => String::new(),
    };
    if let Some(k) = const_exp(exp) {
        let odd = k % 2 == 1;
        let res = if odd { Sign::Neg } else { Sign::Pos };
        let say = format!(
            "{ft}: a base {bt} é negativa{note} e o expoente {k} é {}: o resultado é {}.",
            parity_word(odd),
            res.word()
        );
        let pairs = if odd {
            "Os negativos se juntam de dois em dois, cada par dá positivo, e sobra um: negativo."
        } else {
            "Os negativos se juntam de dois em dois, e cada par dá positivo."
        };
        let why = if k <= 6 {
            let times = vec![bt.clone(); k as usize].join(" · ");
            format!(
                "{ft} = {times}: {}. {pairs}",
                count(k as usize, "fator negativo", "fatores negativos")
            )
        } else {
            format!("{ft} é {bt} multiplicado {k} vezes: {k} fatores negativos. {pairs}")
        };
        return Ok((say, Some(why)));
    }
    let (psay, odds) = parity_say(exp, cs)?;
    let mut say = format!("{ft}: a base {bt} é negativa{note}. {} ", psay.trim());
    if odds.iter().all(|o| *o == odds[0]) {
        let res = if odds[0] { Sign::Neg } else { Sign::Pos };
        say.push_str(&format!(
            "Expoente {}: o resultado é {}.",
            parity_word(odds[0]),
            res.word()
        ));
    } else {
        say.push_str(&format!(
            "Então {ft} é positivo quando n é par e negativo quando n é ímpar."
        ));
    }
    let mut why = "Expoente par: os negativos se juntam em pares e dá positivo; ímpar: sobra um e dá negativo.".to_string();
    if !matches!(**exp, Node::Var { .. }) {
        why.push_str(&format!(" {PARITY_RULES}"));
    }
    Ok((say, Some(why.trim_end().to_string())))
}

/// A solução passo a passo do Jogo de sinais.
pub fn solution(item: &Item) -> Result<Vec<Step>, String> {
    let cs = cases(item);
    let mut steps = Vec::new();
    let mut node = &item.node;
    if let Node::Group { e } = node {
        steps.push(Step {
            say: format!(
                "Os parênteses de fora envolvem a expressão inteira e não mudam o sinal: fica {}.",
                e.text()
            ),
            show: Some(Show::Math {
                node: (**e).clone(),
            }),
            why: None,
        });
        node = e;
    }

    // 1. Os fatores.
    let (fs, lead) = factors(node);
    let names: Vec<String> = fs.iter().map(|f| f.text()).collect();
    let mut say = if fs.len() == 1 {
        format!("Há um fator só: {}.", names[0])
    } else {
        format!(
            "Separe os fatores, o que está sendo multiplicado: {}.",
            list(&names)
        )
    };
    let mut why = None;
    if lead {
        say.push_str(" O − da frente não está dentro de parênteses: ele vale um fator −1.");
        if let Some(Node::Pow { base, exp }) = fs.get(1)
            && !matches!(**base, Node::Group { .. })
        {
            say.push_str(&format!(
                " O expoente de {} pega só o {}, não o −.",
                fs[1].text(),
                base.text()
            ));
            let with = Node::Pow {
                base: Box::new(Node::Group {
                    e: Box::new(Node::minus((**base).clone())),
                }),
                exp: exp.clone(),
            };
            why = Some(format!(
                "Primeiro se faz a potência, depois o menos. Para o expoente pegar o −, é preciso escrever {}.",
                with.text()
            ));
        }
    }
    let n = fs.len();
    let mut shown: Vec<Option<String>> = vec![None; n];
    steps.push(Step {
        say,
        show: Some(chips(&fs, &shown, &vec![false; n])),
        why,
    });

    // O sinal de cada fator em cada caso.
    let mut fsigns: Vec<Vec<Sign>> = Vec::new();
    for c in &cs {
        let mut row = Vec::new();
        for f in &fs {
            row.push(sign(f, *c)?);
        }
        fsigns.push(row);
    }
    let depends = |i: usize| fsigns.iter().any(|row| row[i] != fsigns[0][i]);
    let label = |i: usize| -> String {
        if depends(i) {
            "±".to_string()
        } else {
            fsigns[0][i].symbol().to_string()
        }
    };

    // 2. Os fatores simples, todos de uma vez.
    let simples: Vec<usize> = (0..n).filter(|&i| simple(&fs[i]).is_some()).collect();
    if !simples.is_empty() {
        let mut parts = Vec::new();
        for (s, what) in [
            (Sign::Pos, "Positivos (sem nenhum menos)"),
            (Sign::Neg, "Negativos (um menos na frente)"),
            (Sign::Zero, "Zero"),
        ] {
            let xs: Vec<String> = simples
                .iter()
                .filter(|&&i| simple(&fs[i]) == Some(s))
                .map(|&i| {
                    if lead && i == 0 {
                        "−1 (o menos da frente)".to_string()
                    } else {
                        names[i].clone()
                    }
                })
                .collect();
            if !xs.is_empty() {
                parts.push(format!("{what}: {}.", list(&xs)));
            }
        }
        let mut marks = vec![false; n];
        for &i in &simples {
            shown[i] = Some(label(i));
            marks[i] = true;
        }
        let letters = simples.iter().any(|&i| fs[i].has_var_any());
        let powers = simples
            .iter()
            .any(|&i| fs[i].text().chars().any(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹ⁿ^".contains(c)));
        let mut what = vec!["números"];
        if letters {
            what.push("letras (positivas, como diz o enunciado)");
        }
        if powers {
            what.push("potências deles");
        }
        let what: Vec<String> = what.iter().map(|w| w.to_string()).collect();
        let why = format!(
            "Sem nenhum menos, o fator é positivo; isso vale para {}. Um menos na frente troca o sinal.",
            list(&what)
        );
        steps.push(Step {
            say: parts.join(" "),
            show: Some(chips(&fs, &shown, &marks)),
            why: Some(why),
        });
    }

    // 3. Os outros, um por passo.
    for i in (0..n).filter(|i| !simples.contains(i)) {
        let (say, why) = explain(&fs[i], &cs)?;
        let mut marks = vec![false; n];
        marks[i] = true;
        shown[i] = Some(label(i));
        steps.push(Step {
            say,
            show: Some(chips(&fs, &shown, &marks)),
            why,
        });
    }

    // 4. Contar os negativos.
    let total = answer(item)?;
    if n > 1 {
        let mut says = Vec::new();
        let mut why = None;
        for (ci, c) in cs.iter().enumerate() {
            let row = &fsigns[ci];
            let zeros: Vec<String> = (0..n)
                .filter(|&i| row[i] == Sign::Zero)
                .map(|i| names[i].clone())
                .collect();
            let negs: Vec<String> = (0..n)
                .filter(|&i| row[i] == Sign::Neg)
                .map(|i| {
                    if lead && i == 0 {
                        "−1".to_string()
                    } else {
                        names[i].clone()
                    }
                })
                .collect();
            let k = negs.len();
            let s = if !zeros.is_empty() {
                format!(
                    "Um fator é zero: {}. Qualquer produto com um fator 0 dá 0, não importa o sinal dos outros.",
                    list(&zeros)
                )
            } else if k == 0 {
                "Nenhum fator é negativo: o produto é positivo.".to_string()
            } else {
                let res = if k % 2 == 1 { Sign::Neg } else { Sign::Pos };
                if k == 1 {
                    format!(
                        "Só um fator é negativo: {}. Um negativo sozinho deixa o produto negativo.",
                        negs[0]
                    )
                } else {
                    why = Some(format!(
                        "Os negativos se cancelam de dois em dois: (−) · (−) = +. Com {k}, formam {}{}.",
                        count(k / 2, "par", "pares"),
                        if k % 2 == 1 {
                            " e sobra um negativo"
                        } else {
                            ""
                        }
                    ));
                    format!(
                        "{}: {}. {k} é {}: o produto é {}.",
                        if k == 1 {
                            "Fator negativo"
                        } else {
                            "Fatores negativos"
                        },
                        list(&negs),
                        parity_word(k % 2 == 1),
                        res.word()
                    )
                }
            };
            says.push(if cs.len() > 1 && exp_has_n(node) && (0..n).any(depends) {
                format!("Se n é {}: {}", c.word(), lower(&s))
            } else {
                s
            });
            if !(0..n).any(depends) {
                break;
            }
        }
        let marks: Vec<bool> = (0..n)
            .map(|i| fsigns.iter().any(|r| r[i] != Sign::Pos))
            .collect();
        steps.push(Step {
            say: says.join(" "),
            show: Some(chips(&fs, &shown, &marks)),
            why,
        });
    }

    // 5. A resposta.
    let say = match total {
        Answer::One(s) => format!("Resposta: {} ({}).", s.word(), s.symbol()),
        Answer::ByParity { even, odd } => format!(
            "Resposta: depende de n. {} quando n é par; {} quando n é ímpar.",
            capital(even.word()),
            odd.word()
        ),
    };
    steps.push(Step {
        say,
        show: Some(Show::Answer {
            text: total.text(),
            node: None,
        }),
        why: None,
    });
    Ok(steps)
}

fn capital(s: &str) -> String {
    let mut cs = s.chars();
    cs.next()
        .map(|c| c.to_uppercase().chain(cs).collect())
        .unwrap_or_default()
}

fn lower(s: &str) -> String {
    let mut cs = s.chars();
    cs.next()
        .map(|c| c.to_lowercase().chain(cs).collect())
        .unwrap_or_default()
}

impl Node {
    fn has_var_any(&self) -> bool {
        match self {
            Node::Num { .. } => false,
            Node::Var { .. } => true,
            Node::Neg { e } | Node::Group { e } | Node::Root { e, .. } => e.has_var_any(),
            Node::Mul { items, .. } | Node::Sum { items, .. } | Node::Eq { items } => {
                items.iter().any(|i| i.has_var_any())
            }
            Node::Pow { base, .. } => base.has_var_any(),
            Node::Frac { num, den } => num.has_var_any() || den.has_var_any(),
            Node::Gt { .. }
            | Node::Rel { .. }
            | Node::Or { .. }
            | Node::Interval { .. }
            | Node::Log { .. }
            | Node::Compose { .. }
            | Node::List { .. }
            | Node::Sub { .. }
            | Node::Bold { .. }
            | Node::Abs { .. }
            | Node::Deg { .. }
            | Node::Tuple { .. }
            | Node::Fun { .. } => true,
        }
    }
}
