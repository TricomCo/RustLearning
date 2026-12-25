# 第 21 章 · Weak 弱引用与循环引用

> **本章目标**：掌握 `Weak<T>` 弱引用，理解 `Rc` 循环引用导致的内存泄漏，以及如何在图/树结构中打破它。"分析型问题"里内存干净与否决定成败。
> 学完你将能：识别 Rc 循环引用；用 Weak 修复；为树结构加安全的父指针。

---

## 21.1 Rc 的循环引用：漏内存的经典

### 21.1.1 两个 Rc 互指，两者计数永不为 0

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(i32, RefCell<Rc<List>>),
    Nil,
}

fn main() {
    // a → b ; b → a  形成一个环
    let a = Rc::new(List::Cons(5, RefCell::new(Rc::new(List::Nil))));
    let b = Rc::new(List::Cons(10, RefCell::new(Rc::clone(&a))));

    if let List::Cons(_, link) = &*a {
        *link.borrow_mut() = Rc::clone(&b);     // a 的尾巴改指 b → 现在 a、b 互相持有
    }

    // 此刻：strong(a) = 1(变量 a) + 1(b 的尾巴) = 2
    //      strong(b) = 1(变量 b) + 1(a 的尾巴) = 2
    println!("a={} b={}", Rc::strong_count(&a), Rc::strong_count(&b));   // 2 2

    drop(a);      // a 计数 2→1（b 的尾巴还握着它）
    drop(b);      // b 计数 2→1（a 的尾巴还握着它）
    // 两个计数都停在 1，永远到不了 0 → 永不 Drop → 内存泄漏（静默，不报错不 panic）
}
```

图解：

```text
a(rc1)  ──>  A  ──>  Rc (指向 B)  ──→  B  ──>  Rc (指向 A)  ──→  A
                ↑_______________________________|
```

### 21.1.2 为什么"会漏"

- `Rc` 的逻辑：引用计数减到 0 才 Drop。
- 循环里 A 持有 B 的 +1，B 持有 A 的 +1——**两个永远减不到 0**。
- 这不是编译错误，也不会 panic，是**静默的内存泄漏**——在长生命周期服务里是资源炸弹。

---

## 21.2 Weak<T>：不增加强引用的"旁观指针"

### 21.2.1 概念

`Weak<T>` 可以指向一个 `Rc<T>` 的值，但**不参与"是否存活"的决定**：

| | `Rc<T>` | `Weak<T>` |
|---|---|---|
| 强引用计数（strong_count） | +1 | 0 |
| 弱引用计数（weak_count） | 0 | +1 |
| 是否阻止 Drop | **是** | **否** |
| 访问数据 | `Rc::clone(&x)` | `upgrade()` → Option<Rc<T>> |

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

fn main() {
    let strong = Rc::new(5);
    let weak: Weak<i32> = Rc::downgrade(&strong);   // 降级为弱引用

    println!("strong: {}  weak: {}", Rc::strong_count(&strong), Rc::weak_count(&strong));
    // strong: 1  weak: 1

    match weak.upgrade() {
        Some(v) => println!("值还在: {v}"),
        None => println!("值已被释放"),        // 若 strong 没了，upgrade 得 None
    }

    drop(strong);                              // 强引用清零 → 数据被释放
    assert!(weak.upgrade().is_none());
}
```

- `Rc::downgrade(&r)` 得 `Weak`。
- `weak.upgrade()` 返回 `Option<Rc<T>>`：强引用还在 → Some；已被释放 → None。**这正是"父指针/观察者"该用的形态**。

### 21.2.2 决策表：强 vs 弱

| 场景 | 用哪个 |
|------|--------|
| 拥有数据（决定它何时释放） | `Rc<T>` |
| 只是"偶尔看看"，不能阻止释放 | `Weak<T>` |
| 树：父持子（强），子持父（弱） | parent: `Weak`，children: `Rc` |

---

## 21.3 实战：树的父指针（Rc <=> Weak 的正确姿势）

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,          // 子→父用 Weak，不阻止父释放
    children: RefCell<Vec<Rc<Node>>>,     // 父→子用 Rc，拥有孩子们
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });

    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);   // 子指父（弱）

    println!("leaf: 强引用={}, 弱引用={}",
        Rc::strong_count(&leaf), Rc::weak_count(&leaf)); // 2, 0（自己 + branch.children 的 clone；leaf 没有弱引用）
    println!("branch: 强引用={}, 弱引用={}",
        Rc::strong_count(&branch), Rc::weak_count(&branch)); // 1, 1（leaf.parent 握着一个 Weak）

    // 通过弱引用访问父
    let parent = leaf.parent.borrow().upgrade().unwrap();
    println!("leaf 的父节点 value = {}", parent.value);    // 5

    // 释放 branch 后，leaf 的弱引用并不能让 branch 复活
    drop(branch);
    match leaf.parent.borrow().upgrade() {
        Some(_) => println!("父还存在"),
        None    => println!("父已释放（弱引用升不起来）"),   // ✅
    }
}
```

> 👉 关键收获：弱引用**不能阻止 Drop**——所以树中父节点被删，子节点通过 Weak 看到的是 None，而不是悬垂指针。这是 Rust 把"悬垂"变成"可能 None"的又一例证。

---

## 21.4 如何发现循环引用泄漏（Rust 不会帮你）

1. 打印 `Rc::strong_count` 观察：某个计数永远不变小 → 有环。
2. 用堆分析工具（如 `valgrind --tool=massif`、`heaptrack`）。
3. **经验法则**：凡是用 `Rc` + 深度嵌套 + 反向引用，先想清楚职责边界——谁"拥有"谁。

---

## 🎯 本章实战 + 验收标准

**任务：用 Weak 建一棵可安全释放的二叉树**

把第 19 章的二叉树改成：

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Option<Weak<Node>>>,
    children: RefCell<Vec<Rc<Node>>>,
}
```

1. `attach(parent, child)` 函数：把 child 加入 parent.children，并把 parent 的 Weak 设给 child.parent。
2. 删除某个子树后，用 `upgrade()` 检查其父 Weak 是否 None。
3. 观察：删除前与删除后的 `strong_count` & `weak_count`。

**验收标准**
1. 说清 Rc 循环引用泄漏的机制。
2. 解释 `upgrade()` 为什么返回 Option。
3. 在树结构中作出"谁强谁弱"的职责判断。
4. 能画出一次循环引用泄漏图。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| Rc 互指 | 内存缓慢增长/泄漏 | 换 Weak 打破环 |
| 误用 Weak 当强引用 | upgrade() 突然 None | 想清"谁决定存活" |
| RefCell 中循环 borrow | panic already borrowed | 着手重构数据布局 |
| 以为 Weak 完全不占内存 | 内存缓慢增长 | 弱计数那块"簿记分配"会保留到**最后一个 Weak 也释放**为止 |

---

## 本章小结

- `Rc` 循环引用 = 计数永不归零 = 内存泄漏。
- `Weak<T>`：不阻止 Drop 的旁观指针，用 `upgrade()` → Option<Rc>。
- 树/图："父子"强引用 + "父指针"弱引用，职责分明才安全。
- 识别泄漏：观察 strong_count / 思考谁拥有谁。

**进阶阅读**
- The Rust Book 第 15.6 节
- Rust 语言圣经「循环引用 与 weak」

---

## 📁 本章可运行样例索引（temple/ch21）

本章共 4 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch21 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `weak_basics.rs` | Weak<T> 基础 —— downgrade / upgrade / 计数（第 21.2 节） | `cargo run -p ch21 --bin weak_basics` |
| `cycle_leak.rs` | Rc 循环引用导致内存泄漏（第 21.1 节） | `cargo run -p ch21 --bin cycle_leak` |
| `tree_parent.rs` | 树的父指针 —— 父强子强，子指父用 Weak（第 21.3 节） | `cargo run -p ch21 --bin tree_parent` |
| `tree_attach.rs` | 实战 —— 用 Weak 建可安全释放的二叉树（第 21 章实战任务） | `cargo run -p ch21 --bin tree_attach` |


## ✅ 本章自测

1. 为什么 Rc 循环能物化出来？（→21.1）
2. `Weak::upgrade()` 返回 Option 想表达什么？（→21.2）
3. 树结构里 parent 应该用强还是弱？为什么？（→21.3）
4. 漏内存时怎么快速定位？（→21.4）