# 第 13 章 · trait 与常用标准 trait

> **本章目标**：掌握 Rust 的接口机制——trait。它是 Rust 抽象体系的枢纽：类似 C#/Java 的接口、C++ 的纯虚类，但能力更强大（可给任意类型实现而不修改原类型）。
> 学完你将能：定义/实现 trait；用派生宏 derive 快速获得常用能力；解释 Display vs Debug；正确书写 trait bound。

---

## 13.1 trait：定义与实现

### 13.1.1 定义 trait——一个行为集合

```rust
trait Speak {
    fn speak(&self) -> String;              // 必须实现
    fn name(&self) -> &str;                 // 必须实现
}
```

> 💡 Rust 技术上允许非 ASCII 标识符（`trait 会说话 { ... }` 是合法的），但**社区约定一律用 ASCII CamelCase** 命名 trait（`Speak`、`Display`），否则跨平台工具链和生态库都会别扭。本书全部使用 ASCII 命名。

### 13.1.2 为类型实现 trait

```rust
trait Speak {
    fn speak(&self) -> String;
    fn name(&self) -> &str;
}

struct Dog { name: String }
struct Cat { name: String }

impl Speak for Dog {
    fn speak(&self) -> String { format!("{}: 汪汪", self.name) }
    fn name(&self) -> &str { &self.name }
}
impl Speak for Cat {
    fn speak(&self) -> String { format!("{}: 喵喵", self.name) }
    fn name(&self) -> &str { &self.name }
}

fn main() {
    let d = Dog { name: String::from("旺财") };
    let c = Cat { name: String::from("咪咪") };
    println!("{}", d.speak());
    println!("{}", c.speak());
}
```

### 13.1.3 derive 派生宏：一键实现常用 trait

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point { x: i32, y: i32 }

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone();               // Clone
    println!("{a:?}");               // Debug
    println!("{}", a == b);          // PartialEq
}
```

对照表：

| 派生 trait | 提供能力 | 类似 |
|-----------|---------|------|
| `Debug` | `{:?}` 打印调试信息 | `ToString()` in C# |
| `Clone` | `.clone()` 深拷贝 | `ICloneable` |
| `Copy` | 赋值即拷贝（栈上类型） | — |
| `PartialEq` | `==`、`!=` | `IEquatable` |
| `Eq` | 标记"完全等价"（自反/对称/传递），浮点不能实现 | 需 PartialEq |
| `PartialOrd` | `< > <= >=`（部分可比较） | `IComparable` |
| `Ord` | 完全排序 | 需 PartialOrd+Eq |
| `Hash` | 哈希 | `GetHashCode()` |

### 13.1.4 默认方法：子类型可覆盖

```rust
trait Greeter {
    fn greet(&self) -> String {
        String::from("Hello!")        // 默认实现
    }
}
struct English;
impl Greeter for English {}           // 直接用默认
struct Chinese;
impl Greeter for Chinese {
    fn greet(&self) -> String { String::from("你好!") }   // 覆盖
}
```

### 13.1.5 孤儿规则（Orphan Rule）

> 实现 trait 要求：**trait 与类型至少有一个在你自己的 crate 里**。即不能为外部类型实现外部 trait（如标准库的 `Display` 不能给标准库的 `Point` 实现，因为两个都在标准库）。

```rust
// 错误：为外部类型实现外部 trait
// impl Display for Vec<i32> { ... }   // ❌ Orphan rule
```

---

## 13.2 Display vs Debug：两种打印

| trait | 格式 | 用途 |
|-------|------|------|
| `Display` | `{}` | **面向用户**的友好输出（终端里给人看） |
| `Debug` | `{:?}` | **调试输出**（开发输出完整信息） |
| `Debug` 美化 | `{:#?}` | 多行缩进调试输出 |

```rust
#[derive(Debug)]
struct Person { name: String, age: u8 }

impl std::fmt::Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}（{}岁）", self.name, self.age)
    }
}

fn main() {
    let p = Person { name: String::from("张三"), age: 30 };
    println!("{}", p);        // 张三（30岁）
    println!("{:?}", p);      // Person { name: "张三", age: 30 }
}
```

> ⚠️ `Debug` 自动 derive；`Display` 必须手动实现（它不自动 derived）。

---

## 13.3 trait bound：泛型约束

### 13.3.1 多种写法

```rust
// 写法一：内联约束
fn largest<T: PartialOrd + Clone>(v: &[T]) -> T { todo!() }

// 写法二：where 子句（多约束时更清晰，推荐）
fn largest<T>(v: &[T]) -> T
where
    T: PartialOrd + Clone,
{ todo!() }

// 写法三：多参数
fn both<T: Display, U: Display>(a: T, b: U) { println!("{a} {b}"); }
```

### 13.3.2 使用场景：做"必须支持某能力"的约束

```rust
fn print_all<T>(items: Vec<T>)
where
    T: Display,
{
    for item in items { println!("{item}"); }
}
print_all(vec![1, 2, 3]);                    // Display 满足 ✅
print_all(vec![vec![1]]);                    // Vec 不实现 Display ❌
```

### 13.3.3 trait bound 与多态

泛型 + bound 是**编译期多态**（静态分发），性能零成本；第 14 章的 trait 对象是运行时多态（动态分发），灵活但略有运行时开销。

---

## 🎯 本章实战 + 验收标准

**任务：实现自己的 trait + derive**

```rust
// 1. 定义一个 Shape trait，包含 fn area(&self) -> f64;
// 2. 对 Circle/Square/Rectangle 三个结构体实现
// 3. 为它们 derive Debug + Clone
// 4. 写一个泛型函数 fn area_sum<T: Shape>(shapes: &[T]) -> f64
#[derive(Debug, Clone)]
struct Circle { r: f64 }

trait Shape {
    fn area(&self) -> f64;
}
impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.r * self.r }
}

fn main() {
    let c = Circle { r: 2.0 };
    println!("{}", c.area());
}
```

**扩展任务**
1. 给自定义类型实现 `Display`。
2. 用 `where` 子句写复杂的多个约束。
3. 尝试实现一个带默认方法的 trait 并覆盖默认。

**验收标准**
1. 定义与实现 trait 的语法。
2. derive 与手动 impl 的区别。
3. 说出孤儿规则。
4. 三种 trait bound 写法你选择偏好。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 忘了 derive | 不能打印 {:?} | 加 `#[derive(Debug)]` |
| 实现外部 trait | orphan rule | 用新类型模式 newtype 或本 crate 类型 |
| 泛型忘了加约束 | `the trait bound ... is not satisfied` | 在泛型参数上补 `T: 需要的trait`（或 where 子句） |
| 混用 Display/Debug | trait bound 不匹配 | 明确函数需要哪个 |

---

## 本章小结

- trait = 行为规范 = 接口；`impl Trait for Type { }`；默认方法 + derive 宏快速获得能力。
- Display（用户友好）vs Debug（调试信息）的区别。
- trait bound：`T: bound` / `where`；泛型+bound = 静态多态，零成本。
- 孤儿规则限制"为外部类型实现外部 trait"。

**进阶阅读**
- The Rust Book 第 10.2 节
- Rust 语言圣经「trait」

---

## 📁 本章可运行样例索引（temple/ch13）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch13 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `trait_basics.rs` | trait —— 定义、实现与默认方法（第 13.1 节） | `cargo run -p ch13 --bin trait_basics` |
| `derive_demo.rs` | derive 派生宏 —— 一键获得常用能力（第 13.1.3 节） | `cargo run -p ch13 --bin derive_demo` |
| `display_debug.rs` | Display vs Debug —— 两种打印格式化（第 13.2 节） | `cargo run -p ch13 --bin display_debug` |
| `trait_bound.rs` | trait bound —— 泛型约束的三种写法（第 13.3 节） | `cargo run -p ch13 --bin trait_bound` |
| `shape_area.rs` | 实战 —— Shape trait + derive + 泛型面积和（第 13 章实战任务） | `cargo run -p ch13 --bin shape_area` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`area_sum()`, `describe()`, `get_language()`, `largest_inline()`, `largest_where()`, `show_both()`, `square_len()`
- 结构体：`Tiny`
- 枚举：`AnyShape`, `Color`
- trait：—


## ✅ 本章自测

1. trait 和 Java interface / C# interface 的异同？（→ 13.1）
2. derive(Debug) 和手动 impl Display 的区别？（→ 13.2）
3. 为什么孤儿规则存在？（→ 13.1.5）
4. `fn f<T: Display>(v: T)` vs `fn f(v: impl Display)` 有区别吗？（→ 提示：impl Trait 语法糖）