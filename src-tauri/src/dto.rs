//! Formato de fio entre Rust e front (ESPEC §6). O front só desenha o que chega aqui.

use serde::{Deserialize, Serialize};

use crate::engine::cell::{Cell, CellState, Sign};
use crate::engine::expr::Op;
use crate::engine::lesson::{Frac, Lesson, Topic};
use crate::engine::oficina::node::Node;
use crate::engine::oficina::typst::Part;
use crate::engine::oficina::{Step, Topic as Sheet};
use crate::engine::ops::Module;
use crate::engine::scene::{Equation, Game, Known, Level, Opened, Scene, Status, Verdict};
use crate::engine::script::Script;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SignDto {
    Pos,
    Neg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CellKind {
    Loose,
    Assembled,
    Evaluated,
}

/// Operação binária pedida pelo front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OpDto {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Subst,
}

impl From<OpDto> for Op {
    fn from(op: OpDto) -> Op {
        match op {
            OpDto::Add => Op::Add,
            OpDto::Sub => Op::Sub,
            OpDto::Mul => Op::Mul,
            OpDto::Div => Op::Div,
            OpDto::Pow => Op::Pow,
            OpDto::Subst => Op::Subst,
        }
    }
}

/// Módulos disponíveis no front (ESPEC-v2 §2); Caixa-mistério e Frações chegam nos seus marcos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModuleDto {
    Integers,
    Algebra,
    Mystery,
    Fractions,
}

impl From<ModuleDto> for Module {
    fn from(m: ModuleDto) -> Module {
        match m {
            ModuleDto::Integers => Module::Integers,
            ModuleDto::Algebra => Module::Algebra,
            ModuleDto::Mystery => Module::Mystery,
            ModuleDto::Fractions => Module::Fractions,
        }
    }
}

impl From<Module> for ModuleDto {
    fn from(m: Module) -> ModuleDto {
        match m {
            Module::Algebra => ModuleDto::Algebra,
            Module::Mystery => ModuleDto::Mystery,
            Module::Fractions => ModuleDto::Fractions,
            Module::Integers => ModuleDto::Integers,
        }
    }
}

/// Caixa-mistério (ESPEC-v2 §9): a caixa é `?` nos textos de matemática; `2x` vira `2 × ?`.
fn mystery_math(s: &str) -> String {
    let mut out = String::new();
    let mut prev = ' ';
    for c in s.chars() {
        if c == 'x' {
            if prev.is_ascii_digit() {
                out.push_str(" × ");
            }
            out.push('?');
        } else {
            out.push(c);
        }
        prev = c;
    }
    out
}

/// Mensagens de status: só o `x =` do veredito (as palavras têm "x", como "expressão").
fn mystery_status(s: &str) -> String {
    s.replace("x =", "? =")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LevelDto {
    Ok,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GlobDto {
    pub id: u64,
    pub sign: SignDto,
    /// 0 = ponto; ≥ 1 = caixa x^grau (ESPEC-v2 §3).
    pub degree: u8,
    /// Tamanho da peça (ESPEC-v2 §10): 1 = inteiro; d = 1/d.
    pub parts: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellDto {
    pub id: u64,
    pub value: String,
    pub label: String,
    pub globs: Vec<GlobDto>,
    pub x: f64,
    pub y: f64,
    pub kind: CellKind,
    /// Filhos de uma mãe montada; vazio nos demais casos.
    pub children: Vec<u64>,
    /// Símbolo da operação de uma mãe montada (`−` também para o oposto).
    pub op_symbol: Option<String>,
    pub top_level: bool,
    pub tag: Option<String>,
    /// `7 = 2 × 3 + 1` para quociente e resto de divisão com resto.
    pub identity: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StatusDto {
    pub level: LevelDto,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneDto {
    pub module: ModuleDto,
    pub cells: Vec<CellDto>,
    pub equations: Vec<EquationDto>,
    /// Só no módulo Caixa-mistério.
    pub game: Option<GameDto>,
    pub status: StatusDto,
    /// Histórico do módulo (ESPEC-v3 §4); preenchido pelos comandos.
    pub can_undo: bool,
    pub can_redo: bool,
}

/// Placar da Caixa-mistério; `secret` só depois do acerto.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GameDto {
    pub level: u8,
    pub score: u32,
    pub streak: u32,
    pub active: bool,
    pub solved: bool,
    pub secret: Option<i64>,
}

impl From<&Game> for GameDto {
    fn from(g: &Game) -> Self {
        GameDto {
            level: g.level,
            score: g.score,
            streak: g.streak,
            active: g.active(),
            solved: g.solved(),
            secret: g.revealed(),
        }
    }
}

/// Resposta de `guess`: errou → `correct` falso, sem roteiros; acertou → um roteiro por lado aberto.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GuessDto {
    pub scene: SceneDto,
    /// Acertou: a cena com os lados montados em `[? = s]`, de onde parte a abertura.
    pub assembled: Option<SceneDto>,
    pub correct: bool,
    pub reactions: Vec<ReactionDto>,
}

/// Balança (ESPEC-v2 §8): `left` e `right` são células da lista (`topLevel: false`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquationDto {
    pub id: u64,
    pub left: u64,
    pub right: u64,
    pub x: f64,
    pub y: f64,
    pub label: String,
    pub top_level: bool,
    /// Ausente durante a montagem e quando não há o que dizer.
    pub verdict: Option<StatusDto>,
    /// Resolvida: o botão Conferir aparece.
    pub checkable: bool,
}

impl EquationDto {
    pub fn new(scene: &Scene, e: &Equation) -> Self {
        let verdict = scene.verdict(e.id);
        EquationDto {
            id: e.id.0,
            left: e.left.0,
            right: e.right.0,
            x: e.x,
            y: e.y,
            label: scene.equation_label(e.id),
            top_level: true,
            verdict: verdict.map(|v| v.status().into()),
            checkable: matches!(verdict, Some(Verdict::Solved(_))),
        }
    }
}

impl From<Status> for StatusDto {
    fn from(s: Status) -> Self {
        let level = match s.level {
            Level::Ok => LevelDto::Ok,
            Level::Warning => LevelDto::Warning,
            Level::Error => LevelDto::Error,
        };
        StatusDto {
            level,
            message: s.message,
        }
    }
}

impl CellDto {
    /// Textos com `?` no lugar de `x` (Caixa-mistério).
    pub fn mystery(&mut self) {
        self.label = mystery_math(&self.label);
        self.value = mystery_math(&self.value);
        self.op_symbol = self.op_symbol.as_deref().map(mystery_math);
    }

    pub fn new(cell: &Cell, top_level: bool) -> Self {
        let (kind, children, op_symbol) = match &cell.state {
            CellState::Loose => (CellKind::Loose, vec![], None),
            CellState::Assembled { op, children } => (
                CellKind::Assembled,
                children.iter().map(|c| c.0).collect(),
                Some(op.map_or("−", Op::symbol).to_string()),
            ),
            CellState::Evaluated { .. } => (CellKind::Evaluated, vec![], None),
        };
        let globs = cell
            .globs
            .iter()
            .map(|g| GlobDto {
                id: g.id.0,
                sign: match g.sign {
                    Sign::Pos => SignDto::Pos,
                    Sign::Neg => SignDto::Neg,
                },
                degree: g.degree,
                parts: g.parts,
            })
            .collect();
        CellDto {
            id: cell.id.0,
            // Montada: o valor só aparece depois do `=` (o Rust guarda o previsto).
            value: match cell.state {
                CellState::Assembled { .. } => cell.label(),
                _ => cell.value.to_string(),
            },
            label: cell.label(),
            globs,
            x: cell.x,
            y: cell.y,
            kind,
            children,
            op_symbol,
            top_level,
            tag: cell.tag.clone(),
            identity: cell.division_identity(),
        }
    }
}

impl SceneDto {
    pub fn new(scene: &Scene, status: StatusDto) -> Self {
        let top = scene.top_level();
        let cells = scene
            .cells()
            .map(|c| CellDto::new(c, top.contains(&c.id)))
            .collect();
        let equations = scene.equations().map(|e| EquationDto::new(scene, e)).collect();
        let mut dto = SceneDto {
            module: scene.module().into(),
            cells,
            equations,
            game: None,
            status,
            can_undo: false,
            can_redo: false,
        };
        if scene.module() == Module::Mystery {
            dto.game = Some(scene.game().into());
            dto.status.message = mystery_status(&dto.status.message);
            for c in &mut dto.cells {
                c.mystery();
            }
            for e in &mut dto.equations {
                e.label = mystery_math(&e.label);
                // Quem confere aqui é o palpite.
                e.checkable = false;
                if let Some(v) = &mut e.verdict {
                    v.message = mystery_status(&v.message);
                }
            }
        }
        dto
    }
}

/// Resposta de `evaluate`: a cena final e um roteiro por mãe avaliada (um por lado numa balança;
/// vazio em erro).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EvalDto {
    pub scene: SceneDto,
    pub reactions: Vec<ReactionDto>,
    /// Grupos (ESPEC-v3 §2): a cena antes de cada reação, que tocam uma depois da outra;
    /// vazio quando tocam juntas (os lados de uma balança) ou é uma só.
    pub stages: Vec<SceneDto>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReactionDto {
    pub mother: u64,
    pub script: Script,
}

/// x conhecido na célula aberta: quantos itens há em cada caixa e se trocam de sinal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KnownDto {
    pub label: String,
    pub count: u64,
    pub flip: bool,
}

impl From<&Known> for KnownDto {
    fn from(k: &Known) -> Self {
        KnownDto {
            label: k.label.clone(),
            count: k.count,
            flip: k.flip,
        }
    }
}

/// Célula aberta: mãe montada (rótulo e símbolo da operação), filhos e roteiro para reexecutar.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenedDto {
    pub mother: CellDto,
    pub children: Vec<CellDto>,
    pub script: Script,
    /// Ausente fora de uma substituição.
    pub known: Option<KnownDto>,
}

impl From<&Opened> for OpenedDto {
    fn from(o: &Opened) -> Self {
        OpenedDto {
            mother: CellDto::new(&o.mother, false),
            children: o.children.iter().map(|c| CellDto::new(c, false)).collect(),
            script: o.script.clone(),
            known: o.known.as_ref().map(Into::into),
        }
    }
}

/// Resposta de `open_cell`: a cena não muda; `opened` ausente em erro.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenDto {
    pub status: StatusDto,
    pub opened: Option<OpenedDto>,
}

/// Tema do modo Por quê? (ESPEC-v4 §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TopicDto {
    FractionOfFraction,
    DivideByWhole,
    DivideByFraction,
    MinusTimesMinus,
    DecimalSquare,
}

impl From<TopicDto> for Topic {
    fn from(t: TopicDto) -> Topic {
        match t {
            TopicDto::FractionOfFraction => Topic::FractionOfFraction,
            TopicDto::DivideByWhole => Topic::DivideByWhole,
            TopicDto::DivideByFraction => Topic::DivideByFraction,
            TopicDto::MinusTimesMinus => Topic::MinusTimesMinus,
            TopicDto::DecimalSquare => Topic::DecimalSquare,
        }
    }
}

/// `[numerador, denominador]`; denominador grande demais vira um que a regra recusa.
pub fn frac([n, d]: [u32; 2]) -> Frac {
    Frac {
        n,
        d: u8::try_from(d).unwrap_or(u8::MAX),
    }
}

/// A aula, ou o erro de regra para a barra de status.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LessonDto {
    pub lesson: Option<Lesson>,
    pub error: Option<String>,
}

/// Oficina (ESPEC-v7): as listas, com cada item já lido em árvore.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SheetDto {
    pub id: String,
    pub title: String,
    pub intro: Vec<Part>,
    /// A tabela de consulta (a primeira linha é o cabeçalho), se a lista tiver uma.
    pub table: Option<Vec<Vec<Node>>>,
    pub levels: Vec<SheetLevelDto>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SheetLevelDto {
    pub name: String,
    pub items: Vec<SheetItemDto>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SheetItemDto {
    pub node: Node,
    /// "com n par", "com n ∈ ℕ"; vazio se não houver.
    pub cond: String,
    /// O enunciado com texto e contas, no lugar de `node` e `cond`.
    pub parts: Option<Vec<Part>>,
}

impl From<&Sheet> for SheetDto {
    fn from(t: &Sheet) -> SheetDto {
        SheetDto {
            id: t.id.to_string(),
            title: t.sheet.title.clone(),
            intro: t.sheet.intro_parts.clone(),
            table: t.sheet.table.clone(),
            levels: t
                .sheet
                .levels
                .iter()
                .map(|l| SheetLevelDto {
                    name: l.name.clone(),
                    items: l
                        .items
                        .iter()
                        .map(|i| SheetItemDto {
                            node: i.node.clone(),
                            cond: i.cond_text.clone(),
                            parts: i.parts.clone(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

/// A solução passo a passo, ou o erro para a barra de status.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SolutionDto {
    pub steps: Option<Vec<Step>>,
    pub error: Option<String>,
}
