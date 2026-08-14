//! Valoric — the durable kernel, in pure Rust.
//!
//! This crate is a faithful port of the Haxe kernel at `~/Desktop/valoric/kernel`.
//! It owns the typed IR, the pure evaluator, byte-stable canonical serialization,
//! the append-only ledger, and the target-agnostic emit pipeline.
//!
//! # The seam
//!
//! Everything is built around one IR (`ir::App`). The only way to *render* that IR
//! is through the [`emit::Target`] trait — one method per `NodeKind` / `ActionData`
//! constructor. Adding a `NodeKind` variant breaks every `Target` impl at compile
//! time; that property is the difference between a compiler and a generator. Every
//! output format (HTML, React, Svelte, JS, CSS, WGSL, …) is just a `Target` impl.
//!
//! The core is intentionally dependency-free: no wgpu, no windowing, no Iced. Those
//! are shells that *consume* this crate.

pub mod canonical;
pub mod emit;
pub mod gen;
pub mod ir;
pub mod scale;
pub mod types;
