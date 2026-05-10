//! 与 Python `butterfly_calculator.py` 的数值对齐测试。
//!
//! 每个测试的"期望值"都是先在 Python 里实跑出来再写死到这里的,
//! 误差容忍度 1e-6 (相对) 或 1e-4 (绝对) 比较安全 ——
//! LM 的实现细节差异(雅可比方式、阻尼策略、收敛准则)会导致小数点后几位
//! 的微小漂移,但宏观数值必须一致。

use std::collections::HashMap;

use butterfly_solver::{solve, ButterflyGeometry, Field};

fn close(a: f64, b: f64, rel_tol: f64, abs_tol: f64) -> bool {
    let diff = (a - b).abs();
    diff <= abs_tol || diff <= rel_tol * b.abs().max(a.abs())
}

fn assert_close(label: &str, a: f64, b: f64) {
    let ok = close(a, b, 1e-5, 1e-4);
    assert!(
        ok,
        "{}: 实际 {} vs 期望 {} (差 = {})",
        label,
        a,
        b,
        (a - b).abs()
    );
}

fn assert_geom_close(g: &ButterflyGeometry, expected: &ButterflyGeometry) {
    assert_close("W",  g.w,  expected.w);
    assert_close("x4", g.x4, expected.x4);
    assert_close("y4", g.y4, expected.y4);
    assert_close("x2", g.x2, expected.x2);
    assert_close("y2", g.y2, expected.y2);
}

// ============================================================
// 教科书正方形: 4 个角=45°, 中C=90°, 两斜边=100
// ============================================================
#[test]
fn textbook_square_min_inputs_axis_aligned() {
    let mut knowns = HashMap::new();
    knowns.insert(Field::Angle1, 45.0);
    knowns.insert(Field::Edge12, 100.0);
    knowns.insert(Field::Edge43, 100.0);

    let g = solve(&knowns, true).expect("应当有解");

    // Python 算出: W=70.7106781, x4=0, y4=70.7106781, x2=70.7106781, y2=70.7106781
    let s = (10000.0_f64 / 2.0).sqrt(); // = 70.71067811...
    assert_geom_close(&g, &ButterflyGeometry {
        w: s, x4: 0.0, y4: s, x2: s, y2: s,
    });

    assert_close("edge41", g.edge41(), s);
    assert_close("edge23", g.edge23(), s);
    assert_close("angle1", g.angle_at(1), 45.0);
    assert_close("angleC", g.angle_c(), 90.0);
    assert_close("seg4C",  g.seg4_c(),  50.0);
    assert_close("seg1C",  g.seg1_c(),  50.0);
}

// ============================================================
// 高瘦图: edge41=1000, edge23=600, W=300, 轴对齐
// ============================================================
#[test]
fn tall_thin_axis_aligned() {
    let mut knowns = HashMap::new();
    knowns.insert(Field::Edge41, 1000.0);
    knowns.insert(Field::Edge23, 600.0);
    knowns.insert(Field::Edge13Full, 300.0);

    let g = solve(&knowns, true).expect("应当有解");

    // 轴对齐 -> x4=0, x2=W=300, y4=edge41=1000, y2=edge23=600
    assert_geom_close(&g, &ButterflyGeometry {
        w: 300.0, x4: 0.0, y4: 1000.0, x2: 300.0, y2: 600.0,
    });
}

// ============================================================
// 输入不够: 轴对齐至少需要 3 项
// ============================================================
#[test]
fn not_enough_inputs() {
    let mut knowns = HashMap::new();
    knowns.insert(Field::Edge41, 100.0);
    knowns.insert(Field::Edge23, 100.0);

    let r = solve(&knowns, true);
    assert!(matches!(r, Err(butterfly_solver::SolverError::NotEnoughInputs { .. })));
}

#[test]
fn not_enough_inputs_general() {
    // 一般四边形需要 5 项, 给 4 项应当报错
    let mut knowns = HashMap::new();
    knowns.insert(Field::Edge41, 100.0);
    knowns.insert(Field::Edge23, 100.0);
    knowns.insert(Field::Edge43, 120.0);
    knowns.insert(Field::Edge12, 120.0);

    let r = solve(&knowns, false);
    assert!(matches!(r, Err(butterfly_solver::SolverError::NotEnoughInputs { .. })));
}

// ============================================================
// 矛盾输入: 角1+角4+中C 必须 = 180°, 给 60+60+90=210° 应该无解
// ============================================================
#[test]
fn contradictory_inputs() {
    let mut knowns = HashMap::new();
    knowns.insert(Field::Angle1, 60.0);
    knowns.insert(Field::Angle4, 60.0);
    knowns.insert(Field::AngleC, 90.0);
    knowns.insert(Field::Edge43, 100.0);
    knowns.insert(Field::Edge12, 100.0);

    let r = solve(&knowns, false);
    // 应当返回 NoSolution 或 Underdetermined (取决于 LM 怎么收敛)
    assert!(r.is_err(), "矛盾输入应该报错, 实际得到: {:?}", r);
}

// ============================================================
// 派生量自洽性: 解出来的几何, 派生量应当满足身份关系
// ============================================================
#[test]
fn derived_quantities_consistent() {
    let mut knowns = HashMap::new();
    knowns.insert(Field::Angle1, 45.0);
    knowns.insert(Field::Edge12, 100.0);
    knowns.insert(Field::Edge43, 100.0);
    let g = solve(&knowns, true).unwrap();

    // 角1 + 角4 + 中C = 180° (左三角内角和)
    let sum_left = g.angle_at(1) + g.angle_at(4) + g.angle_c();
    assert_close("∠1+∠4+∠C", sum_left, 180.0);

    // 角2 + 角3 + 中C = 180° (右三角)
    let sum_right = g.angle_at(2) + g.angle_at(3) + g.angle_c();
    assert_close("∠2+∠3+∠C", sum_right, 180.0);

    // seg4C + seg3C = edge43 (4-3 对角线)
    assert_close("seg4C+seg3C=边43", g.seg4_c() + g.seg3_c(), g.edge43());

    // seg1C + seg2C = edge12
    assert_close("seg1C+seg2C=边12", g.seg1_c() + g.seg2_c(), g.edge12());
}

// ============================================================
// 一般四边形: 用 5 个独立量
// ============================================================
#[test]
fn general_quadrilateral() {
    // 设一个简单的不平行四边形: 顶点 4=(10, 80), 顶点 2=(90, 90)
    // 边41 = sqrt(10^2 + 80^2) = sqrt(6500) ≈ 80.6226
    // 边23 = sqrt((90-100)^2 + 90^2) = sqrt(8200) ≈ 90.5539
    // 边43 = sqrt((10-100)^2 + 80^2) = sqrt(14500) ≈ 120.4159
    // 边12 = sqrt(90^2 + 90^2) ≈ 127.2792
    // edge13_full = 100
    let mut knowns = HashMap::new();
    knowns.insert(Field::Edge41, (10.0_f64.powi(2) + 80.0_f64.powi(2)).sqrt());
    knowns.insert(Field::Edge23, (10.0_f64.powi(2) + 90.0_f64.powi(2)).sqrt());
    knowns.insert(Field::Edge43, (90.0_f64.powi(2) + 80.0_f64.powi(2)).sqrt());
    knowns.insert(Field::Edge12, (90.0_f64.powi(2) + 90.0_f64.powi(2)).sqrt());
    knowns.insert(Field::Edge13Full, 100.0);

    let g = solve(&knowns, false).expect("一般四边形应有解");

    assert_geom_close(&g, &ButterflyGeometry {
        w: 100.0, x4: 10.0, y4: 80.0, x2: 90.0, y2: 90.0,
    });
}
