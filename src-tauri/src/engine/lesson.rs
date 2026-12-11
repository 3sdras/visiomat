//! Modo Por quê? (ESPEC-v4): uma aula por tema. O Rust decide cada etapa — a legenda e o desenho
//! inteiro (inteiros, cortes, tons, números, chaves); o front só anima de uma etapa para a outra.

use serde::Serialize;

use super::ops::{MAX_PARTS, piece_name};
use super::q::Q;

const ERR_RANGE: &str = "use frações entre um pedaço e 3 inteiros";
const ERR_WHOLE: &str = "divida por um inteiro de 2 a 10";
const ERR_LCD: &str = "o denominador comum passa de 24";
const ERR_SIGNS: &str = "use números de −1 a −5";
const ERR_DECIMAL: &str = "use um decimal de 0,1 a 1,5";
/// Maior número do tema menos com menos; maior decimal (em décimos) do tema 0,7² (ESPEC-v4 §7).
const MAX_SIGNED: u32 = 5;
const MAX_TENTHS: u32 = 15;
/// Maior denominador e quantos inteiros cabem num número (ESPEC-v4 §4).
const MAX_DEN: u8 = 10;
const MAX_WHOLES: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    FractionOfFraction,
    DivideByWhole,
    DivideByFraction,
    /// (−a) × (−b) (ESPEC-v4 §7.1).
    MinusTimesMinus,
    /// (a/10)² (ESPEC-v4 §7.2).
    DecimalSquare,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Lesson {
    pub title: String,
    pub steps: Vec<LessonStep>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LessonStep {
    pub caption: String,
    pub picture: Picture,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Picture {
    pub units: Vec<Unit>,
    pub braces: Vec<Brace>,
}

/// Um inteiro na posição (x, y) da grade de inteiros; `cells` e `numbers` linha a linha.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Unit {
    pub x: u32,
    pub y: u32,
    pub strip: bool,
    pub cols: u8,
    pub rows: u8,
    pub cells: Vec<Tone>,
    /// 0: sem número.
    pub numbers: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    Empty,
    /// O primeiro número.
    A,
    /// O segundo número; `B2` alterna com `B` nas cópias seguidas.
    B,
    B2,
    /// As duas coisas: o produto.
    Both,
    /// Parte de uma cópia.
    Part,
    /// Um positivo e um negativo (menos com menos), nas cores dos glóbulos.
    Pos,
    Neg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    X,
    Y,
}

/// Chave com texto sobre as colunas (`X`, na linha de inteiros `line`) ou as linhas (`Y`, na coluna
/// de inteiros `line`) `from..to`, contadas através dos inteiros; `after`: embaixo ou à direita.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Brace {
    pub axis: Axis,
    pub line: u32,
    pub from: u32,
    pub to: u32,
    pub after: bool,
    pub text: String,
}

/// Fração como digitada, sem simplificar: `3/4`, `6/4`, `3`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frac {
    pub n: u32,
    pub d: u8,
}

impl Frac {
    fn text(self) -> String {
        if self.d == 1 {
            self.n.to_string()
        } else {
            format!("{}/{}", self.n, self.d)
        }
    }

    /// Quantos inteiros o desenho pede.
    fn wholes(self) -> u32 {
        self.n.div_ceil(u32::from(self.d))
    }

    #[cfg(test)]
    fn value(self) -> Q {
        Q::new(i64::from(self.n), u64::from(self.d))
    }
}

pub fn build(topic: Topic, a: Frac, b: Frac) -> Result<Lesson, String> {
    match topic {
        Topic::FractionOfFraction => {
            check(a, 2)?;
            check(b, 2)?;
            Ok(area(a, b, false))
        }
        Topic::DivideByWhole => {
            check(a, 2)?;
            if b.d != 1 || !(2..=u32::from(MAX_DEN)).contains(&b.n) {
                return Err(ERR_WHOLE.into());
            }
            Ok(area(a, Frac { n: 1, d: b.n as u8 }, true))
        }
        Topic::DivideByFraction => {
            check(a, 1)?;
            check(b, 1)?;
            strips(a, b)
        }
        Topic::MinusTimesMinus => {
            let ok = |f: Frac| f.d == 1 && (1..=MAX_SIGNED).contains(&f.n);
            if !ok(a) || !ok(b) {
                return Err(ERR_SIGNS.into());
            }
            Ok(signs(a.n, b.n))
        }
        Topic::DecimalSquare => {
            if a.d != 10 || !(1..=MAX_TENTHS).contains(&a.n) {
                return Err(ERR_DECIMAL.into());
            }
            Ok(decimal_square(a.n))
        }
    }
}

/// Menos com menos (ESPEC-v4 §7.1), como o × da cena: ser negativo é uma propriedade de cada item
/// (vermelho) e o sinal de menos a inverte, como a tecla ±. Cada cópia de −n é uma faixa de n.
fn signs(n: u32, m: u32) -> Lesson {
    let row = |copies: u32, tone: Tone| -> Vec<Unit> {
        (0..copies)
            .map(|x| Unit {
                x,
                y: 0,
                strip: true,
                cols: n as u8,
                rows: 1,
                cells: vec![tone; n as usize],
                numbers: vec![0; n as usize],
            })
            .collect()
    };
    let brace = |from: u32, to: u32, after: bool, text: String| Brace {
        axis: Axis::X,
        line: 0,
        from,
        to,
        after,
        text,
    };
    let copies = |text: String| -> Vec<Brace> {
        (0..m).map(|k| brace(k * n, (k + 1) * n, false, text.clone())).collect()
    };
    let nm = n * m;
    let reds = if n == 1 { "1 vermelho".to_string() } else { format!("{n} vermelhos") };
    let times = if m == 1 { "1 vez".to_string() } else { format!("{m} vezes") };
    let title = format!("−{n} × (−{m})");
    let mut steps = Vec::new();

    steps.push(LessonStep {
        caption: format!(
            "Ser negativo é uma propriedade do número: aqui, vermelho é negativo e azul é positivo. −{n} são {reds}."
        ),
        picture: Picture {
            units: row(1, Tone::Neg),
            braces: vec![brace(0, n, false, format!("−{n}"))],
        },
    });
    steps.push(LessonStep {
        caption: format!("O sinal de menos inverte essa propriedade, como a tecla ±: −(−{n}) = {n}."),
        picture: Picture {
            units: row(1, Tone::Pos),
            braces: vec![brace(0, n, false, format!("−(−{n}) = {n}"))],
        },
    });
    steps.push(LessonStep {
        caption: format!("−{n} × {m} é juntar {times} −{n}: dá −{nm}."),
        picture: Picture {
            units: row(m, Tone::Neg),
            braces: [copies(format!("−{n}")), vec![brace(0, nm, true, format!("−{nm}"))]].concat(),
        },
    });
    steps.push(LessonStep {
        caption: format!("Em {title}, o sinal de menos do −{m} inverte as cópias: cada vermelho vira azul."),
        picture: Picture {
            units: row(m, Tone::Pos),
            braces: copies(format!("−(−{n})")),
        },
    });
    steps.push(LessonStep {
        caption: format!(
            "{title} = +{nm}: a propriedade foi invertida duas vezes, e inverter duas vezes volta ao positivo. Menos com menos dá mais."
        ),
        picture: Picture {
            units: row(m, Tone::Pos),
            braces: [copies(format!("+{n}")), vec![brace(0, nm, true, format!("+{nm}"))]].concat(),
        },
    });
    Lesson { title, steps }
}

/// 0,7² (ESPEC-v4 §7.2): o inteiro em 10 × 10; o decimal são k colunas da primeira linha de
/// inteiros; o quadrado, k colunas por k linhas, cada quadradinho 0,01.
fn decimal_square(k: u32) -> Lesson {
    let x = decimal(k, 1);
    let sq = k * k;
    let wholes = k.div_ceil(10);
    let brace_x = Brace {
        axis: Axis::X,
        line: 0,
        from: 0,
        to: k,
        after: false,
        text: x.clone(),
    };
    let brace_y = Brace {
        axis: Axis::Y,
        line: 0,
        from: 0,
        to: k,
        after: false,
        text: x.clone(),
    };
    // O decimal: k colunas do primeiro inteiro de altura; o quadrado: k colunas por k linhas.
    let tone = |c: u32, r: u32| match (c < k, r < k, r < 10) {
        (false, ..) => Tone::Empty,
        (true, true, _) => Tone::Both,
        (true, false, true) => Tone::A,
        (true, false, false) => Tone::Empty,
    };
    let first = |c: u32, _: u32| if c < k { Tone::A } else { Tone::Empty };
    let none = |_: u32, _: u32| 0;
    let product = |c: u32, r: u32| if c < k && r < k { r * k + c + 1 } else { 0 };
    let title = format!("{x}²");
    let mut steps = Vec::new();

    let caption = if k <= 10 {
        format!("{x} são {}: o inteiro é um quadrado cortado em 10 colunas; pintamos {k}.", count(k, 10))
    } else {
        format!("{x} são {}: cada inteiro é um quadrado cortado em 10 colunas; pintamos {k}, mais de um inteiro.", count(k, 10))
    };
    steps.push(LessonStep {
        caption,
        picture: Picture {
            units: squares(wholes, 1, 10, 1, first, none),
            braces: vec![brace_x.clone()],
        },
    });

    let more = if k > 10 { " (passa de um inteiro: entra mais um quadrado embaixo)" } else { "" };
    steps.push(LessonStep {
        caption: format!(
            "{title} = {x} × {x}: pegamos {x} do que está pintado. Cortamos também em 10 linhas e ficamos com {k}{more}."
        ),
        picture: Picture {
            units: squares(wholes, wholes, 10, 10, tone, none),
            braces: vec![brace_x.clone(), brace_y.clone()],
        },
    });

    steps.push(LessonStep {
        caption: format!(
            "O inteiro ficou com 10 × 10 = 100 quadradinhos: cada um é 1/100 = 0,01. Os verdes são {k} × {k} = {sq}."
        ),
        picture: Picture {
            units: squares(wholes, wholes, 10, 10, tone, product),
            braces: vec![brace_x.clone(), brace_y.clone()],
        },
    });

    let result = decimal(sq, 2);
    let caption = match k.cmp(&10) {
        std::cmp::Ordering::Less => format!(
            "{title} = {sq}/100 = {result}. {x} era toda a parte pintada ({} quadradinhos); {title} é só {x} dela: multiplicar por menos que 1 diminui.",
            10 * k
        ),
        std::cmp::Ordering::Equal => format!("{title} = 100/100 = 1: multiplicar por 1 não muda nada."),
        std::cmp::Ordering::Greater => format!(
            "{title} = {sq}/100 = {result}. {x} são {} quadradinhos; {title} pega mais de um inteiro de altura: multiplicar por mais que 1 aumenta.",
            10 * k
        ),
    };
    steps.push(LessonStep {
        caption,
        picture: Picture {
            units: squares(wholes, wholes, 10, 10, tone, product),
            braces: vec![brace_x, brace_y],
        },
    });
    Lesson { title, steps }
}

/// `n` com `places` casas, vírgula e sem zeros à direita: 7, 1 → `0,7`; 49, 2 → `0,49`; 100, 2 → `1`.
fn decimal(n: u32, places: u32) -> String {
    let unit = 10u32.pow(places);
    let (int, frac) = (n / unit, n % unit);
    if frac == 0 {
        return int.to_string();
    }
    let digits = format!("{frac:0width$}", width = places as usize);
    format!("{int},{}", digits.trim_end_matches('0'))
}

fn check(f: Frac, min_den: u8) -> Result<(), String> {
    if !(min_den..=MAX_DEN).contains(&f.d) {
        return Err(format!("use denominadores de {min_den} a {MAX_DEN}"));
    }
    if f.n == 0 || f.n > MAX_WHOLES * u32::from(f.d) {
        return Err(ERR_RANGE.into());
    }
    Ok(())
}

/// Retângulo (ESPEC-v4 §4.1 e §4.2): colunas do primeiro número, linhas do segundo. `divide`:
/// `a ÷ k`, com `b` = 1/k.
fn area(a: Frac, b: Frac, divide: bool) -> Lesson {
    let (n, p, m, q) = (a.n, u32::from(a.d), b.n, u32::from(b.d));
    let (nm, pq) = (n * m, p * q);
    let (ux, uy) = (a.wholes(), b.wholes());
    let brace_a = Brace {
        axis: Axis::X,
        line: 0,
        from: 0,
        to: n,
        after: false,
        text: a.text(),
    };
    let brace_b = |rows: u32, text: String| Brace {
        axis: Axis::Y,
        line: 0,
        from: 0,
        to: rows,
        after: false,
        text,
    };
    // Colunas do primeiro número; das linhas tomadas, o produto.
    let taken = |rows: u32| {
        move |c: u32, r: u32| match (c < n, r < rows) {
            (false, _) => Tone::Empty,
            (true, true) => Tone::Both,
            (true, false) => Tone::A,
        }
    };
    let none = |_: u32, _: u32| 0;
    let one = format!("1/{q}");
    let mut steps = Vec::new();

    let caption = if n <= p {
        format!("{}: o inteiro é um quadrado; cortamos em {p} colunas e pintamos {n}.", a.text())
    } else {
        format!(
            "{}: cada inteiro é um quadrado cortado em {p} colunas; pintamos {n}, mais de um inteiro.",
            a.text()
        )
    };
    let first = |c: u32, _: u32| if c < n { Tone::A } else { Tone::Empty };
    steps.push(LessonStep {
        caption,
        picture: Picture {
            units: squares(ux, 1, a.d, 1, first, none),
            braces: vec![brace_a.clone()],
        },
    });

    // p colunas por q linhas: só com p = q as partes são quadradinhos.
    let piece = |k: u32| pieces_text(k, p == q);
    let row = piece(n);
    let caption = if divide {
        format!("÷ {q}: cortamos em {q} linhas iguais e ficamos com uma: {row}.")
    } else {
        format!(
            "Para pegar 1/{q} de {}, cortamos em {q} linhas e ficamos com uma: {row}.",
            a.text()
        )
    };
    let picture = Picture {
        units: squares(ux, 1, a.d, b.d, taken(1), none),
        braces: vec![brace_a.clone(), brace_b(1, one.clone())],
    };
    steps.push(LessonStep { caption, picture });

    let caption = format!(
        "Quanto vale cada {}? O inteiro ficou com {p} × {q} = {pq}: cada um é 1/{pq}.",
        if p == q { "quadradinho" } else { "retângulo pequeno" }
    );
    let whole = |c: u32, r: u32| if c < p && r < q { r * p + c + 1 } else { 0 };
    let picture = Picture {
        units: squares(ux, 1, a.d, b.d, taken(1), whole),
        braces: vec![brace_a.clone(), brace_b(1, one.clone())],
    };
    steps.push(LessonStep { caption, picture });

    let product = |c: u32, r: u32| if c < n && r < m { r * n + c + 1 } else { 0 };
    let braces = vec![brace_a, brace_b(m, if divide { one } else { b.text() })];
    if m > 1 {
        let caption = if m <= q {
            format!("{} são {m} linhas dessas: {n} × {m} = {}.", b.text(), piece(nm))
        } else {
            let more = if uy > 2 { "entram mais quadrados" } else { "entra mais um quadrado" };
            format!(
                "{} são {m} linhas dessas; passa de um inteiro, então {more} embaixo: {n} × {m} = {}.",
                b.text(),
                piece(nm)
            )
        };
        let picture = Picture {
            units: squares(ux, uy, a.d, b.d, taken(m), none),
            braces: braces.clone(),
        };
        steps.push(LessonStep { caption, picture });
    }

    let (title, caption) = if divide {
        (
            format!("{} ÷ {q}", a.text()),
            format!(
                "{} ÷ {q} = {nm}/{pq}: dividir por {q} é o mesmo que pegar 1/{q}.",
                a.text()
            ),
        )
    } else {
        let t = format!("{} × {}", a.text(), b.text());
        let c = format!("Em cima, {n} × {m} = {nm}; embaixo, {p} × {q} = {pq}: {t} = {nm}/{pq}.");
        (t, c)
    };
    let picture = Picture {
        units: squares(ux, uy, a.d, b.d, taken(m), product),
        braces,
    };
    steps.push(LessonStep { caption, picture });
    Lesson { title, steps }
}

/// Faixas (ESPEC-v4 §4.3): o dividendo em cima, o divisor embaixo, medidos em pedaços de 1/d.
fn strips(a: Frac, b: Frac) -> Result<Lesson, String> {
    let (n, p, m, q) = (a.n, u32::from(a.d), b.n, u32::from(b.d));
    let d = p * q / gcd(p, q);
    if d > u32::from(MAX_PARTS) {
        return Err(ERR_LCD.into());
    }
    let (big_n, big_m) = (n * d / p, m * d / q);
    let (fits, rest) = (big_n / big_m, big_n % big_m);
    let wholes = a.wholes().max(b.wholes());
    let row = |y: u32, cols: u32, tone: &dyn Fn(u32) -> Tone| -> Vec<Unit> {
        (0..wholes)
            .map(|x| Unit {
                x,
                y,
                strip: true,
                cols: cols as u8,
                rows: 1,
                cells: (0..cols).map(|c| tone(x * cols + c)).collect(),
                numbers: vec![0; cols as usize],
            })
            .collect()
    };
    let brace = |y: u32, from: u32, to: u32, text: String| Brace {
        axis: Axis::X,
        line: y,
        from,
        to,
        after: y == 1,
        text,
    };
    let upto = |k: u32, tone: Tone| move |c: u32| if c < k { tone } else { Tone::Empty };
    let mut steps = Vec::new();

    let caption = if p == 1 {
        format!("{}: cada faixa é um inteiro; pintamos {n}.", a.text())
    } else {
        format!("{}: cada faixa é um inteiro, cortado em {p}; pintamos {n}.", a.text())
    };
    let top = row(0, p, &upto(n, Tone::A));
    let brace_a = brace(0, 0, n, a.text());
    steps.push(LessonStep {
        caption,
        picture: Picture {
            units: top.clone(),
            braces: vec![brace_a.clone()],
        },
    });

    let caption = format!("÷ {} pergunta: quantas vezes {} cabe em {}?", b.text(), b.text(), a.text());
    let units = [top, row(1, q, &upto(m, Tone::B))].concat();
    let braces = vec![brace_a.clone(), brace(1, 0, m, b.text())];
    steps.push(LessonStep {
        caption,
        picture: Picture { units, braces },
    });

    let top = row(0, d, &upto(big_n, Tone::A));
    let brace_a = if p == d {
        brace_a
    } else {
        brace(0, 0, big_n, format!("{} = {big_n}/{d}", a.text()))
    };
    if p != d || q != d {
        let caption = format!(
            "Para comparar, cortamos as duas faixas em {}: {} são {}; {} são {}.",
            piece_name(d as u8),
            a.text(),
            count(big_n, d),
            b.text(),
            count(big_m, d)
        );
        let text = if q == d {
            b.text()
        } else {
            format!("{} = {big_m}/{d}", b.text())
        };
        let units = [top.clone(), row(1, d, &upto(big_m, Tone::B))].concat();
        let braces = vec![brace_a.clone(), brace(1, 0, big_m, text)];
        steps.push(LessonStep {
            caption,
            picture: Picture { units, braces },
        });
    }

    // Cópias do divisor ao longo do dividendo; a última, incompleta, é parte de uma cópia.
    let copies = |c: u32| match (c < big_n, c / big_m) {
        (false, _) => Tone::Empty,
        (true, k) if k >= fits => Tone::Part,
        (true, k) if k % 2 == 0 => Tone::B,
        (true, _) => Tone::B2,
    };
    let mut braces = vec![brace_a];
    braces.extend((0..fits).map(|k| brace(1, k * big_m, (k + 1) * big_m, (k + 1).to_string())));
    if rest > 0 {
        braces.push(brace(1, fits * big_m, big_n, format!("{rest}/{big_m}")));
    }
    let picture = Picture {
        units: [top, row(1, d, &copies)].concat(),
        braces,
    };
    let times = |k: u32| if k == 1 { "1 vez".to_string() } else { format!("{k} vezes") };
    let caption = if rest == 0 {
        format!("{} cabe {} em {}, sem sobrar nada.", b.text(), times(fits), a.text())
    } else if fits > 0 {
        let left = if rest == 1 { "sobra" } else { "sobram" };
        format!(
            "{} cabe {} e {left} {}: {rest} de {big_m} pedaços de {}, ou seja, {rest}/{big_m} de vez.",
            b.text(),
            times(fits),
            count(rest, d),
            b.text()
        )
    } else {
        format!(
            "{} não cabe nem uma vez: {} é {big_n} de {big_m} pedaços de {}, ou seja, {big_n}/{big_m} de vez.",
            b.text(),
            a.text(),
            b.text()
        )
    };
    steps.push(LessonStep {
        caption,
        picture: picture.clone(),
    });

    let title = format!("{} ÷ {}", a.text(), b.text());
    let result = Q::new(i64::from(big_n), u64::from(big_m));
    let caption = format!("{title} = {big_n} ÷ {big_m} = {result}: o mesmo que {} × {q}/{m}.", a.text());
    steps.push(LessonStep { caption, picture });
    Ok(Lesson { title, steps })
}

/// `ux` × `uy` quadrados; `tone` e `number` recebem coluna e linha contadas através dos inteiros.
fn squares(
    ux: u32,
    uy: u32,
    cols: u8,
    rows: u8,
    tone: impl Fn(u32, u32) -> Tone,
    number: impl Fn(u32, u32) -> u32,
) -> Vec<Unit> {
    let (w, h) = (u32::from(cols), u32::from(rows));
    let mut units = Vec::new();
    for y in 0..uy {
        for x in 0..ux {
            let at = |i: u32| (x * w + i % w, y * h + i / w);
            units.push(Unit {
                x,
                y,
                strip: false,
                cols,
                rows,
                cells: (0..w * h).map(at).map(|(c, r)| tone(c, r)).collect(),
                numbers: (0..w * h).map(at).map(|(c, r)| number(c, r)).collect(),
            });
        }
    }
    units
}

/// `3 quadradinhos` ou, quando as partes não são quadradas, `3 retângulos pequenos`.
fn pieces_text(n: u32, square: bool) -> String {
    match (n == 1, square) {
        (true, true) => "1 quadradinho".into(),
        (false, true) => format!("{n} quadradinhos"),
        (true, false) => "1 retângulo pequeno".into(),
        (false, false) => format!("{n} retângulos pequenos"),
    }
}

/// `3 quartos`, `1 quarto`.
fn count(n: u32, d: u32) -> String {
    if n != 1 {
        return format!("{n} {}", piece_name(d as u8));
    }
    let one = match d {
        1 => "inteiro".to_string(),
        2 => "meio".into(),
        3 => "terço".into(),
        4 => "quarto".into(),
        5 => "quinto".into(),
        6 => "sexto".into(),
        7 => "sétimo".into(),
        8 => "oitavo".into(),
        9 => "nono".into(),
        10 => "décimo".into(),
        d => format!("{d} avos"),
    };
    format!("1 {one}")
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(n: u32, d: u8) -> Frac {
        Frac { n, d }
    }

    fn tones(p: &Picture, tone: Tone) -> usize {
        p.units.iter().flat_map(|u| &u.cells).filter(|t| **t == tone).count()
    }

    fn last(l: &Lesson) -> &LessonStep {
        l.steps.last().unwrap()
    }

    /// Números escritos nas células, em ordem crescente.
    fn numbers(p: &Picture) -> Vec<u32> {
        let mut v: Vec<u32> = p.units.iter().flat_map(|u| &u.numbers).copied().filter(|n| *n > 0).collect();
        v.sort_unstable();
        v
    }

    #[test]
    fn fraction_of_fraction_example() {
        let l = build(Topic::FractionOfFraction, f(3, 4), f(5, 3)).unwrap();
        assert_eq!(l.title, "3/4 × 5/3");
        assert_eq!(l.steps.len(), 5);
        assert_eq!(tones(&l.steps[0].picture, Tone::A), 3);
        assert_eq!(tones(&l.steps[1].picture, Tone::Both), 3);
        assert_eq!(numbers(&l.steps[2].picture), (1..=12).collect::<Vec<_>>());
        assert!(l.steps[3].caption.contains("entra mais um quadrado"));
        assert_eq!(l.steps[3].picture.units.len(), 2);
        let end = last(&l);
        assert_eq!(tones(&end.picture, Tone::Both), 15);
        assert_eq!(numbers(&end.picture), (1..=15).collect::<Vec<_>>());
        assert_eq!(
            end.caption,
            "Em cima, 3 × 5 = 15; embaixo, 4 × 3 = 12: 3/4 × 5/3 = 15/12."
        );
    }

    /// Para todo par permitido: o produto pintado é n·m células de 1/(p·q), o valor de a × b.
    #[test]
    fn fraction_of_fraction_matches_the_product() {
        for p in 2..=10u8 {
            for q in 2..=10u8 {
                for n in [1, u32::from(p), 3 * u32::from(p)] {
                    for m in [1, u32::from(q) + 1, 3 * u32::from(q)] {
                        let (a, b) = (f(n, p), f(m, q));
                        let l = build(Topic::FractionOfFraction, a, b).unwrap();
                        let pic = &last(&l).picture;
                        let both = tones(pic, Tone::Both) as i64;
                        let cell = Q::new(1, u64::from(p) * u64::from(q));
                        assert_eq!(cell.checked_mul(Q::int(both)), a.value().checked_mul(b.value()));
                        assert_eq!(pic.units.len() as u32, a.wholes() * b.wholes());
                        assert_eq!(numbers(pic), (1..=n * m).collect::<Vec<_>>());
                        assert_eq!(l.steps.len(), if m == 1 { 4 } else { 5 });
                    }
                }
            }
        }
    }

    #[test]
    fn divide_by_whole() {
        let l = build(Topic::DivideByWhole, f(3, 4), f(2, 1)).unwrap();
        assert_eq!(l.title, "3/4 ÷ 2");
        assert_eq!(l.steps.len(), 4);
        let end = last(&l);
        assert_eq!(tones(&end.picture, Tone::Both), 3);
        assert_eq!(end.picture.units[0].cells.len(), 8);
        assert_eq!(end.caption, "3/4 ÷ 2 = 3/8: dividir por 2 é o mesmo que pegar 1/2.");
        for k in [1, 11] {
            assert_eq!(build(Topic::DivideByWhole, f(3, 4), f(k, 1)), Err(ERR_WHOLE.into()));
        }
    }

    #[test]
    fn divide_by_fraction_examples() {
        let l = build(Topic::DivideByFraction, f(3, 4), f(1, 2)).unwrap();
        assert_eq!(l.steps.len(), 5);
        assert!(l.steps[2].caption.contains("3/4 são 3 quartos; 1/2 são 2 quartos"));
        let end = last(&l);
        assert_eq!(tones(&end.picture, Tone::B), 2);
        assert_eq!(tones(&end.picture, Tone::Part), 1);
        assert!(l.steps[3].caption.starts_with("1/2 cabe 1 vez e sobra 1 quarto"));
        assert_eq!(end.caption, "3/4 ÷ 1/2 = 3 ÷ 2 = 3/2: o mesmo que 3/4 × 2/1.");

        let l = build(Topic::DivideByFraction, f(3, 1), f(1, 2)).unwrap();
        assert!(l.steps[3].caption.contains("cabe 6 vezes em 3, sem sobrar nada"));
        assert!(last(&l).caption.contains("= 6 ÷ 1 = 6"));

        let l = build(Topic::DivideByFraction, f(1, 4), f(3, 4)).unwrap();
        assert_eq!(l.steps.len(), 4, "mesmo denominador: sem a etapa do corte");
        assert!(l.steps[2].caption.contains("não cabe nem uma vez"));
        assert!(last(&l).caption.contains("= 1/3"));
    }

    /// Para todo par permitido: as cópias cobrem o dividendo e N ÷ M é o valor de a ÷ b.
    #[test]
    fn divide_by_fraction_matches_the_quotient() {
        for p in 1..=10u8 {
            for q in 1..=10u8 {
                let d = u32::from(p) * u32::from(q) / gcd(p.into(), q.into());
                for n in [1, u32::from(p) + 1, 3 * u32::from(p)] {
                    for m in [1, u32::from(q), 3 * u32::from(q)] {
                        let (a, b) = (f(n, p), f(m, q));
                        let got = build(Topic::DivideByFraction, a, b);
                        if d > 24 {
                            assert_eq!(got, Err(ERR_LCD.into()));
                            continue;
                        }
                        let l = got.unwrap();
                        let pic = &last(&l).picture;
                        let covered = tones(pic, Tone::B) + tones(pic, Tone::B2) + tones(pic, Tone::Part);
                        assert_eq!(covered, tones(pic, Tone::A));
                        let quotient = a.value().checked_mul(Q::new(i64::from(q), u64::from(m))).unwrap();
                        assert!(last(&l).caption.contains(&format!("= {quotient}:")), "{}", last(&l).caption);
                    }
                }
            }
        }
    }

    #[test]
    fn rule_errors() {
        assert_eq!(build(Topic::DivideByFraction, f(1, 7), f(1, 9)), Err(ERR_LCD.into()));
        assert_eq!(
            build(Topic::FractionOfFraction, f(1, 11), f(1, 2)),
            Err("use denominadores de 2 a 10".into())
        );
        assert_eq!(
            build(Topic::FractionOfFraction, f(1, 1), f(1, 2)),
            Err("use denominadores de 2 a 10".into())
        );
        assert_eq!(build(Topic::FractionOfFraction, f(0, 4), f(1, 2)), Err(ERR_RANGE.into()));
        assert_eq!(build(Topic::DivideByFraction, f(13, 4), f(1, 2)), Err(ERR_RANGE.into()));
        assert_eq!(build(Topic::MinusTimesMinus, f(6, 1), f(2, 1)), Err(ERR_SIGNS.into()));
        assert_eq!(build(Topic::MinusTimesMinus, f(3, 2), f(2, 1)), Err(ERR_SIGNS.into()));
        assert_eq!(build(Topic::DecimalSquare, f(16, 10), f(1, 1)), Err(ERR_DECIMAL.into()));
        assert_eq!(build(Topic::DecimalSquare, f(7, 4), f(1, 1)), Err(ERR_DECIMAL.into()));
    }

    /// Partes de p colunas por q linhas só são quadradas com p = q.
    #[test]
    fn rectangles_are_not_called_squares() {
        let l = build(Topic::FractionOfFraction, f(3, 4), f(5, 3)).unwrap();
        assert!(l.steps.iter().all(|s| !s.caption.contains("quadradinho")));
        assert!(l.steps[2].caption.starts_with("Quanto vale cada retângulo pequeno?"));
        assert!(l.steps[1].caption.ends_with("3 retângulos pequenos."));
        let l = build(Topic::DivideByWhole, f(3, 4), f(2, 1)).unwrap();
        assert!(l.steps.iter().all(|s| !s.caption.contains("quadradinho")));
        let l = build(Topic::FractionOfFraction, f(1, 2), f(1, 2)).unwrap();
        assert!(l.steps[2].caption.starts_with("Quanto vale cada quadradinho?"));
    }

    #[test]
    fn minus_times_minus() {
        let l = build(Topic::MinusTimesMinus, f(3, 1), f(2, 1)).unwrap();
        assert_eq!(l.title, "−3 × (−2)");
        assert_eq!(l.steps.len(), 5);
        // −3; o menos inverte: 3; −3 × 2: 6 vermelhos; o menos do −2 inverte as cópias.
        let count = |i: usize| (tones(&l.steps[i].picture, Tone::Pos), tones(&l.steps[i].picture, Tone::Neg));
        assert_eq!((count(0), count(1), count(2), count(3)), ((0, 3), (3, 0), (0, 6), (6, 0)));
        assert!(l.steps[1].caption.contains("−(−3) = 3"));
        let end = &last(&l).picture;
        assert_eq!((tones(end, Tone::Pos), tones(end, Tone::Neg)), (6, 0));
        assert!(last(&l).caption.contains("−3 × (−2) = +6"));
        for n in 1..=MAX_SIGNED {
            for m in 1..=MAX_SIGNED {
                let l = build(Topic::MinusTimesMinus, f(n, 1), f(m, 1)).unwrap();
                assert_eq!(tones(&last(&l).picture, Tone::Pos) as u32, n * m);
                for step in &l.steps {
                    for u in &step.picture.units {
                        assert_eq!(u.cells.len(), usize::from(u.cols) * usize::from(u.rows));
                    }
                }
            }
        }
    }

    #[test]
    fn decimal_square() {
        let l = build(Topic::DecimalSquare, f(7, 10), f(1, 1)).unwrap();
        assert_eq!(l.title, "0,7²");
        let end = &last(&l).picture;
        assert_eq!((tones(end, Tone::Both), tones(end, Tone::A)), (49, 21));
        assert!(last(&l).caption.starts_with("0,7² = 49/100 = 0,49."));
        let l = build(Topic::DecimalSquare, f(15, 10), f(1, 1)).unwrap();
        assert_eq!(last(&l).picture.units.len(), 4);
        assert!(last(&l).caption.starts_with("1,5² = 225/100 = 2,25."));
        assert_eq!(build(Topic::DecimalSquare, f(10, 10), f(1, 1)).unwrap().title, "1²");
        for k in 1..=MAX_TENTHS {
            let l = build(Topic::DecimalSquare, f(k, 10), f(1, 1)).unwrap();
            let end = &last(&l).picture;
            assert_eq!(tones(end, Tone::Both) as u32, k * k);
            assert_eq!(numbers(end), (1..=k * k).collect::<Vec<_>>());
        }
        assert_eq!((decimal(4, 2), decimal(10, 2), decimal(225, 2), decimal(10, 1)), ("0,04".into(), "0,1".into(), "2,25".into(), "1".into()));
    }
}
