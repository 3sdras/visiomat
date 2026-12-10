//! Modo Por quê? (ESPEC-v4): uma aula por tema. O Rust decide cada etapa — a legenda e o desenho
//! inteiro (inteiros, cortes, tons, números, chaves); o front só anima de uma etapa para a outra.

use serde::Serialize;

use super::ops::{MAX_PARTS, piece_name};
use super::q::Q;

const ERR_RANGE: &str = "use frações entre um pedaço e 3 inteiros";
const ERR_WHOLE: &str = "divida por um inteiro de 2 a 10";
const ERR_LCD: &str = "o denominador comum passa de 24";
/// Maior denominador e quantos inteiros cabem num número (ESPEC-v4 §4).
const MAX_DEN: u8 = 10;
const MAX_WHOLES: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    FractionOfFraction,
    DivideByWhole,
    DivideByFraction,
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
    }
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

    let row = squares_text(n);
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
        "Quanto vale cada quadradinho? O inteiro ficou com {p} × {q} = {pq}: cada um é 1/{pq}."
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
            format!("{} são {m} linhas dessas: {n} × {m} = {nm} quadradinhos.", b.text())
        } else {
            let more = if uy > 2 { "entram mais quadrados" } else { "entra mais um quadrado" };
            format!(
                "{} são {m} linhas dessas; passa de um inteiro, então {more} embaixo: {n} × {m} = {nm} quadradinhos.",
                b.text()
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

fn squares_text(n: u32) -> String {
    if n == 1 {
        "1 quadradinho".into()
    } else {
        format!("{n} quadradinhos")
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
    }
}
