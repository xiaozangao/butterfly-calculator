//! Levenberg-Marquardt 求解器,与 Python `solve_butterfly` 数值等价。

use std::collections::HashMap;

use levenberg_marquardt::{LeastSquaresProblem, LevenbergMarquardt};
use nalgebra::{
    Const, DefaultAllocator, Dyn, OMatrix, OVector, Owned, Vector, U5,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::geometry::{angle_between, intersection_c, ButterflyGeometry};

// ============================================================
// Field 枚举: 14 个可能的输入项
// ============================================================

/// 14 个可能输入的字段。键名与 Python `FIELD_NAMES` 一一对应,以便 JSON 互通。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    Edge41,
    Edge23,
    Edge43,
    Edge12,
    #[serde(rename = "edge13_full")]
    Edge13Full,
    Angle1,
    Angle2,
    Angle3,
    Angle4,
    #[serde(rename = "angleC")]
    AngleC,
    #[serde(rename = "seg4C")]
    Seg4C,
    #[serde(rename = "seg2C")]
    Seg2C,
    #[serde(rename = "seg1C")]
    Seg1C,
    #[serde(rename = "seg3C")]
    Seg3C,
}

impl Field {
    pub fn is_angle(&self) -> bool {
        matches!(
            self,
            Field::Angle1 | Field::Angle2 | Field::Angle3 | Field::Angle4 | Field::AngleC
        )
    }
}

// ============================================================
// 错误类型
// ============================================================

#[derive(Debug, Error)]
pub enum SolverError {
    #[error("需要至少 {needed} 个已知量,当前只有 {given} 个")]
    NotEnoughInputs { needed: usize, given: usize },

    #[error("无解或输入相互矛盾(残差过大)")]
    NoSolution,

    #[error("输入约束之间存在依赖关系,系统欠定(同一组输入对应多个解)")]
    Underdetermined,
}

// ============================================================
// 残差计算 (自由函数,LM problem 和欠定检测都会用)
// ============================================================

/// 给定参数 (W, x4, y4, x2, y2) 和已知量列表,计算残差向量。
/// axis_aligned=true 时额外加入 x4=0 与 x2=W 这两个约束。
fn compute_residuals(
    params: [f64; 5],
    knowns: &[(Field, f64)],
    axis_aligned: bool,
) -> Vec<f64> {
    let [w, x4, y4, x2, y2] = params;
    let mut res = Vec::with_capacity(knowns.len() + 2);

    // 缓存交点,所有跟 C 有关的字段都用同一个
    let c_opt = intersection_c(w, x4, y4, x2, y2);

    for (field, val) in knowns {
        let r = match field {
            Field::Edge41 => (x4 * x4 + y4 * y4).sqrt() - val,
            Field::Edge23 => ((x2 - w).powi(2) + y2 * y2).sqrt() - val,
            Field::Edge43 => ((x4 - w).powi(2) + y4 * y4).sqrt() - val,
            Field::Edge12 => (x2 * x2 + y2 * y2).sqrt() - val,
            Field::Edge13Full => w - val,

            Field::AngleC => match c_opt {
                Some((cx, cy)) => angle_between((-cx, -cy), (x4 - cx, y4 - cy)) - val,
                None => 1e6,
            },
            Field::Seg4C => match c_opt {
                Some((cx, cy)) => ((x4 - cx).powi(2) + (y4 - cy).powi(2)).sqrt() - val,
                None => 1e6,
            },
            Field::Seg3C => match c_opt {
                Some((cx, cy)) => ((w - cx).powi(2) + cy * cy).sqrt() - val,
                None => 1e6,
            },
            Field::Seg1C => match c_opt {
                Some((cx, cy)) => (cx * cx + cy * cy).sqrt() - val,
                None => 1e6,
            },
            Field::Seg2C => match c_opt {
                Some((cx, cy)) => ((x2 - cx).powi(2) + (y2 - cy).powi(2)).sqrt() - val,
                None => 1e6,
            },

            Field::Angle1 => angle_between((x4, y4), (x2, y2)) - val,
            Field::Angle2 => angle_between((w - x2, -y2), (-x2, -y2)) - val,
            Field::Angle3 => angle_between((x2 - w, y2), (x4 - w, y4)) - val,
            Field::Angle4 => angle_between((-x4, -y4), (w - x4, -y4)) - val,
        };
        res.push(r);
    }

    if axis_aligned {
        res.push(x4);          // x4 = 0
        res.push(x2 - w);      // x2 = W
    }
    res
}

// ============================================================
// LM Problem 适配 (levenberg-marquardt 要求的 trait 实现)
// ============================================================

struct ButterflyProblem<'a> {
    knowns: &'a [(Field, f64)],
    axis_aligned: bool,
    params: [f64; 5],
}

impl<'a> ButterflyProblem<'a> {
    fn n_residuals(&self) -> usize {
        self.knowns.len() + if self.axis_aligned { 2 } else { 0 }
    }
}

impl<'a> LeastSquaresProblem<f64, Dyn, U5> for ButterflyProblem<'a>
where
    DefaultAllocator: nalgebra::allocator::Allocator<f64, Dyn>
        + nalgebra::allocator::Allocator<f64, Dyn, U5>
        + nalgebra::allocator::Allocator<f64, U5>,
{
    type ResidualStorage = Owned<f64, Dyn>;
    type JacobianStorage = Owned<f64, Dyn, U5>;
    type ParameterStorage = Owned<f64, U5>;

    fn set_params(&mut self, p: &Vector<f64, U5, Self::ParameterStorage>) {
        for i in 0..5 {
            self.params[i] = p[i];
        }
    }

    fn params(&self) -> Vector<f64, U5, Self::ParameterStorage> {
        Vector::<f64, U5, Self::ParameterStorage>::from_column_slice(&self.params)
    }

    fn residuals(&self) -> Option<OVector<f64, Dyn>> {
        let r = compute_residuals(self.params, self.knowns, self.axis_aligned);
        Some(OVector::<f64, Dyn>::from_vec(r))
    }

    fn jacobian(&self) -> Option<OMatrix<f64, Dyn, U5>> {
        // 中心差分数值雅可比 (与 scipy.optimize.least_squares 默认行为一致)
        let n = self.n_residuals();
        let mut j = OMatrix::<f64, Dyn, U5>::zeros_generic(Dyn(n), Const::<5>);
        for i in 0..5 {
            let h = 1e-7 * self.params[i].abs().max(1.0);
            let mut p_plus = self.params;
            p_plus[i] += h;
            let mut p_minus = self.params;
            p_minus[i] -= h;
            let rp = compute_residuals(p_plus, self.knowns, self.axis_aligned);
            let rm = compute_residuals(p_minus, self.knowns, self.axis_aligned);
            for k in 0..n {
                j[(k, i)] = (rp[k] - rm[k]) / (2.0 * h);
            }
        }
        Some(j)
    }
}

// ============================================================
// 公共 API
// ============================================================

/// 与 Python `solve_butterfly` 等价的求解函数。
///
/// - `knowns`: 用户给定的已知量 (HashMap)
/// - `axis_aligned`: 是否强制 x4=0 且 x2=W (= 双侧竖直,3 自由度)
pub fn solve(
    knowns: &HashMap<Field, f64>,
    axis_aligned: bool,
) -> Result<ButterflyGeometry, SolverError> {
    let needed = if axis_aligned { 3 } else { 5 };
    if knowns.len() < needed {
        return Err(SolverError::NotEnoughInputs {
            needed,
            given: knowns.len(),
        });
    }

    let knowns_vec: Vec<(Field, f64)> = knowns.iter().map(|(k, v)| (*k, *v)).collect();

    // 初值: 同 Python 版的三组初值
    let e41_g = knowns.get(&Field::Edge41).copied().unwrap_or(80.0);
    let e23_g = knowns.get(&Field::Edge23).copied().unwrap_or(e41_g);
    let w_g = knowns
        .get(&Field::Edge13Full)
        .copied()
        .unwrap_or(60.0_f64.max(e41_g));

    let initial_guesses: [[f64; 5]; 3] = [
        [w_g, 0.0, e41_g, w_g, e23_g],
        [w_g * 1.4, e41_g * 0.4, e41_g * 0.85, w_g * 0.7, e23_g * 1.2],
        [w_g * 0.6, -e41_g * 0.3, e41_g * 1.1, w_g * 1.3, e23_g * 0.7],
    ];

    let mut valid: Vec<[f64; 5]> = Vec::new();

    for x0 in &initial_guesses {
        let problem = ButterflyProblem {
            knowns: &knowns_vec,
            axis_aligned,
            params: *x0,
        };
        // ftol/xtol 对齐 Python 的 1e-12
        let lm = LevenbergMarquardt::new()
            .with_xtol(1e-12)
            .with_ftol(1e-12)
            .with_patience(100);
        let (final_problem, _report) = lm.minimize(problem);

        // 校验残差
        let res = compute_residuals(final_problem.params, &knowns_vec, axis_aligned);
        let max_res = res.iter().fold(0.0_f64, |m, &x| m.max(x.abs()));
        if max_res > 1e-3 {
            continue;
        }

        let [w, x4, y4, x2, y2] = final_problem.params;
        // 几何合理性: y4>0 且 y2>0 且 W>0
        if y4 <= 1e-6 || y2 <= 1e-6 || w <= 1e-6 {
            continue;
        }
        valid.push([w, x4, y4, x2, y2]);
    }

    if valid.is_empty() {
        return Err(SolverError::NoSolution);
    }

    // 多组合法解 -> 比较是否一致, 不一致就是欠定
    let sol0 = valid[0];
    for sol in valid.iter().skip(1) {
        for i in 0..5 {
            let scale = sol0[i].abs().max(1.0);
            if (sol[i] - sol0[i]).abs() / scale > 1e-3 {
                return Err(SolverError::Underdetermined);
            }
        }
    }

    Ok(ButterflyGeometry {
        w: sol0[0],
        x4: sol0[1],
        y4: sol0[2],
        x2: sol0[3],
        y2: sol0[4],
    })
}
