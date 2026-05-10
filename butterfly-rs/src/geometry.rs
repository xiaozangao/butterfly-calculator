//! 蝴蝶型几何结构体及其派生量(边长、角度、各分段)。

use serde::{Deserialize, Serialize};

/// 完整解出的蝴蝶型几何。
///
/// 顶点 1 固定在 (0, 0),顶点 3 固定在 (W, 0),顶点 2 在 (x2, y2),顶点 4 在 (x4, y4)。
/// 所有 y 朝上(math 坐标系)。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ButterflyGeometry {
    pub w:  f64,
    pub x4: f64,
    pub y4: f64,
    pub x2: f64,
    pub y2: f64,
}

impl ButterflyGeometry {
    // ============= 边长 =============

    /// 左竖边长度 (顶点 1 到顶点 4)。
    pub fn edge41(&self) -> f64 {
        (self.x4 * self.x4 + self.y4 * self.y4).sqrt()
    }

    /// 右竖边长度 (顶点 2 到顶点 3)。
    pub fn edge23(&self) -> f64 {
        let dx = self.x2 - self.w;
        (dx * dx + self.y2 * self.y2).sqrt()
    }

    /// 左斜边全长 (顶点 4 到顶点 3,跨过 C)。
    pub fn edge43(&self) -> f64 {
        let dx = self.x4 - self.w;
        (dx * dx + self.y4 * self.y4).sqrt()
    }

    /// 右斜边全长 (顶点 1 到顶点 2)。
    pub fn edge12(&self) -> f64 {
        (self.x2 * self.x2 + self.y2 * self.y2).sqrt()
    }

    /// 底宽 (顶点 1 到顶点 3)。
    pub fn edge13_full(&self) -> f64 {
        self.w
    }

    // ============= 顶点角度 =============

    /// 顶点 v (1..=4) 处「竖边」与「斜线」的夹角(度)。
    pub fn angle_at(&self, vertex: u8) -> f64 {
        let (v1, v2) = match vertex {
            1 => ((self.x4, self.y4),                        // 1 → 4 (竖)
                  (self.x2, self.y2)),                       // 1 → 2 (斜)
            2 => ((self.w - self.x2, -self.y2),              // 2 → 3 (竖)
                  (-self.x2, -self.y2)),                     // 2 → 1 (斜)
            3 => ((self.x2 - self.w, self.y2),               // 3 → 2 (竖)
                  (self.x4 - self.w, self.y4)),              // 3 → 4 (斜)
            4 => ((-self.x4, -self.y4),                      // 4 → 1 (竖)
                  (self.w - self.x4, -self.y4)),             // 4 → 3 (斜)
            _ => panic!("vertex 必须为 1..=4, 但传入 {vertex}"),
        };
        angle_between(v1, v2)
    }

    /// 中点 C: 两条斜线 (1-2 与 4-3) 的交点。
    /// 退化时(y4≈0 或两斜线接近平行)返回 None。
    pub fn intersection_c(&self) -> Option<(f64, f64)> {
        intersection_c(self.w, self.x4, self.y4, self.x2, self.y2)
    }

    /// C 处两斜线的夹角(左三角 1-C-4 的顶角,与右三角 2-C-3 顶角相等)。
    pub fn angle_c(&self) -> f64 {
        if let Some((cx, cy)) = self.intersection_c() {
            angle_between((-cx, -cy), (self.x4 - cx, self.y4 - cy))
        } else {
            0.0
        }
    }

    // ============= 4 段对角线分段 =============

    /// 4 → C 段长。
    pub fn seg4_c(&self) -> f64 {
        match self.intersection_c() {
            Some((cx, cy)) => ((self.x4 - cx).powi(2) + (self.y4 - cy).powi(2)).sqrt(),
            None => 0.0,
        }
    }

    /// 3 → C 段长。
    pub fn seg3_c(&self) -> f64 {
        match self.intersection_c() {
            Some((cx, cy)) => ((self.w - cx).powi(2) + cy * cy).sqrt(),
            None => 0.0,
        }
    }

    /// 1 → C 段长 (顶点 1 在原点)。
    pub fn seg1_c(&self) -> f64 {
        match self.intersection_c() {
            Some((cx, cy)) => (cx * cx + cy * cy).sqrt(),
            None => 0.0,
        }
    }

    /// 2 → C 段长。
    pub fn seg2_c(&self) -> f64 {
        match self.intersection_c() {
            Some((cx, cy)) => ((self.x2 - cx).powi(2) + (self.y2 - cy).powi(2)).sqrt(),
            None => 0.0,
        }
    }

    /// 顶点的 math 坐标 (用于测距 / 求航向)。
    pub fn vertex_coord(&self, name: char) -> Option<(f64, f64)> {
        match name {
            '1' => Some((0.0, 0.0)),
            '2' => Some((self.x2, self.y2)),
            '3' => Some((self.w, 0.0)),
            '4' => Some((self.x4, self.y4)),
            'C' => self.intersection_c(),
            _ => None,
        }
    }
}

// ============= 内部工具函数 =============

/// 两条斜线 1-2 与 4-3 的交点 (cx, cy)。
/// 退化情形返回 None。与 Python `_intersection_C` 算法等价:
///   t = W / (x2 + y2 * (W - x4) / y4),   C = (t*x2, t*y2)
pub(crate) fn intersection_c(w: f64, x4: f64, y4: f64, x2: f64, y2: f64) -> Option<(f64, f64)> {
    if y4.abs() < 1e-9 {
        return None;
    }
    let denom = x2 + y2 * (w - x4) / y4;
    if denom.abs() < 1e-9 {
        return None;
    }
    let t = w / denom;
    Some((t * x2, t * y2))
}

/// 两个 2D 向量的夹角 (度)。
pub(crate) fn angle_between(v1: (f64, f64), v2: (f64, f64)) -> f64 {
    let n1 = (v1.0 * v1.0 + v1.1 * v1.1).sqrt();
    let n2 = (v2.0 * v2.0 + v2.1 * v2.1).sqrt();
    if n1 < 1e-12 || n2 < 1e-12 {
        return 0.0;
    }
    let cos_a = (v1.0 * v2.0 + v1.1 * v2.1) / (n1 * n2);
    cos_a.clamp(-1.0, 1.0).acos().to_degrees()
}
