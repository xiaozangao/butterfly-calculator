//! 蝴蝶型几何求解器 (Rust 移植版,与 Python `butterfly_calculator.py` 数值等价)
//!
//! # 概念
//! 一个"蝴蝶型"由 4 个顶点组成:
//! - 顶点 1: 底部左侧 (固定为 (0, 0))
//! - 顶点 3: 底部右侧 (固定在 x 轴上, y=0)
//! - 顶点 4: 顶部左侧
//! - 顶点 2: 顶部右侧
//!
//! 两条"竖边" (边41 = 1↔4, 边23 = 2↔3) 不一定竖直 (axis_aligned 模式下才强制竖直),
//! 两条"斜线" (边43 = 4↔3, 边12 = 1↔2) 在内部交于点 C。
//!
//! # 自由度
//! - 一般四边形: 5 个自由度 (W, x4, y4, x2, y2),至少需要 5 个独立约束才能解
//! - 轴对齐 (axis_aligned=true): 强制 x4=0 且 x2=W,只剩 3 个自由度
//!
//! # 用法
//! ```no_run
//! use butterfly_solver::{Field, solve};
//! use std::collections::HashMap;
//!
//! let mut knowns = HashMap::new();
//! knowns.insert(Field::Angle1, 45.0);
//! knowns.insert(Field::Edge12, 100.0);
//! knowns.insert(Field::Edge43, 100.0);
//!
//! let geom = solve(&knowns, true).unwrap();
//! assert!((geom.w - 70.71067).abs() < 1e-3);
//! ```

mod bearing;
mod geometry;
mod solver;

pub use bearing::vector_to_bearing;
pub use geometry::ButterflyGeometry;
pub use solver::{solve, Field, SolverError};
