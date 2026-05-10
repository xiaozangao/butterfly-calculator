//! Tauri 后端入口。
//!
//! 暴露一个命令 `solve_butterfly`,把前端发来的已知量丢给 `butterfly_solver::solve`,
//! 然后返回几何 + 派生量(让前端不必自己再算一遍)。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;

use butterfly_solver::{solve, ButterflyGeometry, Field};
use serde::{Deserialize, Serialize};

// ------------------------------------------------------------
// 请求 / 响应 (与前端 JSON 对应)
// ------------------------------------------------------------

#[derive(Deserialize)]
struct SolveRequest {
    knowns: HashMap<Field, f64>,
    axis_aligned: bool,
}

#[derive(Serialize)]
struct SolveResponse {
    geometry: ButterflyGeometry,
    derived:  DerivedValues,
}

#[derive(Serialize)]
struct DerivedValues {
    edge41: f64,
    edge23: f64,
    edge43: f64,
    edge12: f64,
    edge13_full: f64,

    angle1:  f64,
    angle2:  f64,
    angle3:  f64,
    angle4:  f64,
    angle_c: f64,

    seg4_c: f64,
    seg2_c: f64,
    seg1_c: f64,
    seg3_c: f64,

    intersection_c: Option<(f64, f64)>,
}

impl From<&ButterflyGeometry> for DerivedValues {
    fn from(g: &ButterflyGeometry) -> Self {
        DerivedValues {
            edge41:      g.edge41(),
            edge23:      g.edge23(),
            edge43:      g.edge43(),
            edge12:      g.edge12(),
            edge13_full: g.edge13_full(),
            angle1:      g.angle_at(1),
            angle2:      g.angle_at(2),
            angle3:      g.angle_at(3),
            angle4:      g.angle_at(4),
            angle_c:     g.angle_c(),
            seg4_c:      g.seg4_c(),
            seg2_c:      g.seg2_c(),
            seg1_c:      g.seg1_c(),
            seg3_c:      g.seg3_c(),
            intersection_c: g.intersection_c(),
        }
    }
}

// ------------------------------------------------------------
// 命令
// ------------------------------------------------------------

#[tauri::command]
fn solve_butterfly(req: SolveRequest) -> Result<SolveResponse, String> {
    let g = solve(&req.knowns, req.axis_aligned).map_err(|e| e.to_string())?;
    Ok(SolveResponse {
        geometry: g,
        derived:  DerivedValues::from(&g),
    })
}

// ------------------------------------------------------------
// 入口
// ------------------------------------------------------------

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![solve_butterfly])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
