# butterfly-solver

蝴蝶型几何求解器 —— Python `butterfly_calculator.py` 的 Rust 移植版。

这个 crate 是 Rust + Tauri 移植的**第 1 阶段**(纯求解逻辑),只包含数学和约束求解,
不涉及 UI。和 Python 版**数值等价**,有完整的对齐测试覆盖。

## 阶段路线图

| 阶段 | 内容 | 状态 |
|---|---|---|
| **1. 求解器 crate** | `ButterflyGeometry` + `solve` + `vector_to_bearing`,LM 算法对齐 scipy | **✓ 完成** |
| 2. Tauri 项目脚手架 | `tauri init`,把 `solve` 注册成 `#[tauri::command]` | 待做 |
| 3. 前端 UI | 用 Svelte/Vue/原生 JS 重写画布,SVG + 旋转输入框 | 待做 |
| 4. 打包 | `tauri build` 出 portable exe | 待做 |

## 阶段 1 已实现

- `ButterflyGeometry { w, x4, y4, x2, y2 }`,所有派生量(`edge41` / `edge23` / `edge43` / `edge12` / `edge13_full` / `angle_at(1..=4)` / `angle_c` / `intersection_c` / `seg{1..4}_c`)
- `solve(knowns: HashMap<Field, f64>, axis_aligned: bool) -> Result<ButterflyGeometry, SolverError>`:
  - 同一组 3 个不同初值跑 LM,比较解之间差异检测欠定
  - `axis_aligned=true`:强制 `x4=0` 且 `x2=W`,3 自由度,最少 3 项
  - `axis_aligned=false`:一般四边形,5 自由度,最少 5 项
- `vector_to_bearing(dx, dy)`:测绘标准航向角(0=北,90=东,180=南,270=西)
- `Field` 枚举的 `serde` 实现键名与 Python 端一致(`edge41`, `angleC`, `seg4C` 等),JSON 直通

## 数值对齐

`tests/parity.rs` 7 个测试 + bearing 模块的 2 个单元测试全部通过:

```
running 7 tests
test contradictory_inputs ... ok
test derived_quantities_consistent ... ok
test general_quadrilateral ... ok
test not_enough_inputs ... ok
test not_enough_inputs_general ... ok
test tall_thin_axis_aligned ... ok
test textbook_square_min_inputs_axis_aligned ... ok
```

教科书正方形(角1=45°、边12=边43=100、轴对齐),Rust 与 Python 都解出:

```
W = 70.710678
4 = (0.000000, 70.710678)
2 = (70.710678, 70.710678)
C = (35.355339, 35.355339)
4C = 2C = 1C = 3C = 50.000000
角1 = 45.00°,  角C = 90.00°
1 → 2:距离 100.000 m,航向 45.00°
```

## 用法

### 作为库

```rust
use std::collections::HashMap;
use butterfly_solver::{solve, vector_to_bearing, Field};

let mut knowns = HashMap::new();
knowns.insert(Field::Angle1, 45.0);
knowns.insert(Field::Edge12, 100.0);
knowns.insert(Field::Edge43, 100.0);

let g = solve(&knowns, true).unwrap();
println!("W = {}", g.w);                  // 70.711
println!("角C = {}°", g.angle_c());        // 90.00
let (cx, cy) = g.intersection_c().unwrap();
println!("C = ({}, {})", cx, cy);         // (35.36, 35.36)

// 1 → 2 的距离 + 航向
let (p1, p2) = (g.vertex_coord('1').unwrap(), g.vertex_coord('2').unwrap());
let dist = ((p2.0 - p1.0).powi(2) + (p2.1 - p1.1).powi(2)).sqrt();
let bearing = vector_to_bearing(p2.0 - p1.0, p2.1 - p1.1);
```

### 通过 JSON(为后续 Tauri 命令准备)

```json
{
    "knowns": {
        "angle1": 45.0,
        "edge12": 100.0,
        "edge43": 100.0
    },
    "axis_aligned": true
}
```

`Field` 的 serde 键名和 Python 端 `FIELD_NAMES` 完全一致,不用做映射。

### 命令行 demo

```bash
cargo run --example solve_cli
```

## 构建

```bash
# 编译 + 测试
cargo test

# release 构建 (407 KB CLI binary)
cargo build --release --example solve_cli
```

> ⚠️ 如果 target 目录在 noexec 文件系统(比如某些 docker mount),指定别处:
> `CARGO_TARGET_DIR=/tmp/bf-target cargo build`

## 依赖

- `nalgebra` 0.32:线性代数
- `levenberg-marquardt` 0.13:LM 算法 (基于 MINPACK,与 scipy 同源)
- `serde` 1:序列化(为 Tauri 接口准备)
- `thiserror` 1:错误类型

依赖体积小且都是稳定 crate。

## 阶段 2 怎么接

`solve` 返回的 `ButterflyGeometry` 直接就是 `Serialize`,可以包成 Tauri 命令:

```rust
// src-tauri/src/main.rs
use butterfly_solver::{solve, Field, ButterflyGeometry};
use std::collections::HashMap;

#[tauri::command]
fn solve_butterfly(
    knowns: HashMap<Field, f64>,
    axis_aligned: bool,
) -> Result<ButterflyGeometry, String> {
    solve(&knowns, axis_aligned).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![solve_butterfly])
        .run(tauri::generate_context!())
        .expect("error while running");
}
```

前端通过:

```js
import { invoke } from "@tauri-apps/api/tauri";
const geom = await invoke("solve_butterfly", {
    knowns: { angle1: 45, edge12: 100, edge43: 100 },
    axisAligned: true
});
```
