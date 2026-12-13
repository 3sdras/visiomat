//! A árvore de uma expressão das listas (ESPEC-v7 §2): o que o Typst desenha, sem simplificar nada.

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "k", rename_all = "camelCase")]
pub enum Node {
    Num {
        v: u64,
    },
    /// Uma letra.
    Var {
        v: char,
    },
    /// O menos da frente: `-2^2` é `−(2²)`.
    Neg {
        e: Box<Node>,
    },
    /// Parênteses escritos.
    Group {
        e: Box<Node>,
    },
    /// `dots[i]`: há um `·` escrito antes de `items[i + 1]`; sem ele, os fatores ficam colados (`5a²b`).
    Mul {
        items: Vec<Node>,
        dots: Vec<bool>,
    },
    /// `ops[i]` ("+" ou "−") fica antes de `items[i + 1]`.
    Sum {
        items: Vec<Node>,
        ops: Vec<String>,
    },
    Pow {
        base: Box<Node>,
        exp: Box<Node>,
    },
    Frac {
        num: Box<Node>,
        den: Box<Node>,
    },
    /// `index`: 2 é a raiz quadrada.
    Root {
        index: u32,
        e: Box<Node>,
    },
    /// Uma cadeia de igualdades nos passos: `(2x)² = 4x²`.
    Eq {
        items: Vec<Node>,
    },
    /// `a > b`.
    Gt {
        a: Box<Node>,
        b: Box<Node>,
    },
    /// Uma cadeia de comparações: `−3 < x < 3`, `x ≠ 1`; `ops[i]` fica antes de `items[i + 1]`.
    Rel {
        items: Vec<Node>,
        ops: Vec<String>,
    },
    /// Alternativas: `x = −4 ou x = 4`.
    Or {
        items: Vec<Node>,
    },
    /// Composição: `f∘g`.
    Compose {
        items: Vec<Node>,
    },
    /// Várias contas lado a lado: `x ≠ −2 e x ≠ 2`, `√(x + 4), x ≥ −4`.
    List {
        items: Vec<Node>,
        sep: String,
    },
    /// Logaritmo: `log₂ 8`, `log₂(x − 1)`.
    Log {
        base: Box<Node>,
        arg: Box<Node>,
    },
    /// Intervalo: `[0, 2π]`; `left`/`right` dizem se a ponta entra.
    Interval {
        a: Box<Node>,
        b: Box<Node>,
        left: bool,
        right: bool,
    },
    /// Índice: `vₓ`.
    Sub {
        base: Box<Node>,
        sub: Box<Node>,
    },
    /// Negrito: o vetor `v`.
    Bold {
        e: Box<Node>,
    },
    /// Módulo: `|v|`.
    Abs {
        e: Box<Node>,
    },
    /// Graus: `30°`.
    Deg {
        e: Box<Node>,
    },
    /// Par ordenado: `(vₓ, vᵧ)`.
    Tuple {
        items: Vec<Node>,
    },
    /// `cos θ`, `tan 30°`.
    Fun {
        name: String,
        arg: Box<Node>,
    },
}

impl Node {
    pub fn num(v: u64) -> Node {
        Node::Num { v }
    }

    pub fn minus(e: Node) -> Node {
        Node::Neg { e: Box::new(e) }
    }

    /// Sem os parênteses de fora.
    /// `sen x` ou `sen²x`: entre dois fatores assim vai um espaço.
    pub fn is_fun(&self) -> bool {
        match self {
            Node::Fun { .. } | Node::Log { .. } => true,
            Node::Pow { base, .. } => matches!(**base, Node::Fun { .. }),
            _ => false,
        }
    }

    pub fn inner(&self) -> &Node {
        match self {
            Node::Group { e } => e.inner(),
            n => n,
        }
    }

    pub fn has_var(&self, c: char) -> bool {
        match self {
            Node::Num { .. } => false,
            Node::Var { v } => *v == c,
            Node::Neg { e }
            | Node::Group { e }
            | Node::Root { e, .. }
            | Node::Bold { e }
            | Node::Abs { e }
            | Node::Deg { e } => e.has_var(c),
            Node::Mul { items, .. }
            | Node::Sum { items, .. }
            | Node::Eq { items }
            | Node::Tuple { items }
            | Node::Rel { items, .. }
            | Node::Or { items } => items.iter().any(|i| i.has_var(c)),
            Node::Gt { a, b } | Node::Interval { a, b, .. } => a.has_var(c) || b.has_var(c),
            Node::Log { base, arg } => base.has_var(c) || arg.has_var(c),
            Node::Compose { items } | Node::List { items, .. } => items.iter().any(|i| i.has_var(c)),
            Node::Sub { base, sub } => base.has_var(c) || sub.has_var(c),
            Node::Fun { arg, .. } => arg.has_var(c),
            Node::Pow { base, exp } => base.has_var(c) || exp.has_var(c),
            Node::Frac { num, den } => num.has_var(c) || den.has_var(c),
        }
    }

    /// Texto corrido, para as frases dos passos: `(−2)³`, `(−ab)³`, `2n + 1`.
    pub fn text(&self) -> String {
        match self {
            Node::Num { v } => v.to_string(),
            Node::Var { v } => v.to_string(),
            Node::Neg { e } => format!("−{}", e.text()),
            Node::Group { e } => format!("({})", e.text()),
            Node::Mul { items, dots } => {
                let mut s = items[0].text();
                for (i, item) in items[1..].iter().enumerate() {
                    if dots[i] {
                        s.push_str(" · ");
                    } else if item.is_fun() && !s.ends_with(')') {
                        s.push(' ');
                    }
                    s.push_str(&item.text());
                }
                s
            }
            Node::Sum { items, ops } => {
                let mut s = items[0].text();
                for (op, item) in ops.iter().zip(&items[1..]) {
                    s.push_str(&format!(" {op} {}", item.text()));
                }
                s
            }
            Node::Pow { base, exp } if matches!(**base, Node::Fun { .. }) => match &**base {
                // `sen²x`: o expoente vai no nome da função.
                Node::Fun { name, arg } => {
                    let pw = Node::Pow {
                        base: Box::new(Node::Var { v: 'f' }),
                        exp: exp.clone(),
                    }
                    .text();
                    let sup = pw.trim_start_matches('f');
                    let sep = if matches!(**arg, Node::Group { .. }) { "" } else { " " };
                    format!("{name}{sup}{sep}{}", arg.text())
                }
                _ => String::new(),
            },
            Node::Pow { base, exp } => {
                let e = exp.text();
                match e
                    .replace(' ', "")
                    .chars()
                    .map(superscript)
                    .collect::<Option<String>>()
                {
                    Some(sup) => format!("{}{sup}", base.text()),
                    None => format!("{}^({e})", base.text()),
                }
            }
            Node::Frac { num, den } => format!("{}/{}", wrap(num), wrap(den)),
            Node::Eq { items } => items.iter().map(|i| i.text()).collect::<Vec<_>>().join(" = "),
            Node::Gt { a, b } => format!("{} > {}", a.text(), b.text()),
            Node::Rel { items, ops } => {
                let mut s = items[0].text();
                for (op, item) in ops.iter().zip(&items[1..]) {
                    s.push_str(&format!(" {op} {}", item.text()));
                }
                s
            }
            Node::Or { items } => items.iter().map(|i| i.text()).collect::<Vec<_>>().join(" ou "),
            Node::Interval { a, b, left, right } => format!(
                "{}{}, {}{}",
                if *left { "[" } else { "(" },
                a.text(),
                b.text(),
                if *right { "]" } else { ")" }
            ),
            Node::Sub { base, sub } => match sub.text().as_str() {
                "x" => format!("{}ₓ", base.text()),
                "y" => format!("{}ᵧ", base.text()),
                t => format!("{}_{t}", base.text()),
            },
            Node::Bold { e } => e.text(),
            Node::Abs { e } => format!("|{}|", e.text()),
            Node::Deg { e } => format!("{}°", e.text()),
            Node::Tuple { items } => format!(
                "({})",
                items.iter().map(|i| i.text()).collect::<Vec<_>>().join(", ")
            ),
            Node::Compose { items } => items.iter().map(|i| i.text()).collect::<Vec<_>>().join("∘"),
            Node::List { items, sep } => items.iter().map(|i| i.text()).collect::<Vec<_>>().join(sep),
            Node::Log { base, arg } => {
                let b: String = base
                    .text()
                    .chars()
                    .map(|c| match c {
                        '0'..='9' => char::from_u32(0x2080 + c.to_digit(10).unwrap_or(0)).unwrap_or(c),
                        'a' => 'ₐ',
                        c => c,
                    })
                    .collect();
                let sep = if matches!(**arg, Node::Group { .. }) { "" } else { " " };
                format!("log{b}{sep}{}", arg.text())
            }
            Node::Fun { name, arg } => match **arg {
                Node::Group { .. } => format!("{name}{}", arg.text()),
                _ => format!("{name} {}", arg.text()),
            },
            Node::Root { index, e } => {
                let sign = match index {
                    2 => "√".to_string(),
                    3 => "∛".to_string(),
                    4 => "∜".to_string(),
                    k => format!("{k}√"),
                };
                match **e {
                    Node::Num { .. } | Node::Var { .. } => format!("{sign}{}", e.text()),
                    _ => format!("{sign}({})", e.text()),
                }
            }
        }
    }
}

fn wrap(n: &Node) -> String {
    match n {
        Node::Num { .. }
        | Node::Var { .. }
        | Node::Group { .. }
        | Node::Pow { .. }
        | Node::Root { .. }
        | Node::Sub { .. }
        | Node::Abs { .. }
        | Node::Bold { .. }
        | Node::Deg { .. }
        | Node::Tuple { .. } => n.text(),
        _ => format!("({})", n.text()),
    }
}

fn superscript(c: char) -> Option<char> {
    Some(match c {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        '9' => '⁹',
        '+' => '⁺',
        '−' => '⁻',
        '(' => '⁽',
        ')' => '⁾',
        'n' => 'ⁿ',
        'x' => 'ˣ',
        'y' => 'ʸ',
        _ => return None,
    })
}
