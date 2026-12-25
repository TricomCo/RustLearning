# 第 1 章 · 快速上手：Cargo 与工具链

> **本章目标**：搭建好一套可长期使用的 Rust 开发环境，理解 Rust 的工程管理方式。
> 学完本章你将能：使用 `cargo` 创建、构建、运行、测试项目；知道 `.gitignore`、`Cargo.lock`、`Cargo.toml` 各自的作用；用 `rustfmt` 和 `clippy` 保持代码干净。

---

## 1.1 Rust 是什么、为什么值得学

Rust 是一门**系统级编程语言**，2015 年发布 1.0 版本，此后连续多年被评为"最受开发者喜爱的语言"。它主要有三大卖点：

### 1.1.1 性能（Performance）
- Rust 编译为**原生机器码**，没有垃圾回收器（GC），没有运行时虚拟机。
- 性能与 C/C++ 同级，能写出操作系统、数据库引擎、游戏引擎这一级别的程序。

### 1.1.2 内存安全（Memory Safety）
- C/C++ 的梦魇是野指针（dangling pointer）、空指针、缓冲区溢出、数据竞争。
- Rust 通过 **所有权（Ownership）** 与 **借用检查器（Borrow Checker）** 在**编译期**就杜绝了这些错误。
- 这正是本书后续第 5~7 章要彻底讲透的核心内容。

### 1.1.3 工程能力（Productivity）
- 丰富的现代特性：模式匹配、trait（可类比接口）、泛型、零成本抽象、内置包管理器 Cargo。
- 有大型公司背书：Mozilla → Rust 基金会；微软、Google、AWS、字节跳动等都有大规模 Rust 项目。

**对比表（读完即明白 Rust 的定位）：**

| 语言 | 内存安全 | 性能 | 何时用 |
|------|---------|------|--------|
| C/C++ | 运行时自担风险 | 极高 | 底层系统、极致性能 |
| Java/C# | GC 托管，安全 | 较高 | 企业应用、Web 后端 |
| Python/JS | GC 托管，安全 | 中低 | 快速开发、胶水脚本 |
| **Rust** | **编译期保证，无 GC** | **极高** | 系统级 + 现代服务端 |

> 💡 一句话：**Rust 想要"C 的性能"和"Java 的安全性"，且不依赖垃圾回收。**

---

## 1.2 安装工具链：rustup、rustc、cargo

### 1.2.1 三个工具的分工

| 工具 | 作用 | 类比 |
|------|------|------|
| `rustup` | Rust 的**版本管理器**，负责安装/切换工具链 | `nvm`/`pyenv` |
| `rustc` | Rust **编译器**，把源代码编译成机器码 | `gcc`/`javac` |
| `cargo` | **构建系统 + 包管理器** | `npm`/`maven`/`gradle` |

### 1.2.2 安装

- **Windows**：到 https://rustup.rs 下载 `rustup-init.exe` 并运行，按默认选项即可。
- **macOS / Linux**：在终端运行 `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`。

安装完成后，在终端验证：

```bash
# 查看各工具版本（会输出类似 rustc 1.99.0）
rustc --version
cargo --version
rustup --version
```

> ⚠️ **易错点**：若 `cargo` 报"不是内部或外部命令"，通常是因为%PATH% 未生效——**重新打开终端**，或注销重登一次即可。Windows 上默认目录是 `%USERPROFILE%\.cargo\bin`。

### 1.2.3 更新与工具链管理

```bash
rustup update            # 更新所有工具链到最新版
rustc --version          # 查看当前默认版本
rustup toolchain list    # 列出已安装的工具链
rustup default stable    # 切回稳定版
```

Rust 提供三种 release 通道：

| 通道 | 说明 | 何时用 |
|------|------|--------|
| `stable` | 每 6 周发布的稳定版 | ✅ 日常开发 |
| `beta` | 下一版稳定版的预览 | 尝鲜 |
| `nightly` | 每天构建，含实验特性 | 使用 unstable 特性时 |

---

## 1.3 Cargo 项目管理

Cargo 是 Rust 官方构建系统与包管理器。一个标准 Rust 项目结构如下：

```
my_first_app/
├── Cargo.toml    # 项目"身份证"：依赖、元信息、构建配置
├── Cargo.lock    # 锁文件：固定所有依赖的精确版本（自动生成）
├── .gitignore    # Git 忽略规则（cargo new 已自动生成）
├── src/
│   └── main.rs   # 程序入口，main 函数所在
└── target/       # 编译产物目录（build 后自动出现，不用手动管）
```

### 1.3.1 创建并运行你的第一个项目

```bash
# 创建名为 my_first_app 的新项目（二进制 crate）
cargo new my_first_app
cd my_first_app

# 编译并运行（相当于自动完成 编译 + 执行）
cargo run

# 只编译不运行
cargo build

# 只做编译检查，不生成产物（最快，日常开发最常用）
cargo check

# 编译 release 版（开启优化，产物在 target/release/ 下）
cargo build --release
```

`cargo new` 生成的 `src/main.rs` 内容：

```rust
fn main() {
    println!("Hello, world!");
}
```

执行 `cargo run` 后终端将打印 `Hello, world!`。

> 💡 **四者的区别记忆**：
> - `check` = 只查语法和类型错误（最快）
> - `build` = check + 生成调试版二进制（中等）
> - `run` = build + 立即执行
> - `build --release` = 带优化编译的执行文件（交付用）

### 1.3.2 Cargo.toml 解剖（上手看懂配置文件）

以本手册配套样例的 `temple/ch01/Cargo.toml` 为例（你也可以用自己的 `cargo new` 项目对照）：

```toml
[package]
name = "ch01"           # 项目名（也决定最终二进制名）；`cargo new` 生成的会是你的目录名
version = "0.1.0"       # 版本号（语义化版本 semver）
edition = "2024"        # Rust 大版本（edition，决定语言规则）

[dependencies]          # 项目依赖的第三方库(以后学的)
  # 形如: rand = "0.10" 即依赖 rand 库
```

| 字段 | 含义 |
|------|------|
| `name` | 项目/包名，发布到 crates.io 用的名字 |
| `version` | 版本号，采用 `主.次.修订` 语义化版本 |
| `edition` | Rust 语言版本，2024 号含义是"2024 语言规格"，新版工具链默认此值 |
| `[dependencies]` | 在此声明第三方依赖（后面章节详解） |

**关于 `Cargo.lock`：**
- **二进制项目（app）**：应提交到版本库，保证所有人构建出完全一致的依赖版本。
- **库项目（lib）**：通常不提交，由下游项目决定版本解析。

---

## 1.4 开发环境配置（编辑器 + 工具）

推荐搭配：**VS Code + rust-analyzer 插件**。rust-analyzer 提供智能补全、悬停文档、跳转定义、**实时错误提示**——对初学者极其友好。

### 1.4.1 rust-analyzer 配置步骤

1. VS Code 扩展市场搜索 **`rust-analyzer`**，安装（由 rust-lang 官方维护）。
2. 打开你的项目目录（比如刚 `cargo new` 出来的 `my_first_app`，或本手册的 `temple/`）。
3. 打开任意 `.rs` 文件，写入并触发补全，体验智能提示。
4. 若提示找不到 `rust-analyzer` 二进制，重启 VS Code 或让它自动下载。

### 1.4.2 rustfmt 与 clippy（代码质量双剑）

| 工具 | 作用 | 运行方式 |
|------|------|----------|
| `rustfmt` | **自动格式化**：统一缩进、换行、引号风格 | `cargo fmt` |
| `clippy` | **静态检查**：发现常见陷阱与可优化写法 | `cargo clippy` |

```bash
cargo fmt             # 一键整理代码格式
cargo clippy          # 跑静态代码分析，输出警告与建议
cargo clippy -- -D warnings   # 把警告当错误，强制零警告
```

> ⚠️ **易错点**：rust-analyzer 报红但 `cargo check` 却能通过？大概率是编辑器扩展缓存问题，重启 rust-analyzer（命令面板输入 `rust-analyzer: Restart server`）即可。

---

## 🎯 本章实战 + 验收标准

**任务 1：Cargo 全家福**
```bash
cargo new my_first_app
cd my_first_app
cargo check            # 通过
cargo run              # 打印 Hello, world!
cargo fmt              # 格式化后 cargo fmt --check 显示无差异
cargo clippy           # 无任何警告
```

**任务 2：读懂一个项目**
打开 `temple/ch01/Cargo.toml`（或自己 `cargo new` 的项目），逐个字段说出含义；在 `src/main.rs` 改一行输出自己的名字，`cargo run` 验证。

**验收标准（能全部答对即通过本章）**
1. `cargo check` / `cargo build` / `cargo run` / `cargo build --release` 的区别；
2. `Cargo.toml` 与 `Cargo.lock` 的分工；
3. `rustfmt` 和 `clippy` 分别做什么；
4. 能解释为什么 release 版比 debug 版快（提示：优化开关）。

---

## ⚠️ 常见陷阱速查

| 现象 | 原因 | 解决办法 |
|------|------|---------|
| `cargo` 命令找不到 | PATH 未刷新 | 重开终端；手动加入 `.cargo\bin` |
| rust-analyzer 报错但 `cargo check` 通过 | 扩展缓存 | 重启 rust-analyzer server |
| IDE 编译错误信息乱码 | 终端编码 | 终端执行 `chcp 65001` 切 UTF-8 |
| 想快速确认某段代码对不对 | —— | 用 `cargo check`（最快）而非 `cargo build` |

---

## 本章小结

- Rust 核心价值 = **性能 + 内存安全 + 工程能力**。
- `rustup` 管版本、`rustc` 编译、`cargo` 构建与依赖管理，三者分工明确。
- Cargo 项目标准结构：`Cargo.toml`（配置）、`Cargo.lock`（锁版本）、`src/`（源码）、`target/`（产物）。
- 开发四件套：rust-analyzer（提示）+ `cargo check`（快查）+ `cargo fmt`（格式）+ `cargo clippy`（质量）。

**进阶阅读**
- The Rust Book 第 1 章 `Getting Started`
- Rust 语言圣经 第 1 章「安装与环境」

---

## 📁 本章可运行样例索引（temple/ch01）

本章共 2 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch01 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `hello_world.rs` | Hello, world! 与 println! 家族 | `cargo run -p ch01 --bin hello_world` |
| `toolchain_meta.rs` | 读懂 Cargo 元信息与编译期常量 | `cargo run -p ch01 --bin toolchain_meta` |


## ✅ 本章自测（附答案位置）

1. Rust 靠什么本领在“没有 GC”的前提下保证内存安全？(→ 第 5 章所有权)
2. `Cargo.lock` 该不该提交进 Git？为什么？(→ 见 1.3.2)
3. 为什么不建议用 `cargo run` 频繁做编译检查？(→ 见 1.3.1 check 用途)
