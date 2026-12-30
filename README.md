# Rust 学习手册（RustLearning）

> 一本"**文档 + 可直接运行的样例**"配套的 Rust 入门到进阶实战手册：
> **44 个章节 · 177 个可运行样例**，从所有权讲到 Web 后端，再从科学计算讲到拓扑与 GUI。
> 每个样例都通过 `cargo build`、`cargo run` 运行断言与 `cargo clippy` 三重复核。

---

## ✨ 特性

- 🧱 **文档与代码一一对应**：`docs/chapters/ch01 ~ ch44` 每章末尾都有「本章可运行样例索引」，列出每个样例的名称、演示内容与运行命令。
- 🏃 **样例可直接复制运行**：`temple/` 是一个 Cargo 工作区，44 个 crate 对应 44 章，全部样例可独立执行。
- ✅ **自动化质量门禁**：177 个样例统一通过「编译 → 运行断言 → clippy」校验；文档与样例的一致性由自动审计脚本保障（44/44 章 `missing = 0`）。
- 🌱 **从零到前沿**：覆盖语言基础、所有权体系、并发、Web 后端（Tokio/Axum/SQLite/JWT），再到 ndarray/nalgebra/rayon/plotters/自动微分/ODE/图论/持续同调/GPUI。

---

## 📁 目录结构

```
RustLearning/
├── docs/
│   ├── Rust学习课程大纲.md        # 44 章课程大纲（与实际章节逐一对应）
│   ├── 导航与学习指南.md          # 学习路线与导航
│   ├── archive/                   # 历史稿（v1 的 30 章规划稿，编号已过时，仅存档）
│   └── chapters/
│       ├── ch01-Cargo快速上手.md  # 第 1 章文档
│       └── ...ch44                # 第 44 章文档
├── temple/
│   ├── Cargo.toml                 # 样例工作区根（44 个成员 crate）
│   ├── ch01/ ... ch44/            # 每章一个 crate，内含全部 `.rs` 样例
│   ├── test_all.ps1               # 全量样例验证脚本（编译+运行+clippy）
│   ├── audit_docs.ps1             # 文档↔样例一致性审计脚本
│   └── insert_sample_index.ps1    # 幂等生成每章「样例索引」小节
└── README.md
```

---

## ⚙️ 环境要求

- **Rust 稳定版 ≥ 1.85**（工作区使用 `edition = "2024"`）
- 自动拉取第三方依赖（ndarray、nalgebra、tokio、axum、sqlx、plotters 等），首次运行需要联网
- 验证脚本为 PowerShell（Windows 可直接双击终端运行）；Linux/macOS 可用 `pwsh` 或 `cargo` 命令手动执行
- ch44（GPUI 界面开发）：仓库内样例为纯 Rust 实现的保留模式 UI 状态驱动模型（与 GPUI 的 Model/View/Element/notify 链路一一对应），不依赖外部 GUI crate，可在命令行直接运行；若需在真实项目中对接 Zed gpui 框架（git 依赖），需另行配置图形环境

> 📌 **依赖版本基线**：全部以 `temple/chNN/Cargo.toml` 为准（2026-12-25 升级后的实际基线：nalgebra 0.35、ndarray 0.17、statrs 0.19、rand 0.10、petgraph 0.8、sprs 0.11、sqlx 0.9、jsonwebtoken 12、bcrypt 0.19、axum 0.8、tokio 1.x、plotters 0.3.7、rayon 1.12）。**不要在文档里单独改版本号**——要升就升 `Cargo.toml`，然后重跑 `test_all.ps1` 与 `audit_docs.ps1`，全绿再把版本写回文档。
>
> ⚠️ 这次升级踩到的破坏性变更（文档已同步，改别人的老代码时同样会遇到）：
> - `rand 0.8/0.9 → 0.10`：`thread_rng()` 删除（用 `rand::rng()`）、`gen()/gen_range()` 改名 `random()/random_range()`、trait `Rng → RngExt`、模块 `distributions → distr`
> - `jsonwebtoken 9 → 12`：①`EncodingKey/DecodingKey::from_secret` 返回 `Result`，必须 `.expect()` 或 `?`；②**必须选加密后端** `features = ["rust_crypto"]`（或 `aws_lc_rs`），否则看着能编译、一运行就 panic `Could not determine the process-level CryptoProvider`
> - `nalgebra 0.33 → 0.35` / `ndarray 0.16 → 0.17` / `petgraph 0.6 → 0.8` / `sprs 0.7 → 0.11` / `statrs 0.16 → 0.19` / `sqlx 0.8 → 0.9`：本章样例代码无需改动即可编译

---

## 🚀 快速开始

### 读文档

从 [课程大纲](docs/Rust学习课程大纲.md) 开始，按 [导航与学习指南](docs/导航与学习指南.md) 推荐的顺序推进，每章末尾用「本章可运行样例索引」对照源码边读边跑。

### 跑单个样例

```bash
# 例如：跑第 5 章的所有权样例
cd temple
cargo run -p ch05 --bin copy_vs_move
```

任意一章的完整命令清单见该章文档的「本章可运行样例索引」表格。

### 跑 44 章全部样例

```powershell
cd temple
.\test_all.ps1
```

脚本会对每个 crate 依次执行编译（零 error）、`cargo run`（退出码 0）、clippy（零 error），全程绿色 PASS 即合格。

### 文档与样例一致性审计

```powershell
cd temple
.\audit_docs.ps1
```

按章对比"样例源码中的函数 / 结构体 / 枚举 / trait、依赖声明、索引表"与章节正文，输出 `chXX : PASS missing=0`；汇总显示有 0 章不一致即通过。

---

## 🗺️ 章节地图

| 阶段 | 章节 | 主题 |
|------|------|------|
| 地基 | ch01 ~ ch04 | Cargo 上手 · 变量与基本类型 · 函数与控制流 · 猜数字 CLI |
| 核心 | ch05 ~ ch07 | 所有权深度 · 借用与引用 · 生命周期 |
| 建模 | ch08 ~ ch10 | 结构体/枚举/模式匹配 · 字符串 · 集合 |
| 抽象 | ch11 ~ ch14 | 迭代器与闭包 · 泛型 · trait · trait 对象与多态 |
| 系统 | ch15 ~ ch21 | 错误处理 · 文件与 IO · 模块与发布 · 测试 · 智能指针 · CLI 实战 · Weak/循环引用 |
| 并发 | ch22 ~ ch25 | 线程 · Channel · 锁与原子 · Tokio 异步 |
| Web | ch26 ~ ch29 | Axum 路由 · sqlx 数据库 · JWT 认证 · 进销存 REST API 实战 |
| 收官 | ch30 | 知识地图与进阶方向 |
| 科学计算 | ch31 ~ ch39 | ndarray · nalgebra · rayon 并行 · plotters 绘图 · FFI/Python · 数值优化 · 自动微分 · 稀疏矩阵 · ODE 模拟 |
| 前沿 | ch40 ~ ch44 | 李群与刚体姿态 · 图论 petgraph · 持续同调 TDA · 微分拓扑 · GPUI 界面 |

> 完整的关系网图、crate 生态导航与进阶路线，见 [第 30 章·知识收官](docs/chapters/ch30-知识收官与进阶方向.md)。

---

## 🧪 质量状态

> 以下为 2026-12-25 在本机实测（rustc 1.99 / cargo 1.99，Windows），依赖已整体升级到最新稳定版。

| 检查项 | 状态 |
|--------|------|
| 全书样例编译 | 44 crate / 177 个 `[[bin]]`，`cargo build --workspace` **0 error** |
| 静态检查 | `cargo clippy --workspace --all-targets` **0 error / 0 warning**（告警已于 2026-12-25 全部清零） |
| 样例运行断言 | `test_all.ps1` 逐个 `cargo run` 177 个样例，**PASS=177 FAIL=0** |
| 文档↔样例一致性 | `audit_docs.ps1` 44/44 章 `missing = 0` |
| 每章样例索引 | 44/44 章齐全，与 Cargo.toml bin 声明一致 |
| 依赖声明 | 44/44 章与各章 `Cargo.toml` 实际版本一致（含 caret 写法校验） |
| 文档内联代码 | 已抽取 10 个高风险代码块（ch04/17/28/31/33/34/35/41）真实编译+运行通过 |
| 工作区整洁 | 已删除 32 个从不参与编译的 `temple/chNN/main.rs` 占位文件与遗留 `baselearn/` 实验 crate |

> 未纳入自动校验的片段（需外部环境，文档内已明确标注）：ch35 的 PyO3/maturin 流程、ch36 的 argmin 框架示意、ch38 的稀疏直接法（需系统 LAPACK）。

---

## 🤝 参与贡献

- 发现样例与正文不一致、语法不严谨或链接失效，欢迎提 issue 或直接 PR；
- 修改样例后请跑 `temple\test_all.ps1` 与 `temple\audit_docs.ps1` 确认全绿；
- 如果为某章新增了样例，记得运行 `temple\insert_sample_index.ps1` 幂等刷新该章的「样例索引」。

---

## 📄 许可证与参考说明

- 本项目文档与样例代码均以 **MIT License** 开源，详见根目录 [LICENSE](LICENSE)。
- 章节知识体系的编排参考了官方 *The Rust Programming Language*（The Book）与 Rust 标准库文档，正文讲解与全部样例均为独立编写。