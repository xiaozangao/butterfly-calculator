# -*- coding: utf-8 -*-
"""
蝴蝶型计算 - 文件整理脚本

把 C:\\Users\\Administrator\\Desktop\\9\\7\\all 里的所有源文件,
按工程的目录结构自动放到 butterfly-rs\\ 和 butterfly-app\\ 里。

用法:
    1. 把这个文件保存到 C:\\Users\\Administrator\\Desktop\\9\\7\\sort_files.py
    2. 双击运行,或在 cmd 里执行: python sort_files.py
    3. 看输出确认全部 ✓
"""

import shutil
import sys
from pathlib import Path

# ============================================================
# 配置(如果路径不一样,改这里)
# ============================================================
ROOT = Path(r"C:\Users\Administrator\Desktop\9\7")
SOURCE = ROOT / "all"

# ============================================================
# 文件名 -> 目标相对路径
# ============================================================
DESTINATIONS = {
    # butterfly-rs 求解器
    "lib.rs":            "butterfly-rs/src/lib.rs",
    "geometry.rs":       "butterfly-rs/src/geometry.rs",
    "solver.rs":         "butterfly-rs/src/solver.rs",
    "bearing.rs":        "butterfly-rs/src/bearing.rs",
    "solve_cli.rs":      "butterfly-rs/examples/solve_cli.rs",
    "parity.rs":         "butterfly-rs/tests/parity.rs",
    "json_contract.rs":  "butterfly-rs/tests/json_contract.rs",

    # butterfly-app 前端
    "index.html":        "butterfly-app/src/index.html",
    "style.css":         "butterfly-app/src/style.css",
    "app.js":            "butterfly-app/src/app.js",

    # butterfly-app Tauri 后端
    "build.rs":          "butterfly-app/src-tauri/build.rs",
    "main.rs":           "butterfly-app/src-tauri/src/main.rs",
    "tauri.conf.json":   "butterfly-app/src-tauri/tauri.conf.json",

    # 图标
    "icon.png":          "butterfly-app/src-tauri/icons/icon.png",
    "32x32.png":         "butterfly-app/src-tauri/icons/32x32.png",
    "64x64.png":         "butterfly-app/src-tauri/icons/64x64.png",
    "128x128.png":       "butterfly-app/src-tauri/icons/128x128.png",
    "256x256.png":       "butterfly-app/src-tauri/icons/256x256.png",
    "512x512.png":       "butterfly-app/src-tauri/icons/512x512.png",
}

# ============================================================
# 同名文件用内容识别
# ============================================================
def classify_by_content(name, text):
    """对 Cargo.toml 和 README.md 这种同名文件,看内容决定去向。"""
    head = text[:600]
    if name.endswith(".toml"):
        if 'name = "butterfly-solver"' in text:
            return "butterfly-rs/Cargo.toml"
        if 'name = "butterfly-app"' in text:
            return "butterfly-app/src-tauri/Cargo.toml"
    elif name.lower().endswith(".md"):
        if "Tauri 桌面版" in head or "cargo tauri build" in text:
            return "butterfly-app/README.md"
        if "butterfly-solver" in head or "求解器" in head:
            return "butterfly-rs/README.md"
    return None

# ============================================================
# 万一两个 Cargo.toml 缺一个,这里有完整备份(直接重建)
# ============================================================
CARGO_TOML_SOLVER = '''[package]
name = "butterfly-solver"
version = "0.1.0"
edition = "2021"
description = "Constraint-based geometric solver for the 'butterfly' (bowtie) figure used in surveying / civil engineering"
license = "MIT OR Apache-2.0"

[dependencies]
nalgebra = "0.32"
levenberg-marquardt = "0.13"
serde = { version = "1", features = ["derive"] }
thiserror = "1"

[dev-dependencies]
serde_json = "1"

[lib]
name = "butterfly_solver"
path = "src/lib.rs"

[[example]]
name = "solve_cli"
path = "examples/solve_cli.rs"

[profile.release]
lto = true
codegen-units = 1
panic = "abort"
strip = true
'''

CARGO_TOML_APP = '''[package]
name = "butterfly-app"
version = "0.1.0"
edition = "2021"
description = "蝴蝶型计算 (Tauri 桌面版)"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
strip = true

[build-dependencies]
tauri-build = { version = "1", features = [] }

[dependencies]
tauri = { version = "1", features = ["shell-open"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"

butterfly-solver = { path = "../../butterfly-rs" }

[features]
default = ["custom-protocol"]
custom-protocol = ["tauri/custom-protocol"]
'''

# ============================================================
# 主流程
# ============================================================
def main():
    print(f"工程根目录: {ROOT}")
    print(f"源文件夹:   {SOURCE}")
    print()

    if not SOURCE.is_dir():
        print(f"❌ 源文件夹不存在: {SOURCE}")
        print(f"   请确认你的文件都放在 {SOURCE} 里。")
        return

    moved = []
    skipped = []

    # 第一遍: 处理所有文件
    for item in sorted(SOURCE.iterdir()):
        if not item.is_file():
            continue

        # 简单匹配
        dest_rel = DESTINATIONS.get(item.name)

        # Windows 自动重命名(比如 "Cargo (1).toml")或同名内容判断
        if dest_rel is None:
            try:
                text = item.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                try:
                    text = item.read_text(encoding="gbk", errors="ignore")
                except Exception:
                    text = ""
            if text:
                dest_rel = classify_by_content(item.name, text)

        if dest_rel is None:
            skipped.append(item.name)
            continue

        dest = ROOT / dest_rel
        if dest.exists():
            print(f"⊘ 跳过(目标已存在): {dest_rel}")
            continue
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.move(str(item), str(dest))
        moved.append((item.name, dest_rel))

    # 输出移动结果
    print("=" * 60)
    print(f"已移动 {len(moved)} 个文件:")
    for src, dst in moved:
        print(f"  {src:22s} → {dst}")

    if skipped:
        print(f"\n⚠ 有 {len(skipped)} 个文件无法识别(已跳过):")
        for n in skipped:
            print(f"  {n}")

    # 第二遍: 检查关键文件,缺 Cargo.toml 就自动补
    print("\n" + "=" * 60)
    print("检查关键文件:")
    critical = [
        ("butterfly-rs/Cargo.toml",                  CARGO_TOML_SOLVER),
        ("butterfly-rs/src/lib.rs",                  None),
        ("butterfly-rs/src/geometry.rs",             None),
        ("butterfly-rs/src/solver.rs",               None),
        ("butterfly-rs/src/bearing.rs",              None),
        ("butterfly-app/src-tauri/Cargo.toml",       CARGO_TOML_APP),
        ("butterfly-app/src-tauri/tauri.conf.json",  None),
        ("butterfly-app/src-tauri/build.rs",         None),
        ("butterfly-app/src-tauri/src/main.rs",      None),
        ("butterfly-app/src/index.html",             None),
        ("butterfly-app/src/style.css",              None),
        ("butterfly-app/src/app.js",                 None),
    ]

    missing = []
    rebuilt = []
    for rel, fallback in critical:
        p = ROOT / rel
        if p.exists():
            print(f"  ✓ {rel}")
        elif fallback is not None:
            # 自动重建 Cargo.toml
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(fallback, encoding="utf-8")
            rebuilt.append(rel)
            print(f"  ✓ {rel}  (已自动重建)")
        else:
            missing.append(rel)
            print(f"  ✗ 缺失: {rel}")

    # 总结
    print("\n" + "=" * 60)
    if rebuilt:
        print(f"自动重建了 {len(rebuilt)} 个 Cargo.toml(原文件可能没下载下来)")
    if missing:
        print(f"⚠ 缺 {len(missing)} 个关键文件,请回 Claude 让它重发。")
    else:
        print("🎉 所有关键文件都就位了")
        print("\n下一步(假设你已经装好 Rust + VS Build Tools + tauri-cli):")
        print(f"  1. 按 Win + R → 输入 cmd → 回车")
        print(f"  2. cd {ROOT}\\butterfly-app\\src-tauri")
        print(f"  3. cargo tauri build")
        print(f"\n首次编译 5–15 分钟,请耐心等。")
        print(f"产物: {ROOT}\\butterfly-app\\src-tauri\\target\\release\\butterfly-app.exe")

if __name__ == "__main__":
    try:
        main()
    except Exception as e:
        print(f"\n❌ 出错了: {e}")
        import traceback
        traceback.print_exc()
    print()
    input("按回车键关闭窗口...")