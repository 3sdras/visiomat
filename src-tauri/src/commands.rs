//! Comandos Tauri (ESPEC §6). Regra de negócio violada vira status de erro, nunca `Err`.

use std::sync::Mutex;

use tauri::State;

use crate::dto::{LevelDto, SceneDto, StatusDto};
use crate::engine::cell::CellId;
use crate::engine::scene::Scene;

pub type SceneState = Mutex<Scene>;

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
    let mut scene = state.lock().unwrap_or_else(|e| e.into_inner());
    let result = f(&mut scene);
    respond(&scene, result)
}

#[tauri::command]
pub fn get_scene(state: State<'_, SceneState>) -> SceneDto {
    with_scene(state, |_| Ok(()))
}

#[tauri::command]
pub fn create_cell(state: State<'_, SceneState>, value: i64, x: f64, y: f64) -> SceneDto {
    with_scene(state, |s| s.create_cell(value, x, y))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::{CellKind, SignDto};
    use crate::engine::expr::Op;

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
}
