//! Comandos Tauri (ESPEC §6). Regra de negócio violada vira status de erro, nunca `Err`.

use std::collections::BTreeMap;
use std::sync::Mutex;

use tauri::State;

use crate::dto::{
    EvalDto, GuessDto, LevelDto, ModuleDto, OpDto, OpenDto, ReactionDto, SceneDto, StatusDto,
};
use crate::engine::cell::CellId;
use crate::engine::ops::Module;
use crate::engine::scene::{Guess, Scene};
use crate::engine::script::Script;

/// Uma cena por módulo; trocar de módulo guarda a cena do anterior (ESPEC-v2 §11).
#[derive(Debug, Default)]
pub struct Workspace {
    module: Module,
    scenes: BTreeMap<Module, Scene>,
}

impl Workspace {
    pub fn scene(&mut self) -> &mut Scene {
        let m = self.module;
        self.scenes.entry(m).or_insert_with(|| {
            let mut s = Scene::new(m);
            // Sorteio da Caixa-mistério: semente do relógio (nos testes, a fixa da cena).
            if !cfg!(test) {
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(1, |d| d.as_nanos() as u64);
                s.seed(nanos);
            }
            s
        })
    }

    pub fn set_module(&mut self, module: Module) -> &mut Scene {
        self.module = module;
        self.scene()
    }
}

pub type SceneState = Mutex<Workspace>;

/// Monta a resposta: erro tem prioridade; senão o status da própria cena.
pub fn respond<T>(scene: &Scene, result: Result<T, String>) -> SceneDto {
    let status = match result {
        Ok(_) => scene.status().into(),
        Err(message) => StatusDto {
            level: LevelDto::Error,
            message,
        },
    };
    SceneDto::new(scene, status)
}

fn with_scene<T>(
    state: State<'_, SceneState>,
    f: impl FnOnce(&mut Scene) -> Result<T, String>,
) -> SceneDto {
    let mut ws = state.lock().unwrap_or_else(|e| e.into_inner());
    let scene = ws.scene();
    let result = f(scene);
    respond(scene, result)
}

#[tauri::command]
pub fn set_module(state: State<'_, SceneState>, module: ModuleDto) -> SceneDto {
    let mut ws = state.lock().unwrap_or_else(|e| e.into_inner());
    let scene = ws.set_module(module.into());
    respond(scene, Ok::<(), String>(()))
}

#[tauri::command]
pub fn get_scene(state: State<'_, SceneState>) -> SceneDto {
    with_scene(state, |_| Ok(()))
}

#[tauri::command]
pub fn create_cell(
    state: State<'_, SceneState>,
    value: i64,
    x: f64,
    y: f64,
    parts: Option<u8>,
) -> SceneDto {
    with_scene(state, |s| s.create_pieces(value, parts.unwrap_or(1), x, y))
}

/// Lupa (ESPEC-v2 §10.1): uma reação da própria célula.
#[tauri::command]
pub fn refine(state: State<'_, SceneState>, cell: u64, parts: u8) -> EvalDto {
    let mut ws = state.lock().unwrap_or_else(|e| e.into_inner());
    transform_dto(ws.scene(), CellId(cell), |s, id| s.refine(id, parts))
}

/// Juntar: uma reação da própria célula.
#[tauri::command]
pub fn coarsen(state: State<'_, SceneState>, cell: u64) -> EvalDto {
    let mut ws = state.lock().unwrap_or_else(|e| e.into_inner());
    transform_dto(ws.scene(), CellId(cell), Scene::coarsen)
}

/// Simplificar (ESPEC-v2 §10.2): uma reação da própria célula.
#[tauri::command]
pub fn simplify(state: State<'_, SceneState>, cell: u64) -> EvalDto {
    let mut ws = state.lock().unwrap_or_else(|e| e.into_inner());
    transform_dto(ws.scene(), CellId(cell), Scene::simplify)
}

pub fn transform_dto(
    scene: &mut Scene,
    id: CellId,
    f: impl FnOnce(&mut Scene, CellId) -> Result<Script, String>,
) -> EvalDto {
    match f(scene, id) {
        Ok(script) => EvalDto {
            scene: respond(scene, Ok::<(), String>(())),
            reactions: vec![ReactionDto { mother: id.0, script }],
        },
        Err(e) => EvalDto {
            scene: respond(scene, Err::<(), String>(e)),
            reactions: vec![],
        },
    }
}

#[tauri::command]
pub fn create_var(state: State<'_, SceneState>, x: f64, y: f64) -> SceneDto {
    with_scene(state, |s| s.create_var(x, y))
}

#[tauri::command]
pub fn move_cell(state: State<'_, SceneState>, id: u64, x: f64, y: f64) -> SceneDto {
    with_scene(state, |s| s.move_cell(CellId(id), x, y))
}

#[tauri::command]
pub fn delete_cells(state: State<'_, SceneState>, ids: Vec<u64>) -> SceneDto {
    let ids: Vec<CellId> = ids.into_iter().map(CellId).collect();
    with_scene(state, |s| s.delete_cells(&ids))
}

#[tauri::command]
pub fn assemble(state: State<'_, SceneState>, a: u64, op: OpDto, b: u64) -> SceneDto {
    with_scene(state, |s| s.assemble(CellId(a), op.into(), CellId(b)))
}

#[tauri::command]
pub fn assemble_neg(state: State<'_, SceneState>, a: u64) -> SceneDto {
    with_scene(state, |s| s.assemble_neg(CellId(a)))
}

#[tauri::command]
pub fn cancel_assembly(state: State<'_, SceneState>, mother: u64) -> SceneDto {
    with_scene(state, |s| s.cancel_assembly(CellId(mother)))
}

#[tauri::command]
pub fn assemble_equation(state: State<'_, SceneState>, a: u64, b: u64) -> SceneDto {
    with_scene(state, |s| s.assemble_equation(CellId(a), CellId(b)))
}

#[tauri::command]
pub fn check_equation(state: State<'_, SceneState>, equation: u64) -> SceneDto {
    with_scene(state, |s| s.check_equation(CellId(equation)))
}

#[tauri::command]
pub fn new_challenge(state: State<'_, SceneState>, level: u8, x: f64, y: f64) -> SceneDto {
    with_scene(state, |s| s.new_challenge(level, x, y))
}

#[tauri::command]
pub fn guess(state: State<'_, SceneState>, value: i64) -> GuessDto {
    let mut ws = state.lock().unwrap_or_else(|e| e.into_inner());
    guess_dto(ws.scene(), value)
}

/// Errou → status "não é n" (amarelo); acertou → "acertou! ? = n" (verde) e os roteiros.
pub fn guess_dto(scene: &mut Scene, value: i64) -> GuessDto {
    let mut assembled = None;
    let (status, correct, reactions) = match scene.guess(value) {
        Ok(Guess::Wrong) => (
            StatusDto {
                level: LevelDto::Warning,
                message: format!("não é {}", crate::engine::q::Q::int(value)),
            },
            false,
            vec![],
        ),
        Ok(Guess::Right {
            assembled: before,
            reactions,
            ..
        }) => {
            assembled = Some(SceneDto::new(&before, before.status().into()));
            (
                StatusDto {
                    level: LevelDto::Ok,
                    message: format!("acertou! ? = {}", crate::engine::q::Q::int(value)),
                },
                true,
                reactions
                    .into_iter()
                    .map(|(m, script)| ReactionDto { mother: m.0, script })
                    .collect(),
            )
        }
        Err(message) => (
            StatusDto {
                level: LevelDto::Error,
                message,
            },
            false,
            vec![],
        ),
    };
    GuessDto {
        scene: SceneDto::new(scene, status),
        assembled,
        correct,
        reactions,
    }
}

#[tauri::command]
pub fn evaluate(state: State<'_, SceneState>, mother: u64) -> EvalDto {
    let mut ws = state.lock().unwrap_or_else(|e| e.into_inner());
    evaluate_dto(ws.scene(), CellId(mother))
}

/// `mother` pode ser uma balança: um roteiro por lado montado.
pub fn evaluate_dto(scene: &mut Scene, mother: CellId) -> EvalDto {
    let result = if scene.equation(mother).is_some() {
        scene.evaluate_equation(mother)
    } else {
        scene.evaluate(mother).map(|script| vec![(mother, script)])
    };
    match result {
        Ok(list) => EvalDto {
            scene: respond(scene, Ok::<(), String>(())),
            reactions: list
                .into_iter()
                .map(|(m, script)| ReactionDto { mother: m.0, script })
                .collect(),
        },
        Err(e) => EvalDto {
            scene: respond(scene, Err::<(), String>(e)),
            reactions: vec![],
        },
    }
}

#[tauri::command]
pub fn open_cell(state: State<'_, SceneState>, path: Vec<u64>) -> OpenDto {
    let mut ws = state.lock().unwrap_or_else(|e| e.into_inner());
    open_dto(ws.scene(), &path)
}

pub fn open_dto(scene: &Scene, path: &[u64]) -> OpenDto {
    let path: Vec<CellId> = path.iter().copied().map(CellId).collect();
    let result = scene.open(&path);
    let mut opened: Option<crate::dto::OpenedDto> = result.as_ref().ok().map(Into::into);
    if scene.module() == Module::Mystery
        && let Some(o) = &mut opened
    {
        o.mother.mystery();
        for c in &mut o.children {
            c.mystery();
        }
    }
    OpenDto {
        status: respond(scene, result).status,
        opened,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::{CellKind, SignDto};
    use crate::engine::expr::Op;

    #[test]
    fn each_module_keeps_its_own_scene() {
        let mut ws = Workspace::default();
        ws.scene().create_cell(3, 0.0, 0.0).unwrap();
        let r = ws.scene().create_var(0.0, 0.0);
        assert_eq!(respond(ws.scene(), r).status.message, "não disponível neste módulo");

        let alg = ws.set_module(ModuleDto::Algebra.into());
        assert!(alg.top_level().is_empty());
        alg.create_var(0.0, 0.0).unwrap();
        let dto = respond(alg, Ok::<(), String>(()));
        assert_eq!(dto.module, ModuleDto::Algebra);
        assert_eq!(dto.cells[0].label, "x");
        assert_eq!(dto.cells[0].globs[0].degree, 1);

        let int = ws.set_module(ModuleDto::Integers.into());
        let dto = respond(int, Ok::<(), String>(()));
        assert_eq!(dto.module, ModuleDto::Integers);
        assert_eq!(dto.cells.len(), 1);
        assert_eq!(dto.cells[0].label, "3");
        assert_eq!(ws.set_module(Module::Algebra).top_level().len(), 1);
    }

    #[test]
    fn created_cells_reach_the_front() {
        let mut s = Scene::default();
        let r = s.create_cell(-3, 10.0, 20.0);
        let dto = respond(&s, r);
        assert_eq!(dto.status.level, LevelDto::Ok);
        let [c] = &dto.cells[..] else {
            panic!("esperava uma célula");
        };
        assert_eq!(c.value, "−3");
        assert_eq!(c.label, "−3");
        assert_eq!((c.x, c.y), (10.0, 20.0));
        assert_eq!(c.kind, CellKind::Loose);
        assert!(c.top_level);
        assert_eq!(c.globs.len(), 3);
        assert!(c.globs.iter().all(|g| g.sign == SignDto::Neg));
    }

    #[test]
    fn rule_error_becomes_error_status_with_scene_unchanged() {
        let mut s = Scene::default();
        let r = s.create_cell(1, 0.0, 0.0);
        let before = respond(&s, r);
        let r = s.create_cell(1000, 0.0, 0.0);
        let after = respond(&s, r);
        assert_eq!(after.status.level, LevelDto::Error);
        assert_eq!(after.status.message, "valor grande demais para visualizar");
        assert_eq!(after.cells, before.cells);

        let r = s.move_cell(CellId(99), 0.0, 0.0);
        assert_eq!(respond(&s, r).status.level, LevelDto::Error);
    }

    #[test]
    fn warning_with_two_loose_items() {
        let mut s = Scene::default();
        s.create_cell(3, 0.0, 0.0).unwrap();
        let r = s.create_cell(5, 0.0, 0.0);
        let dto = respond(&s, r);
        assert_eq!(dto.status.level, LevelDto::Warning);
        assert_eq!(
            dto.status.message,
            "2 valores soltos: não formam uma única expressão"
        );
    }

    #[test]
    fn move_and_delete() {
        let mut s = Scene::default();
        let a = s.create_cell(3, 0.0, 0.0).unwrap();
        s.create_cell(5, 0.0, 0.0).unwrap();
        let r = s.move_cell(a, 7.5, -2.0);
        let dto = respond(&s, r);
        assert_eq!((dto.cells[0].x, dto.cells[0].y), (7.5, -2.0));
        let r = s.delete_cells(&[a]);
        let dto = respond(&s, r);
        assert_eq!(dto.cells.len(), 1);
        assert_eq!(dto.cells[0].label, "5");
        assert_eq!(dto.status.level, LevelDto::Ok);
    }

    #[test]
    fn assembled_and_evaluated_cells_are_described() {
        let mut s = Scene::default();
        let (a, b) = (
            s.create_cell(7, 0.0, 0.0).unwrap(),
            s.create_cell(2, 0.0, 0.0).unwrap(),
        );
        let m = s.assemble(a, Op::Div, b).unwrap();
        let dto = respond(&s, Ok::<(), String>(()));
        let mother = dto.cells.iter().find(|c| c.id == m.0).unwrap();
        assert_eq!(mother.kind, CellKind::Assembled);
        assert_eq!(mother.children, vec![a.0, b.0]);
        assert_eq!(mother.op_symbol.as_deref(), Some("÷"));
        assert_eq!(mother.label, "7 ÷ 2");
        assert!(
            dto.cells
                .iter()
                .filter(|c| c.id != m.0)
                .all(|c| !c.top_level)
        );

        s.evaluate(m).unwrap();
        let dto = respond(&s, Ok::<(), String>(()));
        assert_eq!(dto.cells.len(), 2);
        let rest = dto.cells.iter().find(|c| c.tag.is_some()).unwrap();
        assert_eq!(rest.kind, CellKind::Evaluated);
        assert_eq!(rest.label, "resto de 7 ÷ 2 = 1");
        assert_eq!(rest.identity.as_deref(), Some("7 = 2 × 3 + 1"));
    }

    #[test]
    fn op_comes_from_front_as_lowercase_name() {
        let ops: Vec<OpDto> =
            serde_json::from_str(r#"["add","sub","mul","div","pow","subst"]"#).unwrap();
        let ops: Vec<Op> = ops.into_iter().map(Op::from).collect();
        assert_eq!(ops, vec![Op::Add, Op::Sub, Op::Mul, Op::Div, Op::Pow, Op::Subst]);
        assert!(serde_json::from_str::<OpDto>(r#""mod""#).is_err());
    }

    #[test]
    fn assemble_then_evaluate() {
        let mut s = Scene::default();
        let (a, b) = (
            s.create_cell(3, 0.0, 0.0).unwrap(),
            s.create_cell(5, 0.0, 0.0).unwrap(),
        );
        let r = s.assemble(a, OpDto::Add.into(), b);
        let m = r.clone().unwrap();
        let dto = respond(&s, r);
        assert_eq!(dto.status.level, LevelDto::Ok);
        let r = s.evaluate(m);
        let dto = respond(&s, r);
        let [c] = &dto.cells[..] else {
            panic!("esperava só a célula avaliada");
        };
        assert_eq!(c.id, m.0);
        assert_eq!(c.kind, CellKind::Evaluated);
        assert_eq!(c.label, "3 + 5 = 8");
        assert_eq!(c.op_symbol, None);
    }

    #[test]
    fn opposite_mother_uses_minus_symbol() {
        let mut s = Scene::default();
        let a = s.create_cell(3, 0.0, 0.0).unwrap();
        let m = s.assemble_neg(a).unwrap();
        let dto = respond(&s, Ok::<(), String>(()));
        let mother = dto.cells.iter().find(|c| c.id == m.0).unwrap();
        assert_eq!(mother.op_symbol.as_deref(), Some("−"));
        assert_eq!(mother.label, "−(3)");
    }

    #[test]
    fn invalid_division_is_error_status_with_scene_unchanged() {
        for (a, b, msg) in [
            (6, 0, "não existe divisão por zero"),
            (-6, 2, "v1: divisão só com naturais"),
        ] {
            let mut s = Scene::default();
            let (ca, cb) = (
                s.create_cell(a, 0.0, 0.0).unwrap(),
                s.create_cell(b, 0.0, 0.0).unwrap(),
            );
            let before = respond(&s, Ok::<(), String>(())).cells;
            let r = s.assemble(ca, OpDto::Div.into(), cb);
            let dto = respond(&s, r);
            assert_eq!(dto.status.level, LevelDto::Error);
            assert_eq!(dto.status.message, msg);
            assert_eq!(dto.cells, before);
        }
    }

    #[test]
    fn cancel_and_evaluate_errors() {
        let mut s = Scene::default();
        let (a, b) = (
            s.create_cell(3, 1.0, 2.0).unwrap(),
            s.create_cell(5, 3.0, 4.0).unwrap(),
        );
        let before = respond(&s, Ok::<(), String>(())).cells;
        let m = s.assemble(a, OpDto::Sub.into(), b).unwrap();
        let r = s.cancel_assembly(m);
        assert_eq!(respond(&s, r).cells, before);

        let r = s.evaluate(a);
        let dto = respond(&s, r);
        assert_eq!(dto.status.level, LevelDto::Error);
        assert_eq!(dto.status.message, "essa célula não está montada");
        let r = s.cancel_assembly(a);
        assert_eq!(respond(&s, r).status.level, LevelDto::Error);
    }

    #[test]
    fn evaluate_sends_script_as_tagged_json() {
        let mut s = Scene::default();
        let (a, b) = (
            s.create_cell(1, 0.0, 0.0).unwrap(),
            s.create_cell(-1, 0.0, 0.0).unwrap(),
        );
        let m = s.assemble(a, OpDto::Add.into(), b).unwrap();
        let dto = evaluate_dto(&mut s, m);
        assert_eq!(dto.scene.status.level, LevelDto::Ok);
        assert_eq!(dto.scene.cells[0].label, "1 + (−1) = 0");
        assert_eq!(dto.reactions.len(), 1);
        assert_eq!(dto.reactions[0].mother, m.0);
        let json = serde_json::to_value(&dto.reactions[0].script).unwrap();
        let expected = serde_json::json!([
            [{ "type": "wrap", "mother": m.0, "children": [a.0, b.0] }],
            [{ "type": "merge", "globs": [2], "into": a.0 }],
            [{ "type": "annihilate", "pairs": [[1, 2]] }],
            [{ "type": "collapse", "mother": m.0, "result": [] }],
        ]);
        assert_eq!(json, expected);

        let dto = evaluate_dto(&mut s, m);
        assert_eq!(dto.scene.status.level, LevelDto::Error);
        assert!(dto.reactions.is_empty());
    }

    #[test]
    fn equation_reaches_the_front_with_one_reaction_per_side() {
        let mut ws = Workspace::default();
        let s = ws.set_module(Module::Algebra);
        let x = s.create_var(0.0, 0.0).unwrap();
        let five = s.create_cell(5, 0.0, 0.0).unwrap();
        let eq = s.assemble_equation(x, five).unwrap();
        let three = s.create_cell(3, 0.0, 0.0).unwrap();
        s.assemble(eq, OpDto::Add.into(), three).unwrap();
        let dto = respond(s, Ok::<(), String>(()));
        let e = &dto.equations[0];
        assert_eq!((e.id, e.label.as_str(), e.top_level), (eq.0, "x + 3 = 5 + 3", true));
        assert_eq!((e.verdict.clone(), e.checkable), (None, false));
        assert!(dto.cells.iter().all(|c| !c.top_level));

        let r = evaluate_dto(s, eq);
        let mothers: Vec<u64> = r.reactions.iter().map(|x| x.mother).collect();
        assert_eq!(mothers, vec![e.left, e.right]);
        let e = &r.scene.equations[0];
        assert_eq!(e.label, "x + 3 = 8");
        assert_eq!(e.verdict, None);

        let s = ws.scene();
        let three = s.create_cell(3, 0.0, 0.0).unwrap();
        s.assemble(eq, OpDto::Sub.into(), three).unwrap();
        let r = evaluate_dto(s, eq);
        let e = &r.scene.equations[0];
        let ok = StatusDto { level: LevelDto::Ok, message: "x = 5".into() };
        assert_eq!((e.verdict.clone(), e.checkable), (Some(ok.clone()), true));
        assert_eq!(r.scene.status, ok);
    }

    #[test]
    fn mystery_keeps_the_secret_until_the_right_guess() {
        let mut ws = Workspace::default();
        let s = ws.set_module(ModuleDto::Mystery.into());
        let eq = s.new_challenge(1, 0.0, 0.0).unwrap();
        let dto = respond(s, Ok::<(), String>(()));
        assert_eq!(dto.module, ModuleDto::Mystery);
        let game = dto.game.clone().unwrap();
        assert!(game.active && !game.solved && game.secret.is_none());
        assert_eq!(dto.cells.len(), 2, "só os dois lados: nada que guarde o segredo");
        let e = &dto.equations[0];
        assert!(e.label.starts_with("? + "), "{}", e.label);
        let left = dto.cells.iter().find(|c| c.id == e.left).unwrap();
        assert!(left.label.starts_with("? + ") && left.value.starts_with("? + "));

        // O valor do lado direito menos a é o segredo; acha-o como o jogador faria.
        let right: i64 = dto.cells.iter().find(|c| c.id == e.right).unwrap().value.parse().unwrap();
        let a: i64 = left.value.trim_start_matches("? + ").parse().unwrap();
        let n = right - a;
        let wrong = guess_dto(ws.scene(), if n == 9 { 1 } else { n + 1 });
        assert!(!wrong.correct && wrong.reactions.is_empty());
        assert_eq!(wrong.scene.status.level, LevelDto::Warning);
        assert!(wrong.scene.status.message.starts_with("não é "));
        assert_eq!(wrong.scene.game.unwrap().secret, None);

        let right = guess_dto(ws.scene(), n);
        assert!(right.correct);
        let assembled = right.assembled.as_ref().unwrap();
        assert_eq!(assembled.game.as_ref().unwrap().secret, None);
        let mother = assembled.cells.iter().find(|c| c.id == right.reactions[0].mother).unwrap();
        assert!(mother.label.contains("? = "), "{}", mother.label);
        assert_eq!(mother.op_symbol.as_deref(), Some("? ="));
        assert_eq!(right.reactions.len(), 1);
        assert_eq!(right.scene.status.message, format!("acertou! ? = {n}"));
        let game = right.scene.game.clone().unwrap();
        assert_eq!((game.secret, game.score, game.streak, game.solved), (Some(n), 1, 1, true));
        let e = &right.scene.equations[0];
        assert_eq!(e.id, eq.0);
        let v = right_value(&right.scene, e.right);
        assert_eq!(e.label, format!("{v} = {v}"));
        assert!(!e.checkable);
        assert_eq!(e.verdict.as_ref().unwrap().message, format!("? = {n} confere"));
        assert_eq!(respond(ws.scene(), Ok::<(), String>(())).status.message, format!("? = {n} confere"));

        let other = ws.set_module(Module::Algebra);
        assert_eq!(respond(other, Ok::<(), String>(())).game, None);

        let s = ws.set_module(Module::Mystery);
        s.new_challenge(3, 0.0, 0.0).unwrap();
        let dto = respond(s, Ok::<(), String>(()));
        let label = &dto.equations[0].label;
        assert!(label.contains(" × ? + ") && !label.contains('x'), "{label}");
    }

    fn right_value(scene: &SceneDto, id: u64) -> String {
        scene.cells.iter().find(|c| c.id == id).unwrap().value.clone()
    }

    #[test]
    fn fractions_reach_the_front_with_piece_sizes() {
        let mut ws = Workspace::default();
        let s = ws.set_module(ModuleDto::Fractions.into());
        let half = s.create_pieces(1, 2, 0.0, 0.0).unwrap();
        let dto = respond(s, Ok::<(), String>(()));
        assert_eq!(dto.module, ModuleDto::Fractions);
        assert_eq!((dto.cells[0].label.as_str(), dto.cells[0].globs[0].parts), ("1/2", 2));

        let r = transform_dto(ws.scene(), half, |s, id| s.refine(id, 6));
        assert_eq!(r.reactions.len(), 1);
        assert_eq!(r.reactions[0].mother, half.0);
        assert!(r.scene.cells[0].globs.iter().all(|g| g.parts == 6));
        assert_eq!(r.scene.status.level, LevelDto::Ok);

        let r = transform_dto(ws.scene(), half, Scene::coarsen);
        assert!(r.reactions.is_empty());
        assert_eq!(r.scene.status.message, "não há peças para formar um inteiro");
    }

    /// (1 + 7) × 2 avaliado em dois passos; devolve (cena, 16, 8, roteiro do ×).
    fn sixteen() -> (Scene, CellId, CellId, crate::engine::script::Script) {
        let mut s = Scene::default();
        let (one, seven) = (
            s.create_cell(1, 0.0, 0.0).unwrap(),
            s.create_cell(7, 0.0, 0.0).unwrap(),
        );
        let eight = s.assemble(one, OpDto::Add.into(), seven).unwrap();
        s.evaluate(eight).unwrap();
        let two = s.create_cell(2, 0.0, 0.0).unwrap();
        let m = s.assemble(eight, OpDto::Mul.into(), two).unwrap();
        let script = s.evaluate(m).unwrap();
        (s, m, eight, script)
    }

    fn labels(cells: &[crate::dto::CellDto]) -> Vec<&str> {
        cells.iter().map(|c| c.label.as_str()).collect()
    }

    #[test]
    fn open_shows_children_and_the_same_script() {
        let (s, m, eight, script) = sixteen();
        let before = s.clone();
        let dto = open_dto(&s, &[m.0]);
        assert_ne!(dto.status.level, LevelDto::Error);
        let o = dto.opened.unwrap();
        assert_eq!(o.mother.id, m.0);
        assert_eq!(o.mother.kind, CellKind::Assembled);
        assert_eq!(o.mother.label, "(1 + 7) × 2");
        assert_eq!(o.mother.op_symbol.as_deref(), Some("×"));
        assert_eq!(o.mother.children, vec![eight.0, o.children[1].id]);
        assert_eq!(labels(&o.children), ["1 + 7 = 8", "2"]);
        assert_eq!(o.children[0].kind, CellKind::Evaluated);
        assert_eq!(o.script, script);
        assert_eq!(s, before);
    }

    #[test]
    fn open_is_recursive() {
        let (s, m, eight, _) = sixteen();
        let o = open_dto(&s, &[m.0, eight.0]).opened.unwrap();
        assert_eq!(o.mother.label, "1 + 7");
        assert_eq!(labels(&o.children), ["1", "7"]);
        assert!(o.children.iter().all(|c| c.kind == CellKind::Loose));
    }

    #[test]
    fn open_errors() {
        let (mut s, m, eight, _) = sixteen();
        let loose = s.create_cell(3, 0.0, 0.0).unwrap();
        let before = s.clone();
        let cases: [(&[u64], &str); 5] = [
            (&[loose.0], "essa célula não tem história"),
            (&[m.0, eight.0, 1], "essa célula não tem história"),
            (&[eight.0], "célula inexistente"),
            (&[m.0, 999], "caminho inválido"),
            (&[], "caminho inválido"),
        ];
        for (path, msg) in cases {
            let dto = open_dto(&s, path);
            assert_eq!(dto.status.level, LevelDto::Error, "{path:?}");
            assert_eq!(dto.status.message, msg, "{path:?}");
            assert_eq!(dto.opened, None);
        }
        assert_eq!(s, before);
    }

    #[test]
    fn remainder_opens_the_division() {
        let mut s = Scene::default();
        let (a, b) = (
            s.create_cell(7, 0.0, 0.0).unwrap(),
            s.create_cell(2, 0.0, 0.0).unwrap(),
        );
        let m = s.assemble(a, OpDto::Div.into(), b).unwrap();
        let script = s.evaluate(m).unwrap();
        let rest = s.cells().find(|c| c.tag.is_some()).unwrap().id;
        for id in [m, rest] {
            let o = open_dto(&s, &[id.0]).opened.unwrap();
            assert_eq!(o.mother.id, m.0);
            assert_eq!(o.mother.label, "7 ÷ 2");
            assert_eq!(labels(&o.children), ["7", "2"]);
            assert_eq!(o.script, script);
        }
    }
}
