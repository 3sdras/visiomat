//! Testes do módulo Álgebra (ESPEC-v2 §4.1 e §5.3): rótulos, erros e simulação por amostragem.

use super::cell::{CellId, Glob, GlobId, REMAINDER_TAG, Sign};
use super::expr::Op;
use super::ops::{self, Module};
use super::poly::Poly;
use super::q::Q;
use super::scene::Scene;
use super::script::Step;
use super::simulate::simulate;

fn algebra() -> Scene {
    Scene::new(Module::Algebra)
}

fn num(s: &mut Scene, v: i64) -> CellId {
    s.create_cell(v, 0.0, 0.0).unwrap()
}

fn x(s: &mut Scene) -> CellId {
    s.create_var(0.0, 0.0).unwrap()
}

fn sorted(mut globs: Vec<Glob>) -> Vec<Glob> {
    globs.sort_by_key(|g| g.id);
    globs
}

/// Célula simplificada: |coeficiente| itens de cada grau, todos com o sinal do coeficiente.
fn assert_simplified(globs: &[Glob], value: &Poly, ctx: &str) {
    let mut counted = Poly::default();
    for g in globs {
        let one = if g.sign == Sign::Pos { 1 } else { -1 };
        let mut term = Poly::constant(Q::int(one));
        for _ in 0..g.degree {
            term = term.checked_mul(&Poly::x()).unwrap();
        }
        counted = counted.checked_add(&term).unwrap();
    }
    assert_eq!(&counted, value, "{ctx}: itens não batem com o valor");
    assert_eq!(globs.len() as u64, value.items(), "{ctx}: célula não simplificada");
}

/// Monta e avalia; simula o roteiro e confere com a mãe (e com a célula resto, se houver).
fn run(s: &mut Scene, a: CellId, op: Op, b: CellId) -> CellId {
    let ctx = format!("{} {op:?} {}", s.cell(a).unwrap().value, s.cell(b).unwrap().value);
    let mut initial = s.cell(a).unwrap().globs.clone();
    initial.extend(&s.cell(b).unwrap().globs);
    let m = s
        .assemble(a, op, b)
        .unwrap_or_else(|e| panic!("{ctx}: {e}"));
    let script = s.evaluate(m).unwrap();
    let out = simulate(&initial, &script).unwrap_or_else(|e| panic!("{ctx}: {e}"));
    let mother = s.cell(m).unwrap();
    assert_simplified(&mother.globs, &mother.value, &ctx);
    assert_eq!(sorted(out.result), sorted(mother.globs.clone()), "{ctx}");
    let rest = s
        .top_level()
        .into_iter()
        .map(|id| s.cell(id).unwrap())
        .find(|c| c.tag.as_deref() == Some(REMAINDER_TAG));
    match rest {
        Some(rest) => assert_eq!(sorted(out.spawned), sorted(rest.globs.clone()), "{ctx}"),
        None => assert!(out.spawned.is_empty(), "{ctx}"),
    }
    m
}

fn neg(s: &mut Scene, a: CellId) -> CellId {
    let initial = s.cell(a).unwrap().globs.clone();
    let m = s.assemble_neg(a).unwrap();
    let script = s.evaluate(m).unwrap();
    let out = simulate(&initial, &script).unwrap();
    let mother = s.cell(m).unwrap();
    assert_simplified(&mother.globs, &mother.value, "oposto");
    assert_eq!(sorted(out.result), sorted(mother.globs.clone()));
    m
}

/// a·x + b, montado com as próprias operações da cena.
fn linear(s: &mut Scene, a: i64, b: i64) -> CellId {
    if a == 0 {
        return num(s, b);
    }
    let xc = x(s);
    let ax = if a == 1 {
        xc
    } else {
        let k = num(s, a);
        run(s, k, Op::Mul, xc)
    };
    if b == 0 {
        return ax;
    }
    let c = num(s, b);
    run(s, ax, Op::Add, c)
}

fn value(s: &Scene, id: CellId) -> Poly {
    s.cell(id).unwrap().value.clone()
}

fn label(s: &Scene, id: CellId) -> String {
    s.cell(id).unwrap().label()
}

/// Valor numérico em x = t, calculado de forma independente das operações da cena.
fn at(p: &Poly, t: i64) -> i64 {
    p.eval(Q::int(t)).unwrap().num
}

#[test]
fn required_labels() {
    let mut s = algebra();
    let (a, b) = (x(&mut s), x(&mut s));
    let m = run(&mut s, a, Op::Add, b);
    assert_eq!(label(&s, m), "x + x = 2x");

    let mut s = algebra();
    let (a, b) = (x(&mut s), x(&mut s));
    let m = run(&mut s, a, Op::Sub, b);
    assert_eq!(label(&s, m), "x − x = 0");
    assert!(s.cell(m).unwrap().globs.is_empty());

    let mut s = algebra();
    let (two, xc, three) = (num(&mut s, 2), x(&mut s), num(&mut s, 3));
    let x3 = run(&mut s, xc, Op::Add, three);
    let m = run(&mut s, two, Op::Mul, x3);
    assert_eq!(label(&s, m), "2 × (x + 3) = 2x + 6");
    let four = num(&mut s, 4);
    let fourteen = run(&mut s, m, Op::Subst, four);
    assert_eq!(label(&s, fourteen), "2 × (x + 3) [x = 4] = 14");
    let one = num(&mut s, 1);
    let fifteen = run(&mut s, fourteen, Op::Add, one);
    assert_eq!(label(&s, fifteen), "14 + 1 = 15");

    let mut s = algebra();
    let (x1, one1, x2, one2) = (x(&mut s), num(&mut s, 1), x(&mut s), num(&mut s, 1));
    let p = run(&mut s, x1, Op::Add, one1);
    let q = run(&mut s, x2, Op::Sub, one2);
    let m = run(&mut s, p, Op::Mul, q);
    assert_eq!(label(&s, m), "(x + 1) × (x − 1) = x² − 1");

    let mut s = algebra();
    let (a, b, c) = (x(&mut s), x(&mut s), x(&mut s));
    let ab = run(&mut s, a, Op::Mul, b);
    let m = run(&mut s, ab, Op::Mul, c);
    assert_eq!(label(&s, m), "x × x × x = x³");
    assert_eq!(s.cell(m).unwrap().globs[0].degree, 3);

    let mut s = algebra();
    let (xc, one, two) = (x(&mut s), num(&mut s, 1), num(&mut s, 2));
    let p = run(&mut s, xc, Op::Add, one);
    let m = run(&mut s, p, Op::Pow, two);
    assert_eq!(label(&s, m), "(x + 1)² = x² + 2x + 1");

    let mut s = algebra();
    let p = linear(&mut s, 2, 6);
    let two = num(&mut s, 2);
    let m = run(&mut s, p, Op::Div, two);
    assert_eq!(label(&s, m), "(2 × x + 6) ÷ 2 = x + 3");

    let mut s = algebra();
    let (xc, two, minus3) = (x(&mut s), num(&mut s, 2), num(&mut s, -3));
    let sq = run(&mut s, xc, Op::Pow, two);
    assert_eq!(label(&s, sq), "x²");
    let m = run(&mut s, sq, Op::Subst, minus3);
    assert_eq!(label(&s, m), "x² [x = −3] = 9");
    let globs = &s.cell(m).unwrap().globs;
    assert!(globs.len() == 9 && globs.iter().all(|g| g.sign == Sign::Pos && g.degree == 0));
}

#[test]
fn more_labels() {
    let mut s = algebra();
    let xc = x(&mut s);
    assert_eq!(label(&s, xc), "x");
    let m = neg(&mut s, xc);
    assert_eq!(label(&s, m), "−(x) = −x");

    let mut s = algebra();
    let (a, n) = (num(&mut s, -2), num(&mut s, 2));
    let m = run(&mut s, a, Op::Pow, n);
    assert_eq!(label(&s, m), "(−2)² = 4");

    let mut s = algebra();
    let (a, n) = (num(&mut s, 2), num(&mut s, 3));
    let m = run(&mut s, a, Op::Pow, n);
    assert_eq!(label(&s, m), "2³ = 8");

    // Divisão exata de negativo só no módulo Álgebra.
    let mut s = algebra();
    let (a, b) = (num(&mut s, -6), num(&mut s, 2));
    let m = run(&mut s, a, Op::Div, b);
    assert_eq!(label(&s, m), "(−6) ÷ 2 = −3");

    // Expoente vindo de uma conta entra pelo valor.
    let mut s = algebra();
    let (xc, one, two) = (x(&mut s), num(&mut s, 1), num(&mut s, 2));
    let three = run(&mut s, one, Op::Add, two);
    let m = run(&mut s, xc, Op::Pow, three);
    assert_eq!(label(&s, m), "x³");
}

#[test]
fn substitution_annihilates_after_each_opening() {
    // x² − 2x [x = 2]: as caixas x da abertura de x² anulam as −2x antes de virar pontos.
    let mut s = algebra();
    let (xc, two) = (x(&mut s), num(&mut s, 2));
    let sq = run(&mut s, xc, Op::Pow, two);
    let m2x = linear(&mut s, 2, 0);
    let p = run(&mut s, sq, Op::Sub, m2x);
    let n = num(&mut s, 2);
    let m = s.assemble(p, Op::Subst, n).unwrap();
    let script = s.evaluate(m).unwrap();
    let kinds: Vec<&str> = script
        .iter()
        .map(|phase| match phase[0] {
            Step::Wrap { .. } => "wrap",
            Step::Consume { .. } => "consume",
            Step::Unpack { .. } => "unpack",
            Step::Annihilate { .. } => "annihilate",
            Step::Collapse { .. } => "collapse",
            _ => "outro",
        })
        .collect();
    assert_eq!(kinds, ["wrap", "consume", "unpack", "annihilate", "collapse"]);
    assert_eq!(value(&s, m), Q::int(0));
}

#[test]
fn rule_errors_leave_scene_unchanged() {
    type Build = fn(&mut Scene) -> (CellId, CellId);
    let cases: Vec<(Build, Op, &str)> = vec![
        (|s| (num(s, -7), num(s, 2)), Op::Div, ops::ERR_DIV_REMAINDER),
        (|s| (linear(s, 1, 1), num(s, 2)), Op::Div, ops::ERR_DIV_UNEVEN),
        (|s| (num(s, 6), x(s)), Op::Div, ops::ERR_DIV_BY_NUMBER),
        (|s| (x(s), num(s, 0)), Op::Div, ops::ERR_DIV_ZERO),
        (|s| (x(s), num(s, -2)), Op::Div, ops::ERR_DIV_POSITIVE),
        (|s| (x(s), num(s, 0)), Op::Pow, ops::ERR_EXP_RANGE),
        (|s| (x(s), num(s, -1)), Op::Pow, ops::ERR_EXP_RANGE),
        (|s| (num(s, 2), x(s)), Op::Pow, ops::ERR_EXP_NUMBER),
        (|s| (num(s, 10), num(s, 3)), Op::Pow, ops::ERR_TOO_BIG),
        (|s| (num(s, 3), num(s, 2)), Op::Subst, ops::ERR_NO_BOX),
        (|s| (x(s), x(s)), Op::Subst, ops::ERR_SUBST_NUMBER),
        (
            |s| {
                let (a, five) = (x(s), num(s, 5));
                let x5 = run(s, a, Op::Pow, five);
                let (b, five) = (x(s), num(s, 5));
                (x5, run(s, b, Op::Pow, five))
            },
            Op::Mul,
            ops::ERR_DEGREE,
        ),
        (|s| (linear(s, 50, 0), linear(s, 50, 0)), Op::Add, ops::ERR_BOXES),
        // Resultado cabe (x² − 961), mas nascem 32 × 32 = 1024 cópias.
        (|s| (linear(s, 1, 31), linear(s, 1, -31)), Op::Mul, ops::ERR_TOO_BIG),
        // Resultado cabe (−99), mas a abertura deixa 891 caixas abertas + 990 pontos.
        (|s| (linear(s, 99, -990), num(s, 9)), Op::Subst, ops::ERR_TOO_BIG),
    ];
    for (build, op, msg) in cases {
        let mut s = algebra();
        let (a, b) = build(&mut s);
        let before = s.clone();
        assert_eq!(s.assemble(a, op, b), Err(msg.to_string()), "{msg}");
        assert_eq!(s, before);
    }
}

#[test]
fn integers_module_keeps_v1_rules() {
    let mut s = Scene::default();
    assert_eq!(s.create_var(0.0, 0.0), Err(ops::ERR_MODULE.to_string()));
    let (a, b) = (num(&mut s, 2), num(&mut s, 3));
    let before = s.clone();
    assert_eq!(s.assemble(a, Op::Pow, b), Err(ops::ERR_MODULE.to_string()));
    assert_eq!(s.assemble(a, Op::Subst, b), Err(ops::ERR_MODULE.to_string()));
    let m6 = num(&mut s, -6);
    assert_eq!(
        s.assemble(m6, Op::Div, b),
        Err(ops::ERR_DIV_NATURAL.to_string())
    );
    s.delete_cells(&[m6]).unwrap();
    assert_eq!(s.top_level(), before.top_level());
}

/// A = a·x + b contra B = k, para todas as operações onde valem (ESPEC-v2 §5.3).
#[test]
fn linear_against_numbers() {
    for a in -3..=3 {
        for b in -3..=3 {
            {
                let mut s = algebra();
                let p = linear(&mut s, a, b);
                let pv = value(&s, p);
                let m = neg(&mut s, p);
                assert_eq!(value(&s, m), pv.neg());
            }
            for k in -3..=3 {
                for op in [Op::Add, Op::Sub, Op::Mul, Op::Div, Op::Subst] {
                    let mut s = algebra();
                    let (p, kc) = (linear(&mut s, a, b), num(&mut s, k));
                    let pv = value(&s, p);
                    let valid = match op {
                        Op::Div => k > 0 && (a % k == 0 && b % k == 0 || a == 0 && b >= 0),
                        Op::Subst => a != 0,
                        _ => true,
                    };
                    if !valid {
                        let before = s.clone();
                        assert!(s.assemble(p, op, kc).is_err(), "{pv} {op:?} {k}");
                        assert_eq!(s, before);
                        continue;
                    }
                    let m = run(&mut s, p, op, kc);
                    let mv = value(&s, m);
                    for t in -2..=2 {
                        let expected = match op {
                            Op::Add => at(&pv, t) + k,
                            Op::Sub => at(&pv, t) - k,
                            Op::Mul => at(&pv, t) * k,
                            Op::Div if a == 0 => b.div_euclid(k),
                            Op::Div => at(&pv, t) / k,
                            _ => at(&pv, k),
                        };
                        assert_eq!(at(&mv, t), expected, "{pv} {op:?} {k} em x = {t}");
                    }
                }
            }
        }
    }
}

/// (a·x + b) op (c·x + d), e cada resultado com caixas aberto em x = n.
#[test]
fn linear_against_linear() {
    for a in -2..=2 {
        for b in -2..=2 {
            for c in -2..=2 {
                for d in -2..=2 {
                    for op in [Op::Add, Op::Sub, Op::Mul] {
                        let mut s = algebra();
                        let (p, q) = (linear(&mut s, a, b), linear(&mut s, c, d));
                        let (pv, qv) = (value(&s, p), value(&s, q));
                        let m = run(&mut s, p, op, q);
                        let mv = value(&s, m);
                        for t in -2..=2 {
                            let (u, v) = (at(&pv, t), at(&qv, t));
                            let expected = match op {
                                Op::Add => u + v,
                                Op::Sub => u - v,
                                _ => u * v,
                            };
                            assert_eq!(at(&mv, t), expected, "{pv} {op:?} {qv} em x = {t}");
                        }
                        if !mv.has_boxes() {
                            continue;
                        }
                        for n in -2..=2 {
                            let mut s2 = s.clone();
                            let nc = num(&mut s2, n);
                            let r = run(&mut s2, m, Op::Subst, nc);
                            assert_eq!(value(&s2, r), Q::int(at(&mv, n)), "{mv} [x = {n}]");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn powers() {
    let bases: [(i64, i64); 10] = [
        (0, -3),
        (0, -2),
        (0, -1),
        (0, 0),
        (0, 1),
        (0, 2),
        (0, 3),
        (1, 1),
        (1, -1),
        (2, 0),
    ];
    for (a, b) in bases {
        for n in 1..=3 {
            let mut s = algebra();
            let (p, nc) = (linear(&mut s, a, b), num(&mut s, n));
            let pv = value(&s, p);
            let m = run(&mut s, p, Op::Pow, nc);
            let mv = value(&s, m);
            for t in -2..=2 {
                assert_eq!(at(&mv, t), at(&pv, t).pow(n as u32), "({pv})^{n} em x = {t}");
            }
        }
    }
}

fn g(id: u64, sign: Sign, degree: u8) -> Glob {
    Glob {
        id: GlobId(id),
        sign,
        degree,
        parts: 1,
    }
}

fn collapse(ids: &[u64]) -> Step {
    Step::Collapse {
        mother: CellId(0),
        result: ids.iter().map(|&i| GlobId(i)).collect(),
    }
}

#[test]
fn simulate_rejects_bad_degree_steps() {
    let pack = vec![
        vec![Step::Pack {
            globs: vec![GlobId(1)],
            by: 2,
        }],
        vec![collapse(&[1])],
    ];
    let err = simulate(&[g(1, Sign::Pos, 8)], &pack).unwrap_err();
    assert!(err.contains("passou do grau"), "{err}");

    let mixed = vec![vec![Step::Annihilate {
        pairs: vec![(GlobId(1), GlobId(2))],
    }]];
    let err = simulate(&[g(1, Sign::Pos, 1), g(2, Sign::Neg, 0)], &mixed).unwrap_err();
    assert!(err.contains("graus diferentes"), "{err}");

    let dot = vec![vec![Step::Unpack {
        boxes: vec![(GlobId(1), vec![GlobId(5)])],
        flip: false,
    }]];
    let err = simulate(&[g(1, Sign::Pos, 0)], &dot).unwrap_err();
    assert!(err.contains("não uma caixa"), "{err}");

    let uneven = vec![vec![Step::Unpack {
        boxes: vec![
            (GlobId(1), vec![GlobId(5)]),
            (GlobId(2), vec![GlobId(6), GlobId(7)]),
        ],
        flip: false,
    }]];
    let err = simulate(&[g(1, Sign::Pos, 1), g(2, Sign::Pos, 1)], &uneven).unwrap_err();
    assert!(err.contains("quantidades diferentes"), "{err}");
}

#[test]
fn reopening_a_substitution_tells_what_is_inside_the_boxes() {
    use super::scene::Known;
    let known = |label: &str, count, flip| {
        Some(Known {
            label: label.to_string(),
            count,
            flip,
        })
    };
    let mut s = algebra();
    let p = linear(&mut s, 2, 6);
    let four = num(&mut s, 4);
    let m = run(&mut s, p, Op::Subst, four);
    let opened = s.open(&[m]).unwrap();
    assert_eq!(opened.known, known("x = 4", 4, false));
    // Descendo pelo filho 2x + 6, x continua valendo 4.
    let inner = s.open(&[m, p]).unwrap();
    assert_eq!(inner.known, known("x = 4", 4, false));

    let mut s = algebra();
    let (xc, two, minus3) = (x(&mut s), num(&mut s, 2), num(&mut s, -3));
    let sq = run(&mut s, xc, Op::Pow, two);
    // Fora de uma substituição não há valor de x.
    assert_eq!(s.open(&[sq]).unwrap().known, None);
    let m = run(&mut s, sq, Op::Subst, minus3);
    assert_eq!(s.open(&[m]).unwrap().known, known("x = −3", 3, true));
}
