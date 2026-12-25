// ⚠️ 依赖上文工程结构：这是 my_utils crate 的 src/main.rs，靠同 package 的 lib 暴露同名 crate
// ⚠️ 依赖上文工程结构：这几行要放在 crate 的某个模块文件里，math / helper 是同级模块（src/math.rs、src/helper.rs）
// ⚠️ 依赖上文工程结构：这是 src/lib.rs 的内容，math 是 src/math.rs
// ⚠️ 依赖上文工程结构：wordcount 是本章建的库 crate，本块是它的调用示例
# 第 17 章 · 模块系统、crate 与发布

> **本章目标**：掌握 Rust 代码组织的三个层次：`crate`（库/二进制）→ `mod`（模块）→ `use`（路径导入）。理解 Cargo 的依赖管理与二进制发布。
> 学完你将能：把大项目拆成多模块；写库可被别项目 `use`；用 `pub` 控制可见性；将自己的 crate 发布到 crates.io 并作为依赖使用。

---

## 17.1 crate：编译单元与包种类

### 17.1.1 crate 两形态

| 形态 | 以何处为入口 | 产物 |
|------|------------|------|
| **binary crate** | `src/main.rs` | 可执行文件 |
| **library crate** | `src/lib.rs` | 可被别 crate 引用的库 |

一个 package 可以同时有：

```text
my_utils/
├── Cargo.toml          # package 的清单
├── src/
│   ├── main.rs         # binary crate 入口
│   └── lib.rs          # library crate 入口（可共用 src 部分）
```

### 17.1.2 相互引用

```rust
// ⚠️ 依赖多文件工程结构（main.rs / lib.rs / math.rs 等），不能作为单文件编译。
// main.rs 引用 library crate
// 因为同名 package 默认把 library crate 暴露为 crate 名直接可用：
fn main() {
    println!("{}", my_utils::add(1, 2));
}
```

```rust
// lib.rs
pub fn add(a: i32, b: i32) -> i32 { a + b }
```

> Cargo 会自动把 `src/lib.rs` 暴露为同名 crate，main.rs 直接用名字调用即可。

---

## 17.2 mod 模块与可见性 pub

### 17.2.1 内联模块

```rust
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
    fn secret() {}                      // 默认私有，模块内部可见
}

fn main() {
    println!("{}", math::add(2, 3));    // ✅ pub 可访问
    // math::secret();                  // ❌ 私有
}
```

### 17.2.2 文件分割模块

```text
src/
├── main.rs           mod math;
└── math.rs           pub fn add(...) {...}
```

```rust
// ⚠️ 依赖多文件工程结构（main.rs / lib.rs / math.rs 等），不能作为单文件编译。
// main.rs
mod math;                       // 把 math.rs 作为 math 模块装载
fn main() {
    println!("{}", math::add(1, 2));
}
```

```rust
// math.rs
pub fn add(a: i32, b: i32) -> i32 { a + b }
```

### 17.2.3 文件夹模块（mod.rs / 2018 风格两种均可）

```text
src/
├── main.rs
├── math.rs              # 2018 风格：模块声明文件
└── math/
    ├── add.rs
    └── mul.rs
```

```rust
// ⚠️ 依赖多文件工程结构（main.rs / lib.rs / math.rs 等），不能作为单文件编译。
// main.rs
mod math;
```

```rust
// ⚠️ 依赖多文件工程结构（main.rs / lib.rs / math.rs 等），不能作为单文件编译。
// math.rs  (2018 风格：math.rs 同文件夹 math/ 并声明子模块)
pub mod add;
pub mod mul;
```

### 17.2.4 可见性小结

| 关键字 | 可见范围 |
|--------|---------|
| `pub` | 全部（对外暴露） |
| `pub(crate)` | 当前 crate 内 |
| `pub(super)` | 父模块 |
| `pub(in path)` | 指定路径 |
| （默认） | 当前模块及其子模块 |

---

## 17.3 use 与路径

### 17.3.1 绝对/相对路径

```rust
// ⚠️ 依赖多文件工程结构（main.rs / lib.rs / math.rs 等），不能作为单文件编译。
// 绝对路径：crate 开头
use crate::math::add;
// 相对路径：self / super
use self::math::mul;
use super::helper;       // 上一层模块
```

### 17.3.2 常用导入语法

```rust
// ⚠️ 依赖多文件工程结构（main.rs / lib.rs / math.rs 等），不能作为单文件编译。
use std::collections::HashMap;
use std::io::{self, Read, Write};     // {} 混合导入
use std::cmp::Ordering::*;            // glob 导入（谨慎用）
use crate::math::{add, mul};          // 多符号
use crate::math as m;                 // as 改名
```

> ⚠️ `*` glob 导入冲突风险高，显式列名更好。

### 17.3.3 重新导出（Re-export）

```rust
// ⚠️ 依赖多文件工程结构（main.rs / lib.rs / math.rs 等），不能作为单文件编译。
// lib.rs 把子模块的类型再导出到顶层，用户用起来更顺
pub use math::add;                    // 用户直接 use my_utils::add;
```

这是设计公开 API 的常用手段：内部随便分层，对外暴露扁平且简洁的接口。

---

## 17.4 引入第三方依赖

```toml
# Cargo.toml
[dependencies]
rand = "0.10"         # 版本用 "0.10.x"（语义化）
serde = { version = "1", features = ["derive"] }
anyhow = "1"
```

```rust
use rand::RngExt;                    // rand 0.10 的随机数 trait
fn main() {
    let n = rand::rng().random_range(1..=100);   // rand 0.10
    println!("{n}");
}
```

更新、锁定、迁移：

```bash
cargo add serde               # 添加依赖（会写进 Cargo.toml）
cargo update                  # 忽略 Cargo.lock，把依赖升到允许范围内的最新版
cargo tree                    # 查看依赖树（谁依赖了谁）
cargo audit                   # 安全公告扫描（需先 cargo install cargo-audit）
```

> 💡 `Cargo.lock`：可执行程序**必须提交**（固定依赖版本保证可重现构建）；库通常不提交。

---

## 17.5 工程组织规范（示例复盘）

把第 16 章的词频统计工具拆成可复用组件：

```text
wordcount/
├── Cargo.toml
└── src/
    ├── main.rs        # 入口：解析参数 + 调用库
    ├── lib.rs         # pub use wc::count_words;
    ├── wc.rs          # count_words 等逻辑
    └── errors.rs      # 自定义错误
```

```rust
// ⚠️ 依赖多文件工程结构（main.rs / lib.rs / math.rs 等），不能作为单文件编译。
// lib.rs
pub mod wc;
pub use wc::count_words;

// wc.rs
use std::collections::HashMap;
pub fn count_words(text: &str) -> HashMap<&str, u32> {
    let mut freq = HashMap::new();
    for w in text.split_whitespace() {
        *freq.entry(w).or_insert(0) += 1;
    }
    freq
}
```

外面的人就可以：

```toml
[dependencies]
wordcount = "0.1.0"
```

```rust
// ⚠️ 依赖多文件工程结构（main.rs / lib.rs / math.rs 等），不能作为单文件编译。
use wordcount::count_words;
fn main() {
    let f = count_words("a a b");
    println!("a: {}", f["a"]);
}
```

---

## 17.6 发布到 crates.io

```bash
# 1. 登录
cargo login <API_TOKEN>

# 2. 检查
cargo package --list         # 确认包含的文件
cargo publish --dry-run       # 试发布

# 3. 发布
cargo publish
```

发布前注意事项：
- `Cargo.toml` 里填好 `description`、`license`、`repository`。
- 用 `cargo test` 保证库行为正确。
- 版本号语义化（semver）：`0.x` 阶段**次版本号即不兼容**——`0.1.0 → 0.2.0` 表示破坏性变更，`0.1.0 → 0.1.1` 表示向后兼容的修复/小改进；升到 `1.0` 之后才是经典规则：主版本不兼容、次版本加特性、修订号修 bug。

---

## 🎯 本章实战 + 验收标准

**任务：把我第 16 章的词频工具重构成三模块工程**

1. 新建 `lib.rs`（放 `count_words` 逻辑，`pub`）。
2. 新建 `errors.rs`（自定义错误）。
3. `main.rs` 只处理参数与 IO，逻辑调用库。
4. 用你的工具处理一个文件，观察模块划分后代码如何更清晰。

**验收标准**
1. 说出 crate / mod / use 三层结构。
2. 掌握 pub、pub(crate)、私有三种可见性。
3. 会建依赖 + `pub use` 重导出。
4. 理解 Cargo.lock 对 binary 的意义。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 忘加 pub | 外部调用不到 | pub 逐级暴露 |
| mod.rs 老风格 vs 2018 | 找不到模块文件 | 两种布局二选一保持一致 |
| glob 冲突 | ambiguous name | 用显式导入 |
| 库项目也提交 Cargo.lock | 下游被迫用你的精确版本 | 库不提交；binary/应用提交 |
| 发布内容泄露 | 私密文件被打进包 | `cargo package --list` 检查 |

---

## 本章小结

- crate（binary/library）→ mod（文件模块）→ use/path（引用）三层组织。
- pub 可见性分层：pub / pub(crate) / pub(super) / 默认私有。
- `pub use` 重导出打造友好公共 API。
- Cargo 依赖管理 + 语义化版本 + crates.io 发布流程。

**进阶阅读**
- The Rust Book 第 7 章
- Cargo 官网手册

---

## 📁 本章可运行样例索引（temple/ch17）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch17 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `mod_inline.rs` | 内联模块 —— 模块划分与 pub 可见性（第 17.2.1 节） | `cargo run -p ch17 --bin mod_inline` |
| `visibility.rs` | 可见性层级 —— pub / pub(crate) / pub(super) / 私有（第 17.2.4 节） | `cargo run -p ch17 --bin visibility` |
| `use_paths.rs` | use 路径 —— 各种导入写法（第 17.3 节） | `cargo run -p ch17 --bin use_paths` |
| `reexport.rs` | 重新导出 pub use —— 打造扁平友好的 API（第 17.3.3 节） | `cargo run -p ch17 --bin reexport` |
| `wordcount_modules.rs` | 实战 —— 第16章词频工具重构成三模块工程（第 17.5 节） | `cargo run -p ch17 --bin wordcount_modules` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`area()`, `crate_level()`, `get()`, `internal()`, `mul()`, `ping()`, `private_helper()`, `public_entry()`, `secret_value()`, `super_visible()`
- 结构体：`Rect`
- 枚举：—
- trait：—


## ✅ 本章自测

1. main.rs 与 lib.rs 的关系？（→17.1）
2. 私有函数怎么在外部使用？（→17.2.4）
3. Cargo.lock 对库项目应该提交吗？（→17.4）
4. pub use 的价值在你重构成 lib 时怎么体现？（→17.5/17.3.3）