# 第 14 章 · trait 对象与多态

> **本章目标**：掌握"动态分发"的途径——trait 对象 `dyn Trait`，理解它与泛型的取舍。知道 `Box<dyn Trait>` 的运作原理。
> 学完你将能：用 `dyn Trait` 写出运行时多态；在"编译期多态"与"运行时多态"间做取舍；理解 `dyn` 的 `'static`/`+ Send` 边界含义。

---

## 14.1 静态多态 vs 动态多态

### 14.1.1 泛型是静态多态（编译期）

```rust
// ⚠️ 依赖上文：Shape / Circle / Square 定义见 14.1.1
fn area<T: Shape>(s: &T) -> f64 { s.area() }
```

编译器对每种具体类型生成一份代码（单态化），**零运行时开销**，代价是"T 是什么"必须在编译期确定——你没法写一个"函数接受一堆不同类型的 Shape 的列表"。

### 14.1.2 动态多态（运行期）：dyn Trait

需要一个 trait 对象列表时（不同类型混装），泛型不好使：

```rust
trait Shape { fn area(&self) -> f64; }          // 本章自足：先定义最小 Shape
struct Circle { r: f64 }
impl Shape for Circle { fn area(&self) -> f64 { 3.14159 * self.r * self.r } }
struct Square { side: f64 }
impl Shape for Square { fn area(&self) -> f64 { self.side * self.side } }

fn main() {
    // 泛型版做不到：Vec<T> 里 T 只能是一个具体类型
    // 用 trait 对象，就能把 Circle 和 Square 装进同一个 Vec
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { r: 2.0 }),
        Box::new(Square { side: 3.0 }),
    ];
    for s in &shapes {
        println!("{}", s.area());     // 运行时通过 vtable 找到各自的 area
    }
}
```

- `dyn Shape` 表示**任何实现了 Shape 的类型**，具体类型要到运行时才见分晓。
- 调用时通过函数指针表（vtable）跳转——**动态分发**，比静态多了次指针间接跳转。

### 14.1.3 对照表

| 方式 | 语法 | 分发时机 | 性能 | 灵活性 |
|------|------|---------|------|--------|
| 泛型 | `fn f<T: Shape>(s: &T)` | 编译期（单态化） | 快（无间接） | 小于：类型必须编译期可知 |
| trait 对象 | `fn f(s: &dyn Shape)` | 运行期（vtable） | 稍慢（间接跳转） | 大：可混装异构类型 |

> 💡 经验法则：能静态少用动态；需要"异构集合 / 插件式架构"才上 `dyn`。

---

## 14.2 为什么必须用 Box/& 包 dyn？——非定长类型

### 14.2.1 `dyn Trait` 是胖指针（动态尺寸）

```rust
trait Shape {
    fn area(&self) -> f64;
}
struct Circle { r: f64 }
impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.r * self.r }
}

fn main() {
    let c = Circle { r: 2.0 };
    let s: &dyn Shape = &c;      // 胖指针：数据指针 + vtable 指针（64 位下 16 字节）
    println!("面积 = {:.3}", s.area());
    println!("胖指针大小 = {} 字节", std::mem::size_of_val(&s));   // 16
    println!("Circle 本身 = {} 字节", std::mem::size_of::<Circle>()); // 8
}
```

- `&dyn Shape` 内部 = 数据指针 + vtable 指针，两者成对（**胖指针/宽指针**）。
- 因为具体大小运行时才知（`dyn Shape: !Sized`），**不能直接拥有**，必须靠 `Box<T>`/`&T` 间接持有。

```rust
let b: Box<dyn Shape> = Box::new(Circle { r: 2.0 });      // ✅ Box<dyn Shape>
// let s: dyn Shape = Circle { r: 2.0 };                  // ❌ the size for values of type `dyn Shape`
                                                          //    cannot be known at compilation time
```

---

## 14.3 `dyn` 的两个边界：+ Send / + Sync / 'static

`dyn Trait` 本身是 **`!Sized`（动态大小类型）**；要叠加 trait 约束或 auto trait（`Send`/`Sync`），用 `+` 连接：

```rust
let c = Circle { r: 2.0 };

// ⚠️ 依赖上文：Shape / Circle 定义见 14.2.1
let a: Box<dyn Shape> = Box::new(Circle { r: 1.0 });              // 最常用
let b: Box<dyn Shape + Send + Sync> = Box::new(Circle { r: 1.0 }); // 要跨线程共享时
let d: &(dyn Shape + '_) = &c;                                     // 借用版，对象生命期跟随借用
```

- 第 22 章会看到：把 trait 对象丢进 `thread::spawn` 通常要 `+ Send`。
- **生命期默认值**：`Box<dyn Shape>` 隐含 `+ 'static`（因为 Box 自己拥有数据）；`&'a dyn Shape` 隐含 `+ 'a`（跟随借用）。所以"`Box<dyn Trait>` 默认 'static"不是缺陷，而是"持有即拥有"的自然结果；真要装进短命引用，得写成 `Box<dyn Shape + 'a>`。

---

## 14.4 `impl Trait`：语法糖的另一面

### 14.4.1 位置用途

```rust
// 返回值 impl Trait：返回某个匿名具体类型（编译期固定）
fn make_shape(kind: &str) -> impl Shape {   // ❌ 两个分支返回不同类型 → E0308
    match kind {
        "circle" => Circle { r: 1.0 },
        _        => Square { side: 1.0 },
    }
    // 注意: 上面所有分支必须返回同一具体类型!
}
```

> ⚠️ `make_shape` 如果用 `impl Shape` 返回，分支要返回**同一类型**（Rust 编译器对同名 impl Trait 多分支返回不同具体类型会报 E0308）。要么改成 `Box<dyn Shape>`。

### 14.4.2 impl Trait vs dyn Trait vs 泛型

| | 泛型 `T: Shape` | `impl Shape` | `dyn Shape` |
|---|---|---|---|
| 谁决定类型 | 调用者（单态） | 实现者（单态） | 运行时（动态） |
| 尺寸 | 编译期 | 编译期 | 运行期（胖指针） |
| 异构集合 | 不能 | 不能 | 能 |
| 典型应用 | 通用算法 | 简单返回类型 | 插件/集合 |

---

## 🎯 本章实战 + 验收标准

**任务：动物声音模拟器（多态版）**

```rust
trait Voice {
    fn speak(&self) -> String;
}

#[derive(Clone)]
struct Dog { name: String }
impl Voice for Dog {
    fn speak(&self) -> String { format!("{}汪汪", self.name) }
}
#[derive(Clone)]
struct Cat { name: String }
impl Voice for Cat {
    fn speak(&self) -> String { format!("{}喵喵", self.name) }
}

fn main() {
    let animals: Vec<Box<dyn Voice>> = vec![
        Box::new(Dog { name: String::from("旺财") }),
        Box::new(Cat { name: String::from("咪咪") }),
    ];
    for a in &animals {
        println!("{}", a.speak());
    }
}
```

**扩展任务**
1. 给上面加一种 Bird，观察异构列表是否还能编译。
2. 尝试让 `make_voice(kind: &str) -> impl Voice`（预期会遇到 E0308，思考换成 Box 解法）。
3. 对比 `Vec<Box<dyn Voice>>` 与 `Vec<Dog>` 的内存布局差异（胖指针 vs 定长）。

**验收标准**
1. 能说出 dyn vs 泛型的取舍。
2. 解释为什么 dyn 必须用胖指针包一层。
3. 说清 `+ Send` / `'static` 分别在什么场景出现，以及 `Box<dyn T>` 与 `&'a dyn T` 的默认对象生命期有何不同。
4. 能区分 impl Trait 与 dyn Trait。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 想直接持有 dyn | `the size for values of type dyn ... cannot be known` | 用 `Box<dyn Trait>` 或 `&dyn Trait` |
| impl Trait 多分支返回不同型 | E0308 mismatched types | 换 Box<dyn>或统一具体类型 |
| trait 对象超边界 | dyn Shape not Send | 加 + Send，或数据换 Arc |
| 默认对象生命期被绊倒 | `the parameter type may not live long enough` | 显式写 `&'a (dyn Trait + 'a)`，或把数据 move 进 `Box<dyn Trait>` |

---

## 本章小结

- 泛型=编译期多态（单态化，零成本）；`dyn Trait`=运行期多态（vtable，灵活）。
- 异构集合/插件架构用 `Box<dyn Trait>`。
- `impl Trait` 用于"匿名具体类型"的返回，编译期固定，类型须统一。
- 边界：`Box<dyn Trait + Send/Sync>`、`+ 'static` 是线程/生存期搭配。

**进阶阅读**
- The Rust Book 第 17.2 节
- Rust 语言圣经「trait 对象」

---

## 📁 本章可运行样例索引（temple/ch14）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch14 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `static_vs_dynamic.rs` | 静态多态 vs 动态多态（第 14.1 节） | `cargo run -p ch14 --bin static_vs_dynamic` |
| `dyn_box_why.rs` | 为什么 dyn 必须用 Box/& 包 —— 动态大小类型（第 14.2 节） | `cargo run -p ch14 --bin dyn_box_why` |
| `impl_trait.rs` | impl Trait —— 匿名具体类型返回（第 14.4 节） | `cargo run -p ch14 --bin impl_trait` |
| `make_shape.rs` | make_shape —— impl Trait 不能多分支返回不同型（第 14.4.1 节 E0308 教学） | `cargo run -p ch14 --bin make_shape` |
| `animal_sounds.rs` | 实战 —— 动物声音模拟器（多态版，第 14 章实战任务） | `cargo run -p ch14 --bin animal_sounds` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`area_dyn()`, `area_static()`, `make_shape_bad()`, `make_shape_boxed()`, `make_text()`, `name()`, `print_both()`, `total_area()`
- 结构体：—
- 枚举：—
- trait：`Speak`


## ✅ 本章自测

1. `Vec<Box<dyn Shape>>` 的元素为什么是 Box 而不是 dyn？(→14.2)
2. impl Trait 与 dyn Trait 的主要差别？(→14.4)
3. 什么需求下必须上 dyn 而不是泛型？(→14.1.2)
4. `+ Send` 何时需要？(→14.3)