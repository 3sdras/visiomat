//! Oficina (ESPEC-v7): as listas do professor e a solução passo a passo de cada item.

pub mod abs;
pub mod compose;
pub mod expand;
pub mod expo;
pub mod expolog;
pub mod ident;
pub mod mono;
pub mod node;
pub mod poly;
pub mod radical;
pub mod sign;
pub mod trig;
pub mod typst;
pub mod vector;

use std::sync::OnceLock;

use serde::Serialize;

use node::Node;
use typst::{Item, Sheet};

/// As listas que o app já sabe resolver, copiadas por `npm run listas` (ESPEC-v7 §2).
const SOURCES: &[(&str, &str, &str)] = &[
    (
        "01",
        include_str!("../../../data/oficina/01-lista.typ"),
        include_str!("../../../data/oficina/01-gabarito.typ"),
    ),
    (
        "02",
        include_str!("../../../data/oficina/02-lista.typ"),
        include_str!("../../../data/oficina/02-gabarito.typ"),
    ),
    (
        "03",
        include_str!("../../../data/oficina/03-lista.typ"),
        include_str!("../../../data/oficina/03-gabarito.typ"),
    ),
    (
        "04",
        include_str!("../../../data/oficina/04-lista.typ"),
        include_str!("../../../data/oficina/04-gabarito.typ"),
    ),
    (
        "05",
        include_str!("../../../data/oficina/05-lista.typ"),
        include_str!("../../../data/oficina/05-gabarito.typ"),
    ),
    (
        "06",
        include_str!("../../../data/oficina/06-lista.typ"),
        include_str!("../../../data/oficina/06-gabarito.typ"),
    ),
    (
        "07",
        include_str!("../../../data/oficina/07-lista.typ"),
        include_str!("../../../data/oficina/07-gabarito.typ"),
    ),
    (
        "08",
        include_str!("../../../data/oficina/08-lista.typ"),
        include_str!("../../../data/oficina/08-gabarito.typ"),
    ),
    (
        "09",
        include_str!("../../../data/oficina/09-lista.typ"),
        include_str!("../../../data/oficina/09-gabarito.typ"),
    ),
    (
        "09.1",
        include_str!("../../../data/oficina/09.1-lista.typ"),
        include_str!("../../../data/oficina/09.1-gabarito.typ"),
    ),
    (
        "10",
        include_str!("../../../data/oficina/10-lista.typ"),
        include_str!("../../../data/oficina/10-gabarito.typ"),
    ),
];

/// Um passo da solução: a frase, o que mostrar e, se houver, o porquê desenrolado.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Step {
    pub say: String,
    pub show: Option<Show>,
    pub why: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "k", rename_all = "camelCase")]
pub enum Show {
    Math {
        node: Node,
    },
    /// Várias contas, uma por linha.
    Lines {
        nodes: Vec<Node>,
    },
    /// Os fatores lado a lado; `mark` destaca o que este passo decidiu.
    Chips {
        chips: Vec<Chip>,
    },
    /// `node`: a resposta como conta, quando é uma.
    Answer {
        text: String,
        node: Option<Node>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Chip {
    pub node: Node,
    /// "+", "−", "0" ou "±" (depende de n); nada enquanto não foi decidido.
    pub sign: Option<String>,
    pub mark: bool,
}

/// Listas cujos itens são enunciados com texto e várias contas.
fn mixed(id: &str) -> bool {
    matches!(id, "04" | "07" | "08" | "09" | "09.1" | "10")
}

pub struct Topic {
    pub id: &'static str,
    pub sheet: Sheet<Item>,
}

/// As listas lidas; uma lista que não der para ler fica de fora (o teste não deixa isso acontecer).
pub fn topics() -> &'static [Topic] {
    static TOPICS: OnceLock<Vec<Topic>> = OnceLock::new();
    TOPICS.get_or_init(|| {
        SOURCES
            .iter()
            .filter_map(|(id, list, _)| typst::sheet(list, mixed(id)).ok().map(|sheet| Topic { id, sheet }))
            .collect()
    })
}

fn item(topic: &str, level: usize, index: usize) -> Result<&'static Item, String> {
    topics()
        .iter()
        .find(|t| t.id == topic)
        .and_then(|t| t.sheet.levels.get(level))
        .and_then(|l| l.items.get(index))
        .ok_or_else(|| "esse item não existe".to_string())
}

pub fn solution(topic: &str, level: usize, index: usize) -> Result<Vec<Step>, String> {
    let it = item(topic, level, index)?;
    match topic {
        "02" => mono::solve(it).map(|(_, steps)| steps),
        "03" => expand::solve(it).map(|(_, steps)| steps),
        "04" => vector::solve(it).map(|(_, steps)| steps),
        "05" => expo::solve(it).map(|(_, steps)| steps),
        "06" => abs::solve(it).map(|(_, steps)| steps),
        "07" => trig::solve(it).map(|(_, steps)| steps),
        "08" => ident::solve(it).map(|(_, steps)| steps),
        "09" => expolog::solve_exp(it).map(|(_, steps)| steps),
        "09.1" => expolog::solve_log(it).map(|(_, steps)| steps),
        "10" => compose::solve(it).map(|(_, steps)| steps),
        _ => sign::solution(it),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sign::{Answer, Sign};
    use typst::{letter, raw_sheet};

    fn sheet01() -> &'static Sheet<Item> {
        &topics()[0].sheet
    }

    #[test]
    fn every_list_is_read() {
        for (id, list, _) in SOURCES {
            let s = typst::sheet(list, mixed(id)).unwrap_or_else(|e| panic!("lista {id}: {e}"));
            assert_eq!(s.levels.len(), 4);
            // As listas novas têm 10 itens por nível.
            let n = s.levels[0].items.len();
            assert!(n == 26 || n == 10, "lista {id}: {n} itens");
            assert!(s.levels.iter().all(|l| l.items.len() == n), "lista {id}");
        }
        assert_eq!(sheet01().title, "Jogo de sinais");
        assert!(sheet01().intro.starts_with("Determine o sinal"));
        let names: Vec<&str> = sheet01().levels.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["Diagnóstico", "Fixação", "Atenção", "Avaliação"]);
    }

    #[test]
    fn signs_match_the_teachers_answers() {
        let key = raw_sheet(SOURCES[0].2);
        for (l, level) in sheet01().levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = sign::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|| panic!("gabarito {}, {}) ilegível", level.name, letter(i)));
                let got = sign::answer(it)
                    .unwrap_or_else(|e| panic!("{}, {}): {e}", level.name, letter(i)));
                assert_eq!(
                    got,
                    want,
                    "{}, {}) {}",
                    level.name,
                    letter(i),
                    it.node.text()
                );
            }
        }
    }

    #[test]
    fn every_solution_ends_in_its_answer() {
        for (l, level) in sheet01().levels.iter().enumerate() {
            for i in 0..level.items.len() {
                let steps = solution("01", l, i).unwrap();
                let it = &level.items[i];
                assert!(steps.len() >= 2, "{}, {})", level.name, letter(i));
                let want = sign::answer(it).unwrap().text();
                assert_eq!(
                    steps.last().unwrap().show,
                    Some(Show::Answer {
                        text: want,
                        node: None
                    })
                );
                for s in &steps {
                    let all = format!("{} {}", s.say, s.why.clone().unwrap_or_default());
                    assert!(
                        !all.contains('{') && !all.contains("  "),
                        "{}, {}): {all}",
                        level.name,
                        letter(i)
                    );
                }
            }
        }
    }

    fn says(l: usize, i: usize) -> String {
        solution("01", l, i)
            .unwrap()
            .iter()
            .map(|s| s.say.clone())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn traps_are_explained() {
        // Atenção a) −2²: o expoente pega só o 2.
        assert!(says(2, 0).contains("O expoente de 2² pega só o 2"));
        // Atenção f) 0 · (−8) · (−2).
        assert!(says(2, 5).contains("Um fator é zero: 0."));
        // Avaliação l) (−1)^(n² + n + 1): caso a caso, ímpar nos dois.
        assert!(says(3, 11).contains("Nos dois casos, ímpar."));
        // Avaliação s): depende de n de propósito.
        assert!(says(3, 18).contains("Resposta: depende de n."));
        assert_eq!(
            sign::answer(&sheet01().levels[3].items[18]).unwrap(),
            Answer::ByParity {
                even: Sign::Pos,
                odd: Sign::Neg
            }
        );
    }

    fn source(id: &str) -> &'static str {
        SOURCES.iter().find(|s| s.0 == id).unwrap().2
    }

    fn sheet(id: &str) -> &'static Sheet<Item> {
        &topics().iter().find(|t| t.id == id).unwrap().sheet
    }

    #[test]
    fn monomials_match_the_teachers_answers() {
        assert_eq!(sheet("02").title, "Monômios");
        let key = raw_sheet(source("02"));
        let mut bad = Vec::new();
        for (l, level) in sheet("02").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = mono::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                let (got, steps) = mono::solve(it)
                    .unwrap_or_else(|e| panic!("{}, {}) {}: {e}", level.name, letter(i), it.node.text()));
                if got != want {
                    bad.push(format!(
                        "{}, {}) {}: {} ≠ {}",
                        level.name,
                        letter(i),
                        it.node.text(),
                        got.node().text(),
                        want.node().text()
                    ));
                }
                // Sem frações nem raízes, a conta direta tem de dar o mesmo.
                if let Ok(p) = poly::Poly::of(&it.node) {
                    assert_eq!(p, got, "{}, {})", level.name, letter(i));
                }
                assert_eq!(
                    steps.last().unwrap().show,
                    Some(Show::Answer {
                        text: got.node().text(),
                        node: Some(got.node())
                    })
                );
                assert!(steps.len() >= 2);
                for s in &steps {
                    let all = format!("{} {}", s.say, s.why.clone().unwrap_or_default());
                    assert!(
                        !all.contains('{') && !all.contains("  ") && !all.contains("+ −"),
                        "{}, {}): {all}",
                        level.name,
                        letter(i)
                    );
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `cargo test dump_02 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_02() {
        for (l, level) in sheet("02").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!("\n## {} {}) {}", level.name, letter(i), it.node.text());
                for s in solution("02", l, i).unwrap() {
                    let show = match &s.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        _ => String::new(),
                    };
                    println!("- {}{show}", s.say);
                    if let Some(w) = s.why {
                        println!("    por quê: {w}");
                    }
                }
            }
        }
    }

    #[test]
    fn vectors_match_the_teachers_answers() {
        let s = sheet("04");
        assert_eq!(s.title, "Componentes");
        assert_eq!(s.table.as_ref().map(|t| (t.len(), t[0].len())), Some((6, 4)));
        let key = raw_sheet(source("04"));
        let mut bad = Vec::new();
        for (l, level) in s.levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = vector::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                match vector::solve(it) {
                    Ok((got, steps)) => {
                        if got != want {
                            bad.push(format!(
                                "{}, {}): {} ≠ {}",
                                level.name,
                                letter(i),
                                vector::answer_text(&got),
                                vector::answer_text(&want)
                            ));
                        }
                        assert!(steps.len() >= 2, "{}, {})", level.name, letter(i));
                        for s in &steps {
                            let all = format!("{} {}", s.say, s.why.clone().unwrap_or_default());
                            assert!(
                                !all.contains('{') && !all.contains("  ") && !all.contains("+ −"),
                                "{}, {}): {all}",
                                level.name,
                                letter(i)
                            );
                        }
                    }
                    Err(e) => bad.push(format!("{}, {}): {e}", level.name, letter(i))),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `cargo test dump_04 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_04() {
        for (l, level) in sheet("04").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let parts: String = it
                    .parts
                    .iter()
                    .flatten()
                    .map(|p| match p {
                        typst::Part::Text { t } => t.clone(),
                        typst::Part::Math { node } => node.text(),
                    })
                    .collect();
                println!("\n## {} {}) {parts}", level.name, letter(i));
                for s in solution("04", l, i).unwrap() {
                    let show = match &s.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        Some(Show::Lines { nodes }) => format!(
                            "   [{}]",
                            nodes.iter().map(|n| n.text()).collect::<Vec<_>>().join(" | ")
                        ),
                        _ => String::new(),
                    };
                    println!("- {}{show}", s.say);
                }
            }
        }
    }

    #[test]
    fn exponents_match_the_teachers_answers() {
        let s = sheet("05");
        assert_eq!(s.title, "Expoentes negativos e fracionários");
        let key = raw_sheet(source("05"));
        let mut bad = Vec::new();
        for (l, level) in s.levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = expo::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                let (got, steps) = expo::solve(it)
                    .unwrap_or_else(|e| panic!("{}, {}) {}: {e}", level.name, letter(i), it.node.text()));
                if got != want {
                    bad.push(format!(
                        "{}, {}) {}: {} ≠ {}",
                        level.name,
                        letter(i),
                        it.node.text(),
                        expo::answer_text(&got),
                        expo::answer_text(&want)
                    ));
                }
                assert!(steps.len() >= 2, "{}, {})", level.name, letter(i));
                for st in &steps {
                    let all = format!("{} {}", st.say, st.why.clone().unwrap_or_default());
                    assert!(
                        !all.contains('{') && !all.contains("  ") && !all.contains("+ −") && !all.contains(" ."),
                        "{}, {}): {all}",
                        level.name,
                        letter(i)
                    );
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn absolute_values_match_the_teachers_answers() {
        let s = sheet("06");
        assert_eq!(s.title, "Módulo");
        let key = raw_sheet(source("06"));
        let mut bad = Vec::new();
        for (l, level) in s.levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = abs::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                match abs::solve(it) {
                    Ok((got, steps)) => {
                        if got != want {
                            bad.push(format!(
                                "{}, {}) {}: {} ≠ {}",
                                level.name,
                                letter(i),
                                it.node.text(),
                                abs::answer_text(&got),
                                abs::answer_text(&want)
                            ));
                        }
                        assert!(steps.len() >= 2, "{}, {})", level.name, letter(i));
                        for st in &steps {
                            let all = format!("{} {}", st.say, st.why.clone().unwrap_or_default());
                            assert!(
                                !all.contains('{') && !all.contains("  ") && !all.contains("+ −") && !all.contains(" ."),
                                "{}, {}): {all}",
                                level.name,
                                letter(i)
                            );
                        }
                    }
                    Err(e) => bad.push(format!("{}, {}) {}: {e}", level.name, letter(i), it.node.text())),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `cargo test dump_06 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_06() {
        for (l, level) in sheet("06").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!("\n## {} {}) {} {}", level.name, letter(i), it.node.text(), it.cond_text);
                for st in solution("06", l, i).unwrap() {
                    let show = match &st.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        Some(Show::Lines { nodes }) => format!(
                            "   [{}]",
                            nodes.iter().map(|n| n.text()).collect::<Vec<_>>().join(" | ")
                        ),
                        _ => String::new(),
                    };
                    println!("- {}{show}", st.say);
                    if let Some(w) = st.why {
                        println!("    por quê: {w}");
                    }
                }
            }
        }
    }

    #[test]
    fn trig_matches_the_teachers_answers() {
        let s = sheet("07");
        assert_eq!(s.title, "Trigonometria essencial");
        let key = raw_sheet(source("07"));
        let mut bad = Vec::new();
        for (l, level) in s.levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = trig::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                match trig::solve(it) {
                    Ok((got, steps)) => {
                        if got != want {
                            bad.push(format!(
                                "{}, {}) {}: {} ≠ {}",
                                level.name,
                                letter(i),
                                it.node.text(),
                                trig::answer_text(&got),
                                trig::answer_text(&want)
                            ));
                        }
                        assert!(steps.len() >= 2, "{}, {})", level.name, letter(i));
                        for st in &steps {
                            let all = format!("{} {}", st.say, st.why.clone().unwrap_or_default());
                            assert!(
                                !all.contains('{') && !all.contains("  ") && !all.contains("+ −") && !all.contains(" ."),
                                "{}, {}): {all}",
                                level.name,
                                letter(i)
                            );
                        }
                    }
                    Err(e) => bad.push(format!("{}, {}) {}: {e}", level.name, letter(i), it.node.text())),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `cargo test dump_07 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_07() {
        for (l, level) in sheet("07").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!("\n## {} {}) {} {}", level.name, letter(i), it.node.text(), it.cond_text);
                for st in solution("07", l, i).unwrap() {
                    let show = match &st.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        Some(Show::Lines { nodes }) => format!(
                            "   [{}]",
                            nodes.iter().map(|n| n.text()).collect::<Vec<_>>().join(" | ")
                        ),
                        _ => String::new(),
                    };
                    println!("- {}{show}", st.say);
                    if let Some(w) = st.why {
                        println!("    por quê: {w}");
                    }
                }
            }
        }
    }

    #[test]
    fn identities_match_the_teachers_answers() {
        let s = sheet("08");
        assert_eq!(s.title, "Identidades trigonométricas");
        let key = raw_sheet(source("08"));
        let mut bad = Vec::new();
        for (l, level) in s.levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = trig::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                match ident::solve(it) {
                    Ok((got, steps)) => {
                        if got != want {
                            bad.push(format!(
                                "{}, {}) {}: {} ≠ {}",
                                level.name,
                                letter(i),
                                it.node.text(),
                                trig::answer_text(&got),
                                trig::answer_text(&want)
                            ));
                        }
                        assert!(steps.len() >= 2, "{}, {})", level.name, letter(i));
                        for st in &steps {
                            let all = format!("{} {}", st.say, st.why.clone().unwrap_or_default());
                            assert!(
                                !all.contains('{') && !all.contains("  ") && !all.contains("+ −") && !all.contains(" ."),
                                "{}, {}): {all}",
                                level.name,
                                letter(i)
                            );
                        }
                    }
                    Err(e) => bad.push(format!("{}, {}) {}: {e}", level.name, letter(i), it.node.text())),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `cargo test dump_08 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_08() {
        for (l, level) in sheet("08").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!("\n## {} {}) {} {}", level.name, letter(i), it.node.text(), it.cond_text);
                for st in solution("08", l, i).unwrap() {
                    let show = match &st.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        Some(Show::Lines { nodes }) => format!(
                            "   [{}]",
                            nodes.iter().map(|n| n.text()).collect::<Vec<_>>().join(" | ")
                        ),
                        _ => String::new(),
                    };
                    println!("- {}{show}", st.say);
                    if let Some(w) = st.why {
                        println!("    por quê: {w}");
                    }
                }
            }
        }
    }

    #[test]
    fn compositions_match_the_teachers_answers() {
        let s = sheet("10");
        assert_eq!(s.title, "Funções compostas");
        let key = raw_sheet(source("10"));
        let mut bad = Vec::new();
        for (l, level) in s.levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = compose::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                match compose::solve(it) {
                    Ok((got, steps)) => {
                        if got != want {
                            bad.push(format!(
                                "{}, {}) {}: {} ≠ {}",
                                level.name,
                                letter(i),
                                it.node.text(),
                                compose::answer_text(&got),
                                compose::answer_text(&want)
                            ));
                        }
                        assert!(steps.len() >= 2, "{}, {})", level.name, letter(i));
                        for st in &steps {
                            let all = format!("{} {}", st.say, st.why.clone().unwrap_or_default());
                            assert!(
                                !all.contains('{') && !all.contains("  ") && !all.contains("+ −") && !all.contains(" ."),
                                "{}, {}): {all}",
                                level.name,
                                letter(i)
                            );
                        }
                    }
                    Err(e) => bad.push(format!("{}, {}) {}: {e}", level.name, letter(i), it.node.text())),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `cargo test dump_10 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_10() {
        for (l, level) in sheet("10").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!("\n## {} {}) {} {}", level.name, letter(i), it.node.text(), it.cond_text);
                for st in solution("10", l, i).unwrap() {
                    let show = match &st.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        Some(Show::Lines { nodes }) => format!(
                            "   [{}]",
                            nodes.iter().map(|n| n.text()).collect::<Vec<_>>().join(" | ")
                        ),
                        _ => String::new(),
                    };
                    println!("- {}{show}", st.say);
                    if let Some(w) = st.why {
                        println!("    por quê: {w}");
                    }
                }
            }
        }
    }

    #[test]
    fn exponentials_match_the_teachers_answers() {
        let s = sheet("09");
        assert_eq!(s.title, "Função exponencial");
        let key = raw_sheet(source("09"));
        let mut bad = Vec::new();
        for (l, level) in s.levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = expolog::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                match expolog::solve_exp(it) {
                    Ok((got, steps)) => {
                        if got != want {
                            bad.push(format!(
                                "{}, {}) {}: {} ≠ {}",
                                level.name,
                                letter(i),
                                it.node.text(),
                                expolog::answer_text(&got),
                                expolog::answer_text(&want)
                            ));
                        }
                        assert!(steps.len() >= 2, "{}, {})", level.name, letter(i));
                        for st in &steps {
                            let all = format!("{} {}", st.say, st.why.clone().unwrap_or_default());
                            assert!(
                                !all.contains('{') && !all.contains("  ") && !all.contains("+ −") && !all.contains(" ."),
                                "{}, {}): {all}",
                                level.name,
                                letter(i)
                            );
                        }
                    }
                    Err(e) => bad.push(format!("{}, {}) {}: {e}", level.name, letter(i), it.node.text())),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `cargo test dump_09 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_09() {
        for (l, level) in sheet("09").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!("\n## {} {}) {} {}", level.name, letter(i), it.node.text(), it.cond_text);
                for st in solution("09", l, i).unwrap() {
                    let show = match &st.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        Some(Show::Lines { nodes }) => format!(
                            "   [{}]",
                            nodes.iter().map(|n| n.text()).collect::<Vec<_>>().join(" | ")
                        ),
                        _ => String::new(),
                    };
                    println!("- {}{show}", st.say);
                    if let Some(w) = st.why {
                        println!("    por quê: {w}");
                    }
                }
            }
        }
    }

    #[test]
    fn logarithms_match_the_teachers_answers() {
        let s = sheet("09.1");
        assert_eq!(s.title, "Logaritmos");
        let key = raw_sheet(source("09.1"));
        let mut bad = Vec::new();
        for (l, level) in s.levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = expolog::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                match expolog::solve_log(it) {
                    Ok((got, steps)) => {
                        if got != want {
                            bad.push(format!(
                                "{}, {}) {}: {} ≠ {}",
                                level.name,
                                letter(i),
                                it.node.text(),
                                expolog::answer_text(&got),
                                expolog::answer_text(&want)
                            ));
                        }
                        assert!(steps.len() >= 2, "{}, {})", level.name, letter(i));
                        for st in &steps {
                            let all = format!("{} {}", st.say, st.why.clone().unwrap_or_default());
                            assert!(
                                !all.contains('{') && !all.contains("  ") && !all.contains("+ −") && !all.contains(" ."),
                                "{}, {}): {all}",
                                level.name,
                                letter(i)
                            );
                        }
                    }
                    Err(e) => bad.push(format!("{}, {}) {}: {e}", level.name, letter(i), it.node.text())),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `cargo test dump_09_1 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_09_1() {
        for (l, level) in sheet("09.1").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!("\n## {} {}) {} {}", level.name, letter(i), it.node.text(), it.cond_text);
                for st in solution("09.1", l, i).unwrap() {
                    let show = match &st.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        Some(Show::Lines { nodes }) => format!(
                            "   [{}]",
                            nodes.iter().map(|n| n.text()).collect::<Vec<_>>().join(" | ")
                        ),
                        _ => String::new(),
                    };
                    println!("- {}{show}", st.say);
                    if let Some(w) = st.why {
                        println!("    por quê: {w}");
                    }
                }
            }
        }
    }

    #[test]
    #[ignore]
    fn dump_05() {
        for (l, level) in sheet("05").levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!("\n## {} {}) {} {}", level.name, letter(i), it.node.text(), it.cond_text);
                for st in solution("05", l, i).unwrap() {
                    let show = match &st.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        _ => String::new(),
                    };
                    println!("- {}{show}", st.say);
                }
            }
        }
    }

    fn sheet03() -> &'static Sheet<Item> {
        &topics().iter().find(|t| t.id == "03").unwrap().sheet
    }

    #[test]
    fn products_match_the_teachers_answers() {
        assert_eq!(sheet03().title, "Produtos notáveis (ou não!)");
        let key = raw_sheet(source("03"));
        let mut bad = Vec::new();
        for (l, level) in sheet03().levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                let want = expand::parse_answer(&key.levels[l].items[i])
                    .unwrap_or_else(|e| panic!("gabarito {}, {}): {e}", level.name, letter(i)));
                let (got, steps) = expand::solve(it)
                    .unwrap_or_else(|e| panic!("{}, {}): {e}", level.name, letter(i)));
                if got.text() != want.text() {
                    bad.push(format!(
                        "{}, {}) {}: {} ≠ {}",
                        level.name,
                        letter(i),
                        it.node.text(),
                        got.text(),
                        want.text()
                    ));
                }
                // Fatorar não muda o valor.
                if let expand::Answer::Factored(f) = &got {
                    assert_eq!(poly::Poly::of(f).unwrap(), poly::Poly::of(&it.node).unwrap());
                }
                assert_eq!(
                    steps.last().unwrap().show,
                    Some(Show::Answer {
                        text: got.text(),
                        node: got.node()
                    })
                );
                for s in &steps {
                    let all = format!("{} {}", s.say, s.why.clone().unwrap_or_default());
                    assert!(
                        !all.contains('{') && !all.contains("  ") && !all.contains("+ −"),
                        "{}, {}): {all}",
                        level.name,
                        letter(i)
                    );
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// `cargo test dump_03 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_03() {
        for (l, level) in sheet03().levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!("\n## {} {}) {}", level.name, letter(i), it.node.text());
                for s in solution("03", l, i).unwrap() {
                    let show = match &s.show {
                        Some(Show::Math { node }) => format!("   [{}]", node.text()),
                        Some(Show::Lines { nodes }) => format!(
                            "   [{}]",
                            nodes.iter().map(|n| n.text()).collect::<Vec<_>>().join(" | ")
                        ),
                        _ => String::new(),
                    };
                    println!("- {}{show}", s.say);
                    if let Some(w) = s.why {
                        println!("    por quê: {w}");
                    }
                }
            }
        }
    }

    /// `cargo test dump_01 -- --ignored --nocapture` mostra todas as soluções.
    #[test]
    #[ignore]
    fn dump_01() {
        for (l, level) in sheet01().levels.iter().enumerate() {
            for (i, it) in level.items.iter().enumerate() {
                println!(
                    "\n## {} {}) {}  {}",
                    level.name,
                    letter(i),
                    it.node.text(),
                    it.cond_text
                );
                for s in solution("01", l, i).unwrap() {
                    println!("- {}", s.say);
                    if let Some(w) = s.why {
                        println!("    por quê: {w}");
                    }
                }
            }
        }
    }
}
