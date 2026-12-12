//! Motor: estado canônico, álgebra e roteiros (ESPEC §2–§4). Não depende do Tauri.

#[cfg(test)]
mod algebra_tests;
#[cfg(test)]
mod group_tests;
pub mod cell;
pub mod expr;
pub mod lesson;
pub mod oficina;
pub mod ops;
pub mod poly;
pub mod q;
pub mod scene;
pub mod script;
pub mod simulate;
