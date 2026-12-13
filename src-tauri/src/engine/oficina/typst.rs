//! Leitor do pedaço de Typst que as listas usam (ESPEC-v7 §2).

use serde::Serialize;

use super::node::Node;

/// Condição escrita depois do item: `, com $n$ par`, `$n in NN$`…
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cond {
    None,
    Even,
    Odd,
    /// `n ∈ ℕ` ou `n ∈ ℤ`: os dois casos.
    Any,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// A conta do item; num enunciado com texto, a primeira conta dele.
    pub node: Node,
    pub cond: Cond,
    /// A condição como aparece na tela: "com n par", "com n ∈ ℕ".
    pub cond_text: String,
    /// O enunciado inteiro, quando mistura texto e contas: `|v| = 8, θ = 0°: determine (vₓ, vᵧ).`
    pub parts: Option<Vec<Part>>,
    /// As contas da condição que dão para ler: `x > 0` em `|x|, $x>0$`.
    pub given: Vec<Node>,
}

/// Um pedaço de um texto com contas.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "k", rename_all = "camelCase")]
pub enum Part {
    Text { t: String },
    Math { node: Node },
}

/// Um texto com `$...$`: os pedaços fora dos `$` são texto, os de dentro são contas.
pub fn parts(s: &str) -> Result<Vec<Part>, String> {
    let mut out = Vec::new();
    for (i, piece) in s.split('$').enumerate() {
        if i % 2 == 1 {
            out.push(Part::Math { node: expr(piece)? });
        } else if !piece.is_empty() {
            out.push(Part::Text { t: piece.to_string() });
        }
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Level<T> {
    pub name: String,
    pub items: Vec<T>,
}

/// Uma lista: título, frase de abertura e as partes. `T` é o item lido (lista) ou o texto cru (gabarito).
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet<T> {
    pub title: String,
    pub intro: String,
    /// A frase de abertura com as contas lidas; só texto se alguma não der para ler.
    pub intro_parts: Vec<Part>,
    /// A tabela de consulta da lista (linhas de contas, a primeira é o cabeçalho), se houver.
    pub table: Option<Vec<Vec<Node>>>,
    pub levels: Vec<Level<T>>,
}

/// As partes e os itens crus (`+ ...`) de um arquivo de lista ou de gabarito.
pub fn raw_sheet(src: &str) -> Sheet<String> {
    let mut sheet = Sheet {
        title: String::new(),
        intro: String::new(),
        intro_parts: Vec::new(),
        table: None,
        levels: Vec::new(),
    };
    // Dentro de um `#let nome(...) = grid(` de várias linhas (a lista 10), até o `)` que fecha.
    let mut in_let = false;
    for line in src.lines() {
        let t = line.trim();
        if in_let {
            in_let = t != ")";
            continue;
        }
        if t.starts_with("#let ") && t.ends_with('(') {
            in_let = true;
            continue;
        }
        if let Some(title) = t.strip_prefix("= ") {
            sheet.title = plain_title(title);
        } else if t.len() > 2 && t.starts_with('*') && t.ends_with('*') && !t.trim_matches('*').ends_with(':') {
            sheet.levels.push(Level {
                name: t.trim_matches('*').to_string(),
                items: Vec::new(),
            });
        } else if let Some(item) = t.strip_prefix("+ ") {
            if let Some(level) = sheet.levels.last_mut() {
                level.items.push(unmacro(item.trim()));
            }
        } else if !sheet.title.is_empty() && sheet.levels.is_empty() && !t.is_empty() && !t.starts_with('#') {
            // Várias linhas (as fórmulas da lista 08): uma por linha, sem o negrito dos subtítulos.
            if !sheet.intro.is_empty() {
                sheet.intro.push('\n');
            }
            sheet.intro.push_str(t.trim_matches('*'));
        }
    }
    sheet
}

/// Os enunciados da lista 10: `#enunciado([A], [B], [C])` → `A, B: C`; `#enunciado-uma([A], [B])` → `A, B`.
fn unmacro(s: &str) -> String {
    let (rest, one) = match (s.strip_prefix("#enunciado-uma("), s.strip_prefix("#enunciado(")) {
        (Some(r), _) => (r, true),
        (_, Some(r)) => (r, false),
        _ => return s.to_string(),
    };
    // Os argumentos `[...]` do primeiro nível; dentro de `$...$` os colchetes são da conta.
    let mut args = Vec::new();
    let (mut depth, mut math, mut cur) = (0, false, String::new());
    for c in rest.chars() {
        match c {
            '$' => math = !math,
            '[' if !math => {
                depth += 1;
                if depth == 1 {
                    continue;
                }
            }
            ']' if !math => {
                depth -= 1;
                if depth == 0 {
                    args.push(std::mem::take(&mut cur).trim().to_string());
                    continue;
                }
            }
            _ => {}
        }
        if depth > 0 {
            cur.push(c);
        }
    }
    match (one, args.as_slice()) {
        (true, [a, b]) => format!("{a}, {b}"),
        (false, [a, b, c]) => format!("{a}, {b}: {c}"),
        _ => s.to_string(),
    }
}

/// `Produtos notáveis #text(size: 0.6em)[(ou não!)]` → `Produtos notáveis (ou não!)`.
fn plain_title(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(i) = rest.find('#') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        match (rest.find('['), rest.find(']')) {
            (Some(a), Some(b)) if a < b => {
                out.push_str(&rest[a + 1..b]);
                rest = &rest[b + 1..];
            }
            _ => break,
        }
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lê uma lista inteira; o primeiro item que não der para ler vira erro, com a parte e a letra.
/// `mixed`: os itens são enunciados com texto e contas.
pub fn sheet(src: &str, mixed: bool) -> Result<Sheet<Item>, String> {
    let raw = raw_sheet(src);
    let mut levels = Vec::new();
    for level in raw.levels {
        let mut items = Vec::new();
        for (i, s) in level.items.iter().enumerate() {
            let it = if mixed { mixed_item(s) } else { item(s) };
            let it = it.map_err(|e| format!("{}, {}): {e}", level.name, letter(i)))?;
            items.push(it);
        }
        levels.push(Level {
            name: level.name,
            items,
        });
    }
    let intro_parts = parts(&raw.intro).unwrap_or_else(|_| {
        vec![Part::Text {
            t: raw.intro.replace('$', ""),
        }]
    });
    Ok(Sheet {
        title: raw.title,
        intro: raw.intro,
        intro_parts,
        table: table(src)?,
        levels,
    })
}

/// A tabela de `#table(...)`: o cabeçalho e as linhas de células `[$...$]`.
fn table(src: &str) -> Result<Option<Vec<Vec<Node>>>, String> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in src.lines() {
        let t = line.trim();
        if t.starts_with("table.header(") {
            inside = true;
        } else if !t.starts_with('[') {
            if inside {
                break;
            }
            continue;
        }
        let mut row = Vec::new();
        for cell in t.split("[$").skip(1) {
            let math = cell.split("$]").next().unwrap_or_default();
            row.push(expr(math)?);
        }
        rows.push(row);
    }
    Ok((!rows.is_empty()).then_some(rows))
}

/// Um enunciado com texto e contas: `$|bold(v)|=8$, $theta=0°$: determine $(v_x,v_y)$.`
pub fn mixed_item(s: &str) -> Result<Item, String> {
    let ps = parts(s)?;
    let node = ps
        .iter()
        .find_map(|p| match p {
            Part::Math { node } => Some(node.clone()),
            Part::Text { .. } => None,
        })
        .ok_or("item sem conta")?;
    Ok(Item {
        node,
        cond: Cond::None,
        cond_text: String::new(),
        parts: Some(ps),
        given: Vec::new(),
    })
}

pub fn letter(i: usize) -> char {
    (b'a' + i as u8) as char
}

/// Um item: `$...$` e o que vier depois (a condição).
pub fn item(s: &str) -> Result<Item, String> {
    let start = s.find('$').ok_or("item sem $")?;
    let len = s[start + 1..].find('$').ok_or("item sem o $ do fim")?;
    let node = expr(&s[start + 1..start + 1 + len])?;
    let rest = &s[start + len + 2..];
    let cond = if rest.contains("ímpar") {
        Cond::Odd
    } else if rest.contains("par") {
        Cond::Even
    } else if rest.contains("NN") || rest.contains("ZZ") {
        Cond::Any
    } else {
        Cond::None
    };
    let mut given = Vec::new();
    let mut shown = String::new();
    for (i, piece) in rest.split('$').enumerate() {
        match expr(piece) {
            Ok(n) if i % 2 == 1 => {
                shown.push_str(&n.text());
                given.push(n);
            }
            _ => shown.push_str(piece),
        }
    }
    let cond_text = shown
        .replace("in NN", "∈ ℕ")
        .replace("in ZZ", "∈ ℤ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_start_matches(',')
        .trim()
        .to_string();
    Ok(Item {
        node,
        cond,
        cond_text,
        parts: None,
        given,
    })
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(u64),
    Word(String),
    Sym(char),
}

fn tokens(s: &str) -> Result<Vec<Tok>, String> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let mut v: u64 = 0;
            while i < cs.len() && cs[i].is_ascii_digit() {
                v = v
                    .checked_mul(10)
                    .and_then(|v| v.checked_add(cs[i].to_digit(10).unwrap_or(0) as u64))
                    .ok_or("número grande demais")?;
                i += 1;
            }
            out.push(Tok::Num(v));
        } else if c.is_alphabetic() {
            let mut w = String::new();
            while i < cs.len() && cs[i].is_alphabetic() {
                w.push(cs[i]);
                i += 1;
            }
            out.push(Tok::Word(w));
        } else if c == '∄' {
            out.push(Tok::Word(c.to_string()));
            i += 1;
        } else if "()[]^-+/,|_=<>!°∘".contains(c) {
            out.push(Tok::Sym(c));
            i += 1;
        } else {
            return Err(format!("não sei ler '{c}'"));
        }
    }
    Ok(out)
}

/// Uma expressão em Typst, como o Typst a desenha: `a dot b/c` é `a · (b/c)`; `-2^2` é `−(2²)`.
pub fn expr(s: &str) -> Result<Node, String> {
    let mut p = Parser {
        toks: tokens(s)?,
        at: 0,
        abs: 0,
    };
    let n = p.relation()?;
    match p.peek() {
        None => Ok(n),
        Some(t) => Err(format!("sobrou {t:?}")),
    }
}

struct Parser {
    toks: Vec<Tok>,
    at: usize,
    /// Quantos `|` abertos: dentro de um módulo, o próximo `|` o fecha.
    abs: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.at).cloned();
        self.at += 1;
        t
    }

    fn sym(&self, c: char) -> bool {
        self.peek() == Some(&Tok::Sym(c))
    }

    fn expect(&mut self, c: char) -> Result<(), String> {
        if self.sym(c) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("faltou '{c}'"))
        }
    }

    /// `a = b = c`, `a > b` ou `a <= b`, `a != b`…
    /// `a = b <=> c = d`: duas relações equivalentes.
    fn relation(&mut self) -> Result<Node, String> {
        let r = self.relation1()?;
        let iff = matches!(
            (self.toks.get(self.at), self.toks.get(self.at + 1), self.toks.get(self.at + 2)),
            (Some(Tok::Sym('<')), Some(Tok::Sym('=')), Some(Tok::Sym('>')))
        );
        if !iff {
            return Ok(r);
        }
        self.at += 3;
        Ok(Node::Rel {
            items: vec![r, self.relation1()?],
            ops: vec!["⇔".into()],
        })
    }

    fn relation1(&mut self) -> Result<Node, String> {
        let first = self.sum()?;
        let op = match self.peek() {
            Some(Tok::Sym(c @ ('<' | '>' | '!'))) => *c,
            _ => '=',
        };
        if op != '=' {
            self.at += 1;
            let eq = self.sym('=');
            if eq {
                self.at += 1;
            }
            let b = self.sum()?;
            return Ok(match (op, eq) {
                ('>', false) => Node::Gt {
                    a: Box::new(first),
                    b: Box::new(b),
                },
                ('!', false) => return Err("faltou '=' depois de '!'".into()),
                _ => Node::Rel {
                    items: vec![first, b],
                    ops: vec![
                        match (op, eq) {
                            ('<', false) => "<",
                            ('<', true) => "≤",
                            ('>', _) => "≥",
                            _ => "≠",
                        }
                        .to_string(),
                    ],
                },
            });
        }
        let mut items = vec![first];
        while self.sym('=') {
            self.at += 1;
            items.push(self.sum()?);
        }
        Ok(if items.len() == 1 { items.remove(0) } else { Node::Eq { items } })
    }

    fn sum(&mut self) -> Result<Node, String> {
        let mut items = vec![self.term()?];
        let mut ops = Vec::new();
        while self.sym('+') || self.sym('-') {
            let plus = self.sym('+');
            self.at += 1;
            ops.push(if plus { "+" } else { "−" }.to_string());
            items.push(self.term()?);
        }
        Ok(if ops.is_empty() {
            items.remove(0)
        } else {
            Node::Sum { items, ops }
        })
    }

    /// O menos da frente vale para o produto inteiro que vem depois.
    fn term(&mut self) -> Result<Node, String> {
        if self.sym('-') {
            self.at += 1;
            return Ok(Node::minus(self.term()?));
        }
        self.product()
    }

    fn starts_factor(&self) -> bool {
        match self.peek() {
            Some(Tok::Num(_)) | Some(Tok::Sym('(')) => true,
            // `2|x − 1|` e `|x||y|`; dentro de um módulo, o `|` o fecha.
            Some(Tok::Sym('|')) => self.abs == 0,
            Some(Tok::Word(w)) => w != "dot" && w != "slash",
            _ => false,
        }
    }

    /// `f∘g∘h`: a composição prende mais que o produto.
    fn composed(&mut self) -> Result<Node, String> {
        let first = self.factor()?;
        if !self.sym('∘') {
            return Ok(first);
        }
        let mut items = vec![first];
        while self.sym('∘') {
            self.at += 1;
            items.push(self.factor()?);
        }
        Ok(Node::Compose { items })
    }

    fn product(&mut self) -> Result<Node, String> {
        let mut items = vec![self.composed()?];
        let mut dots = Vec::new();
        loop {
            if self.peek() == Some(&Tok::Word("dot".into())) {
                self.at += 1;
                dots.push(true);
            } else if self.starts_factor() {
                dots.push(false);
            } else {
                break;
            }
            items.push(self.composed()?);
        }
        Ok(if dots.is_empty() {
            items.remove(0)
        } else {
            Node::Mul { items, dots }
        })
    }

    /// A fração pega o que está colado à barra, dos dois lados; os parênteses em volta somem.
    fn factor(&mut self) -> Result<Node, String> {
        let a = self.power()?;
        if !self.sym('/') && self.peek() != Some(&Tok::Word("slash".into())) {
            return Ok(a);
        }
        self.at += 1;
        let b = self.power()?;
        Ok(Node::Frac {
            num: Box::new(unwrap(a)),
            den: Box::new(unwrap(b)),
        })
    }

    fn power(&mut self) -> Result<Node, String> {
        let mut base = self.primary()?;
        if self.sym('_') {
            self.at += 1;
            base = Node::Sub {
                base: Box::new(base),
                sub: Box::new(self.primary()?),
            };
        }
        if self.sym('°') {
            self.at += 1;
            base = Node::Deg { e: Box::new(base) };
        }
        if !self.sym('^') {
            return Ok(base);
        }
        self.at += 1;
        let exp = match self.next() {
            Some(Tok::Num(v)) => Node::num(v),
            Some(Tok::Word(w)) => var(&w)?,
            Some(Tok::Sym('(')) => {
                let e = self.sum()?;
                self.expect(')')?;
                e
            }
            t => return Err(format!("expoente estranho: {t:?}")),
        };
        Ok(Node::Pow {
            base: Box::new(base),
            exp: Box::new(exp),
        })
    }

    fn primary(&mut self) -> Result<Node, String> {
        match self.next() {
            Some(Tok::Num(v)) => Ok(Node::num(v)),
            Some(Tok::Sym('(')) => {
                let e = self.sum()?;
                if !self.sym(',') {
                    self.expect(')')?;
                    return Ok(Node::Group { e: Box::new(e) });
                }
                let mut items = vec![e];
                while self.sym(',') {
                    self.at += 1;
                    items.push(self.sum()?);
                }
                self.expect(')')?;
                Ok(Node::Tuple { items })
            }
            Some(Tok::Sym('[')) => {
                let a = self.sum()?;
                self.expect(',')?;
                let b = self.sum()?;
                let right = self.sym(']');
                if !right {
                    self.expect(')')?;
                } else {
                    self.at += 1;
                }
                Ok(Node::Interval {
                    a: Box::new(a),
                    b: Box::new(b),
                    left: true,
                    right,
                })
            }
            Some(Tok::Sym('|')) => {
                self.abs += 1;
                let e = self.sum()?;
                self.abs -= 1;
                self.expect('|')?;
                Ok(Node::Abs { e: Box::new(e) })
            }
            Some(Tok::Word(w)) => match w.as_str() {
                "bold" => {
                    self.expect('(')?;
                    let e = self.sum()?;
                    self.expect(')')?;
                    Ok(Node::Bold { e: Box::new(e) })
                }
                "theta" => Ok(Node::Var { v: 'θ' }),
                "RR" => Ok(Node::Var { v: 'ℝ' }),
                "pi" => Ok(Node::Var { v: 'π' }),
                "infinity" => Ok(Node::Var { v: '∞' }),
                "abs" => {
                    self.expect('(')?;
                    let e = self.sum()?;
                    self.expect(')')?;
                    Ok(Node::Abs { e: Box::new(e) })
                }
                "log" => {
                    self.expect('_')?;
                    let base = self.primary()?;
                    Ok(Node::Log {
                        base: Box::new(base),
                        arg: Box::new(self.power()?),
                    })
                }
                "cos" | "sin" | "sen" | "tan" => {
                    // `sen^2 x`: o expoente vem antes do argumento.
                    let exp = if self.sym('^') {
                        self.at += 1;
                        match self.next() {
                            Some(Tok::Num(v)) => Some(Node::num(v)),
                            t => return Err(format!("expoente estranho: {t:?}")),
                        }
                    } else {
                        None
                    };
                    let f = Node::Fun {
                        name: w.clone(),
                        arg: Box::new(self.power()?),
                    };
                    Ok(match exp {
                        Some(e) => Node::Pow {
                            base: Box::new(f),
                            exp: Box::new(e),
                        },
                        None => f,
                    })
                }
                "sqrt" | "destaque" => {
                    self.expect('(')?;
                    let e = self.sum()?;
                    self.expect(')')?;
                    Ok(if w == "sqrt" {
                        Node::Root {
                            index: 2,
                            e: Box::new(e),
                        }
                    } else {
                        e
                    })
                }
                "root" => {
                    self.expect('(')?;
                    let index = match self.next() {
                        Some(Tok::Num(k)) if (2..=9).contains(&k) => k as u32,
                        _ => return Err("índice da raiz estranho".into()),
                    };
                    self.expect(',')?;
                    let e = self.sum()?;
                    self.expect(')')?;
                    Ok(Node::Root {
                        index,
                        e: Box::new(e),
                    })
                }
                _ => var(&w),
            },
            t => Err(format!("esperava um número, uma letra ou '(': {t:?}")),
        }
    }
}

fn var(w: &str) -> Result<Node, String> {
    let mut cs = w.chars();
    match (cs.next(), cs.next()) {
        (Some(v), None) => Ok(Node::Var { v }),
        _ => Err(format!("não sei ler '{w}'")),
    }
}

fn unwrap(n: Node) -> Node {
    match n {
        Node::Group { e } => *e,
        n => n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minus_in_front_takes_the_whole_power() {
        assert_eq!(expr("-2^2").unwrap().text(), "−2²");
        assert!(matches!(expr("-2^2").unwrap(), Node::Neg { .. }));
        assert!(matches!(expr("(-2)^2").unwrap(), Node::Pow { .. }));
    }

    #[test]
    fn products_keep_how_they_were_written() {
        assert_eq!(expr("(-3) dot 5").unwrap().text(), "(−3) · 5");
        assert_eq!(expr("-5a^2b").unwrap().text(), "−5a²b");
        assert_eq!(
            expr("(-r)^(2 n + 1) dot s^(3 n)").unwrap().text(),
            "(−r)²ⁿ⁺¹ · s³ⁿ"
        );
        assert_eq!(
            expr("(-1)^(n^2 + n + 1)").unwrap().text(),
            "(−1)^(n² + n + 1)"
        );
    }

    #[test]
    fn fractions_follow_typst() {
        // `a dot b/c` é `a · (b/c)`; os parênteses dos lados da barra somem.
        assert_eq!(
            expr("18m^4 dot n^3/(-6m^2n)").unwrap().text(),
            "18m⁴ · n³/(−6m²n)"
        );
        assert_eq!(
            expr("destaque((12x^3)/(3x))").unwrap().text(),
            "(12x³)/(3x)"
        );
        assert_eq!(expr("root(3, -8a^6b^3)").unwrap().text(), "∛(−8a⁶b³)");
        assert_eq!(expr("7a^2 - (-3a^2)").unwrap().text(), "7a² − (−3a²)");
    }

    #[test]
    fn conditions_are_read() {
        let i = item("$(-x)^n$, com $x > 0$ e $n$ ímpar").unwrap();
        assert_eq!(i.cond, Cond::Odd);
        assert_eq!(i.cond_text, "com x > 0 e n ímpar");
        assert_eq!(item("$(-1)^n$, com $n$ par").unwrap().cond, Cond::Even);
        let i = item("$(-a)^(2 n)$, com  $n in NN$").unwrap();
        assert_eq!((i.cond, i.cond_text.as_str()), (Cond::Any, "com n ∈ ℕ"));
        assert_eq!(item("$x^2 dot x$").unwrap().cond, Cond::None);
    }

    #[test]
    fn vectors_are_read() {
        assert_eq!(expr("|bold(v)|=6sqrt(2)").unwrap().text(), "|v| = 6√2");
        assert_eq!(expr("(v_x,v_y)=(5,5sqrt(3))").unwrap().text(), "(vₓ, vᵧ) = (5, 5√3)");
        assert_eq!(expr("v_x=|bold(v)| cos theta").unwrap().text(), "vₓ = |v| cos θ");
        assert_eq!(expr("tan 30°").unwrap().text(), "tan 30°");
        assert_eq!(expr("v_y>0").unwrap().text(), "vᵧ > 0");
        assert_eq!(expr("v_x-v_y").unwrap().text(), "vₓ − vᵧ");
        assert_eq!(expr("sqrt(3) slash 2").unwrap().text(), "√3/2");
        let i = mixed_item("$theta=30°$, $v_x=6sqrt(3)$: determine $|bold(v)|$.").unwrap();
        assert_eq!(i.parts.unwrap().len(), 6);
    }

    #[test]
    fn absolute_values_are_read() {
        assert_eq!(expr("2|x-1|=6").unwrap().text(), "2|x − 1| = 6");
        assert_eq!(expr("|x||y|").unwrap().text(), "|x||y|");
        assert_eq!(expr("|x-y|<=|x|+|y|").unwrap().text(), "|x − y| ≤ |x| + |y|");
        assert_eq!(expr("|x| >= 5").unwrap().text(), "|x| ≥ 5");
        assert_eq!(expr("x != -1").unwrap().text(), "x ≠ −1");
        let i = item("$|2x-1|$, $2x-1<0$").unwrap();
        assert_eq!(i.cond_text, "2x − 1 < 0");
        assert_eq!(i.given.len(), 1);
        assert_eq!(item("$|x|=x$, $x<0$?").unwrap().cond_text, "x < 0?");
        assert_eq!(parts("Resolva em $RR$.").unwrap()[1], Part::Math { node: Node::Var { v: 'ℝ' } });
    }

    #[test]
    fn unknown_words_are_refused() {
        assert!(expr("ab").is_err());
        assert!(expr("2 % 3").is_err());
    }
}
