//! Testes do M16 (ESPEC-v3): grupos aninhados avaliados de dentro para fora, ² e ³.

use super::cell::{CellId, CellState, Glob};
use super::expr::Op;
use super::ops::{self, Module};
use super::poly::Poly;
use super::q::Q;
use super::scene::{ERR_GROUP_DEPTH, ERR_GROUP_REMAINDER, Scene};
use super::simulate::simulate;

fn num(s: &mut Scene, v: i64) -> CellId {
    s.create_cell(v, 0.0, 0.0).unwrap()
}

/// `a op b` montado e fechado num grupo.
fn group(s: &mut Scene, a: CellId, op: Op, b: CellId) -> CellId {
    let m = s.assemble(a, op, b).unwrap();
    s.group(m).unwrap();
    m
}

fn sorted(mut globs: Vec<Glob>) -> Vec<Glob> {
    globs.sort_by_key(|g| g.id);
    globs
}

/// `=` com grupos: simula cada nível sobre os filhos da cena de antes e confere com a mãe
/// avaliada na cena seguinte. Devolve as mães na ordem avaliada.
fn evaluate(s: &mut Scene, mother: CellId) -> Vec<CellId> {
    let levels = s.evaluate_nested(mother).unwrap();
    let mut after: Vec<&Scene> = levels.iter().skip(1).map(|(_, _, b)| b).collect();
    after.push(s);
    for ((m, script, before), after) in levels.iter().zip(after) {
        let CellState::Assembled { children, .. } = &before.cell(*m).unwrap().state else {
            panic!("nível {m:?} não estava montado");
        };
        let initial: Vec<Glob> = children
            .iter()
            .flat_map(|c| before.cell(*c).unwrap().globs.clone())
            .collect();
        let out = simulate(&initial, script).unwrap_or_else(|e| panic!("nível {m:?}: {e}"));
        let cell = after.cell(*m).unwrap();
        assert_eq!(sorted(out.result), sorted(cell.globs.clone()), "nível {m:?}");
        assert_eq!(cell.globs.len() as u64, cell.value.items(), "nível {m:?} simplificado");
    }
    levels.into_iter().map(|(m, ..)| m).collect()
}

fn label(s: &Scene, id: CellId) -> String {
    s.cell(id).unwrap().label()
}

#[test]
fn group_is_evaluated_first() {
    let mut s = Scene::default();
    let (two, three, four) = (num(&mut s, 2), num(&mut s, 3), num(&mut s, 4));
    let g = group(&mut s, three, Op::Add, four);
    assert_eq!(label(&s, g), "3 + 4");
    let m = s.assemble(two, Op::Mul, g).unwrap();
    assert_eq!(label(&s, m), "2 × (3 + 4)");
    assert_eq!(evaluate(&mut s, m), vec![g, m]);
    assert_eq!(label(&s, m), "2 × (3 + 4) = 14");
    assert_eq!(s.cell(m).unwrap().value, Poly::from(Q::int(14)));
    assert_eq!(s.top_level(), vec![m]);
    // A história guarda o grupo avaliado, sem os parênteses no próprio rótulo.
    let opened = s.open(&[m]).unwrap();
    assert_eq!(opened.children[1].label(), "3 + 4 = 7");
}

#[test]
fn group_can_come_first_and_keeps_redundant_parentheses() {
    let mut s = Scene::default();
    let (two, three, four) = (num(&mut s, 2), num(&mut s, 3), num(&mut s, 4));
    let g = group(&mut s, two, Op::Mul, three);
    let m = s.assemble(g, Op::Add, four).unwrap();
    assert_eq!(label(&s, m), "(2 × 3) + 4");
    evaluate(&mut s, m);
    assert_eq!(label(&s, m), "(2 × 3) + 4 = 10");
}

#[test]
fn brackets_follow_depth_up_to_three_levels() {
    let mut s = Scene::default();
    let cells: Vec<CellId> = [2, 3, 4, 1, 5].iter().map(|&v| num(&mut s, v)).collect();
    let [two, three, four, one, five] = cells[..] else { unreachable!() };
    let g1 = group(&mut s, four, Op::Sub, one);
    let g2 = group(&mut s, three, Op::Add, g1);
    let g3 = group(&mut s, two, Op::Mul, g2);
    let m = s.assemble(g3, Op::Sub, five).unwrap();
    assert_eq!(label(&s, m), "{2 × [3 + (4 − 1)]} − 5");
    let before = s.clone();
    assert_eq!(s.group(m), Err(ERR_GROUP_DEPTH.to_string()));
    assert_eq!(s, before);
    assert_eq!(evaluate(&mut s, m), vec![g1, g2, g3, m]);
    assert_eq!(label(&s, m), "{2 × [3 + (4 − 1)]} − 5 = 7");
}

#[test]
fn errors_show_up_when_the_group_closes() {
    let mut s = Scene::default();
    let (five, a, b) = (num(&mut s, 5), num(&mut s, 3), num(&mut s, 3));
    let g = group(&mut s, a, Op::Sub, b);
    let before = s.clone();
    assert_eq!(s.assemble(five, Op::Div, g), Err(ops::ERR_DIV_ZERO.to_string()));
    assert_eq!(s, before);

    let mut s = Scene::default();
    let (seven, two) = (num(&mut s, 7), num(&mut s, 2));
    let m = s.assemble(seven, Op::Div, two).unwrap();
    assert_eq!(s.group(m), Err(ERR_GROUP_REMAINDER.to_string()));
    // Sem fechar o grupo, a conta montada não é operando.
    let one = num(&mut s, 1);
    assert!(s.assemble(one, Op::Add, m).is_err());

    let mut s = Scene::new(Module::Fractions);
    let (a, b) = (num(&mut s, 1), num(&mut s, 2));
    let m = s.assemble(a, Op::Add, b).unwrap();
    assert_eq!(s.group(m), Err(ops::ERR_MODULE.to_string()));
}

#[test]
fn opposite_in_the_middle_is_nested() {
    let mut s = Scene::default();
    let (two, three) = (num(&mut s, 2), num(&mut s, 3));
    let n = s.assemble_neg(three).unwrap();
    let m = s.assemble(two, Op::Mul, n).unwrap();
    assert_eq!(label(&s, m), "2 × (−(3))");
    assert_eq!(evaluate(&mut s, m), vec![n, m]);
    assert_eq!(label(&s, m), "2 × (−(3)) = −6");

    // Oposto de um grupo: um par de parênteses só.
    let mut s = Scene::default();
    let (a, b) = (num(&mut s, 3), num(&mut s, 4));
    let g = group(&mut s, a, Op::Add, b);
    let n = s.assemble_neg(g).unwrap();
    assert_eq!(label(&s, n), "−(3 + 4)");
    evaluate(&mut s, n);
    assert_eq!(label(&s, n), "−(3 + 4) = −7");
}

#[test]
fn cancel_undoes_the_whole_tree() {
    let mut s = Scene::default();
    let (two, three, four) = (num(&mut s, 2), num(&mut s, 3), num(&mut s, 4));
    let g = group(&mut s, three, Op::Add, four);
    let m = s.assemble(two, Op::Mul, g).unwrap();
    s.cancel_assembly(m).unwrap();
    assert!(s.settled());
    assert_eq!(s.top_level(), vec![two, three, four]);
}

#[test]
fn square_and_cube_buttons() {
    for (module, v, n, text) in [
        (Module::Integers, 2, 3, "2³ = 8"),
        (Module::Integers, -2, 2, "(−2)² = 4"),
        (Module::Algebra, 3, 2, "3² = 9"),
    ] {
        let mut s = Scene::new(module);
        let a = num(&mut s, v);
        let m = s.assemble_power(a, n).unwrap();
        evaluate(&mut s, m);
        assert_eq!(label(&s, m), text);
    }
    // Potência de um oposto já avaliado.
    let mut s = Scene::default();
    let two = num(&mut s, 2);
    let n = s.assemble_neg(two).unwrap();
    evaluate(&mut s, n);
    let m = s.assemble_power(n, 3).unwrap();
    evaluate(&mut s, m);
    assert_eq!(label(&s, m), "(−(2))³ = −8");
    // Potência de um grupo.
    let mut s = Scene::default();
    let (a, b) = (num(&mut s, 1), num(&mut s, 2));
    let g = group(&mut s, a, Op::Add, b);
    let m = s.assemble_power(g, 2).unwrap();
    assert_eq!(label(&s, m), "(1 + 2)²");
    evaluate(&mut s, m);
    assert_eq!(label(&s, m), "(1 + 2)² = 9");
    // Frações não tem potência: a cena fica como estava.
    let mut s = Scene::new(Module::Fractions);
    let a = num(&mut s, 2);
    let before = s.clone();
    assert_eq!(s.assemble_power(a, 2), Err(ops::ERR_MODULE.to_string()));
    assert_eq!(s, before);
}
