//! 验证 `Field` 枚举的 JSON 表示与前端 (app.js 里的 FIELD_LABELS 键名)
//! 完全一致。这是 Rust ↔ JS 通讯的契约,出问题会导致 invoke 后字段对不上。

use std::collections::HashMap;

use butterfly_solver::Field;

#[test]
fn all_14_fields_round_trip_through_json() {
    // 这 14 个字符串和前端 FIELD_LABELS 的键完全对应
    let frontend_keys = [
        "edge41", "edge23", "edge43", "edge12", "edge13_full",
        "angle1", "angle2", "angle3", "angle4", "angleC",
        "seg4C", "seg2C", "seg1C", "seg3C",
    ];
    for k in frontend_keys {
        let v: Field = serde_json::from_str(&format!("\"{}\"", k))
            .unwrap_or_else(|e| panic!("key {} 不可解析为 Field: {}", k, e));
        let s = serde_json::to_string(&v).unwrap();
        assert_eq!(s, format!("\"{}\"", k), "字段 {} 序列化后变了样", k);
    }
}

#[test]
fn solve_request_json_matches_frontend() {
    // 前端发的 JSON 完整长这样
    let json = r#"{
        "knowns": {
            "angle1": 45.0,
            "edge12": 100.0,
            "edge43": 100.0,
            "angleC": 90.0,
            "seg4C": 50.0,
            "edge13_full": 70.711
        },
        "axis_aligned": true
    }"#;

    #[derive(serde::Deserialize)]
    struct Req {
        knowns: HashMap<Field, f64>,
        axis_aligned: bool,
    }

    let req: Req = serde_json::from_str(json).expect("反序列化失败");
    assert_eq!(req.knowns.get(&Field::Angle1),     Some(&45.0));
    assert_eq!(req.knowns.get(&Field::Edge12),     Some(&100.0));
    assert_eq!(req.knowns.get(&Field::Edge43),     Some(&100.0));
    assert_eq!(req.knowns.get(&Field::AngleC),     Some(&90.0));
    assert_eq!(req.knowns.get(&Field::Seg4C),      Some(&50.0));
    assert_eq!(req.knowns.get(&Field::Edge13Full), Some(&70.711));
    assert!(req.axis_aligned);
}

#[test]
fn geometry_serializes_to_expected_keys() {
    use butterfly_solver::ButterflyGeometry;
    let g = ButterflyGeometry { w: 70.711, x4: 0.0, y4: 70.711, x2: 70.711, y2: 70.711 };
    let s = serde_json::to_string(&g).unwrap();
    // 前端通过 res.geometry.w / .x4 / .y4 / .x2 / .y2 访问
    assert!(s.contains("\"w\":70.711"));
    assert!(s.contains("\"x4\":0"));
    assert!(s.contains("\"y4\":70.711"));
}
