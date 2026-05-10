//! 航向角 (测绘 / 航海标准约定: 0°=北, 顺时针)。

/// 在 math 坐标系 (y 朝北 = 朝上, x 朝东 = 朝右) 中,
/// 计算向量 (dx, dy) 的航向角 (单位: 度,范围 [0, 360))。
///
/// - (0, 1) → 0° (正北)
/// - (1, 0) → 90° (正东)
/// - (0, -1) → 180° (正南)
/// - (-1, 0) → 270° (正西)
pub fn vector_to_bearing(dx: f64, dy: f64) -> f64 {
    (dx.atan2(dy).to_degrees() + 360.0) % 360.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn cardinal_directions() {
        assert!(close(vector_to_bearing(0.0, 1.0), 0.0));      // 北
        assert!(close(vector_to_bearing(1.0, 0.0), 90.0));     // 东
        assert!(close(vector_to_bearing(0.0, -1.0), 180.0));   // 南
        assert!(close(vector_to_bearing(-1.0, 0.0), 270.0));   // 西
    }

    #[test]
    fn diagonal_directions() {
        assert!(close(vector_to_bearing(1.0, 1.0), 45.0));     // 东北
        assert!(close(vector_to_bearing(1.0, -1.0), 135.0));   // 东南
        assert!(close(vector_to_bearing(-1.0, -1.0), 225.0));  // 西南
        assert!(close(vector_to_bearing(-1.0, 1.0), 315.0));   // 西北
    }
}
