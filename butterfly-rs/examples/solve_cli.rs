//! 命令行 demo: 求解教科书正方形例子并打印结果。
//!
//! 运行: `cargo run --example solve_cli`

use std::collections::HashMap;

use butterfly_solver::{solve, vector_to_bearing, Field};

fn main() {
    println!("== 教科书正方形 (角1=45°, 边12=100, 边43=100, 轴对齐) ==");
    let mut knowns = HashMap::new();
    knowns.insert(Field::Angle1, 45.0);
    knowns.insert(Field::Edge12, 100.0);
    knowns.insert(Field::Edge43, 100.0);

    match solve(&knowns, true) {
        Ok(g) => {
            println!("  W            = {:.6}", g.w);
            println!("  顶点 4       = ({:.6}, {:.6})", g.x4, g.y4);
            println!("  顶点 2       = ({:.6}, {:.6})", g.x2, g.y2);
            println!("  边41         = {:.6}", g.edge41());
            println!("  边23         = {:.6}", g.edge23());
            println!("  边43         = {:.6}", g.edge43());
            println!("  边12         = {:.6}", g.edge12());
            println!("  角1          = {:.6}°", g.angle_at(1));
            println!("  角C          = {:.6}°", g.angle_c());
            if let Some((cx, cy)) = g.intersection_c() {
                println!("  C            = ({:.6}, {:.6})", cx, cy);
            }
            println!("  4C / 2C / 1C / 3C = {:.6}, {:.6}, {:.6}, {:.6}",
                     g.seg4_c(), g.seg2_c(), g.seg1_c(), g.seg3_c());

            // 测试一下 1 → 2 的航向
            if let (Some(p1), Some(p2)) = (g.vertex_coord('1'), g.vertex_coord('2')) {
                let dx = p2.0 - p1.0;
                let dy = p2.1 - p1.1;
                let dist = (dx * dx + dy * dy).sqrt();
                let bearing = vector_to_bearing(dx, dy);
                println!("  1 → 2: 距离 {:.3} m  航向 {:.2}°", dist, bearing);
            }
        }
        Err(e) => println!("  求解失败: {}", e),
    }

    println!();
    println!("== 高瘦图 (边41=1000, 边23=600, 底=300, 轴对齐) ==");
    let mut knowns2 = HashMap::new();
    knowns2.insert(Field::Edge41, 1000.0);
    knowns2.insert(Field::Edge23, 600.0);
    knowns2.insert(Field::Edge13Full, 300.0);

    match solve(&knowns2, true) {
        Ok(g) => {
            println!("  W = {:.6}, 4=({:.3},{:.3}), 2=({:.3},{:.3})",
                     g.w, g.x4, g.y4, g.x2, g.y2);
            println!("  角1={:.3}°, 角3={:.3}°, 角C={:.3}°",
                     g.angle_at(1), g.angle_at(3), g.angle_c());
        }
        Err(e) => println!("  求解失败: {}", e),
    }
}
