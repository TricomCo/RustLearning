# 第 4 章 · 第一个程序：猜数字 CLI

> **本章目标**：综合运用前 3 章的知识，独立完成一个可交互的完整程序，并首次引入第三方依赖 `rand`。
> 学完你将能：掌握标准输入读取、字符串解析、循环 + 条件组合，理解 `Cargo.toml` 依赖的添加方式。

---

## 4.1 程序结构分析

一个 Rust 程序的骨架我们已经见过了。开始写项目：

```bash
cargo new guessing_game
cd guessing_game
```

`src/main.rs` 初始内容：

```rust
use std::io;  // 标准输入输出库

fn main() {
    println!("猜一个数字!");
}
```

### 4.1.1 `use std::io` 是什么？

- `std` 是标准库，`io` 是其 I/O 模块。
- `use std::io;` 把 `io` 引入当前作用域，之后能写 `io::stdin()`。
- 若不加 `use`，就得写全路径 `std::io::stdin()`。

---

## 4.2 读取用户输入

### 4.2.1 `stdin` 读取一行

```rust
use std::io;

fn main() {
    println!("猜一个 1~100 的数字!");

    let mut guess = String::new();     // 可变空字符串（第 9 章深入）
    io::stdin()
        .read_line(&mut guess)         // 把用户输入追加进 guess
        .expect("读取失败");            // Result 解包（第 15 章详解）

    println!("你输入的是: {guess}");
}
```

几个重点：
- **`String::new()`**：创建一个空的、可变的 UTF-8 字符串。
- **`&mut guess`**：借用 guess 的可变引用，让 `read_line` 往里写——这就是 Borrowing，第 5~6 章会彻底讲透。
- **`.expect("...")`**：`read_line` 返回 `Result`，失败了直接 panic（错误处理第 15 章细化）。

### 4.2.2 `trim().parse()`：字符串 → 数字

用户输入会带一个换行符 `\n`，需要 `trim()` 去掉；再 `parse()` 转成数字：

```rust
use std::io;

let mut guess = String::new();
io::stdin().read_line(&mut guess).expect("读取失败");

let guess: u32 = guess
    .trim()
    .parse()
    .expect("请输入数字!");     // 输入 "abc" 时 panic

println!("你输入了 {guess}");
```

> ⚠️ `parse()` 无法自己推断转成什么类型，必须用 `let guess: u32 = ...` 标注目标类型（这正是第 2 章学过的 type annotation）。

---

## 4.3 引入随机数依赖 `rand`

Rust 标准库里没有随机数，需要第三方库。这是你**第一次使用 Cargo 依赖**。

### 4.3.1 编辑 `Cargo.toml`

```toml
[dependencies]
rand = "0.10"
```

然后在终端执行 `cargo build`，Cargo 会去 crates.io 下载 `rand` 及其依赖并编译。`Cargo.lock` 会记录精确版本。

> ⚠️ 版本号 `"0.10"` 表示"兼容 0.10.x 的最新版"。若想锁定精确版本可写 `"=0.10.5"`。本章样例 `temple/ch04/Cargo.toml` 写的是 `rand = "0.10"`，实际解析到的精确版本记录在 `temple/Cargo.lock` 里。

### 4.3.2 生成随机数

```rust
use std::io;
use rand::RngExt; // rand 0.10：提供 random_range 的 trait 已从 Rng 改名 RngExt

fn main() {
    let secret = rand::rng().random_range(1..=100);
    println!("（作弊提示：秘密数字是 {secret}）");
}
```

- `rand::rng()` 获得一个线程本地随机数生成器。rand 0.9 起用它替代 `thread_rng()`；**rand 0.10 已彻底删除 `thread_rng`**。
- `.random_range(1..=100)` 生成闭区间 [1,100] 的整数（0.9 之前写作 `.gen_range`；0.10 起 `gen`/`gen_range` 都已删除）。**注意它在 `RngExt` trait 上**，只 `use rand::Rng;` 会报 "no method named `random_range`"。

---

## 4.4 循环猜数字：完整版本

把之前学的循环 + 比较合起来：

```rust
use std::io;
use std::cmp::Ordering;
use rand::RngExt;

fn main() {
    println!("🎮 猜数字游戏 1~100");

    let secret = rand::rng().random_range(1..=100);

    loop {
        println!("请输入你的猜测:");

        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("读取失败");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,                      // 成功: 取出 num
            Err(_) => {
                println!("请输入合法数字!");
                continue;                        // 重新循环，不 panic
            }
        };

        match guess.cmp(&secret) {               // 比较（Ordering 枚举）
            Ordering::Less    => println!("太小了!"),
            Ordering::Greater => println!("太大了!"),
            Ordering::Equal   => {
                println!("🎉 猜对了! 答案是 {secret}");
                break;
            }
        }
    }
}
```

**新概念预览（本书后续章节会详解，这里先见其形）：**
| 语法 | 作用 | 详解章节 |
|------|------|---------|
| `match guess.trim().parse() { Ok.. => , Err.. => }` | 优雅处理可失败转换 | 第 8、15 章 |
| `match guess.cmp(&secret)` | 枚举匹配比较结果 | 第 8 章 |
| `.random_range(1..=100)` | trait 方法 | 第 13 章 |

---

## 🎯 本章实战 + 验收标准

**任务：升级猜数字**
1. 添加"猜第 N 次"的计数输出（提示：`let mut attempts = 0;` 每轮自增）。
2. 猜中后输出"总分"：`100 - attempts * 10`。
3. 提前输入 `"quit"` 退出游戏（提示：比较 `guess.trim() == "quit"`）。

```bash
cargo build           # 编译（自动下载 rand）
cargo run             # 运行
```

**验收标准**
1. 能解释 `read_line` 的 `&mut guess` 什么意思（提示：借用）。
2. 为什么 `parse()` 后面要写 `: u32`？
3. 输入 "abc" 时程序**不会崩溃**（用了 match 而非 expect）——能说出区别。
4. `Cargo.lock` 在本次构建中发生了什么变化？

---

## 📁 本章可运行样例索引（temple/ch04）

本章共 2 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch04 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `guessing_game.rs` | 猜数字基础版 —— read_line / trim / parse（第 4.2 节） | `cargo run -p ch04 --bin guessing_game` |
| `guessing_full.rs` | 猜数字完整版 —— 轮次计数 + 分数 + quit 早退（第 4 章实战任务） | `cargo run -p ch04 --bin guessing_full` |


## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 解法 |
|------|------|------|
| 忘了 `use rand::RngExt` | 找不到 method `random_range` | rand 0.10 起 trait 叫 `RngExt`（`Rng` 里没有该方法） |
| `parse` 无类型标注 | type annotations needed | `let n: u32 = ...` |
| 比较字符串和数字 | mismatch | 先 `parse` 再比较 |
| 输入换行符干扰 | 转数字失败 | 先 `.trim()` |
| 循环里重复声明 guess | 无碍（shadowing） | 正常，每次新建绑定 |

---

## 本章小结

- `String::new()` + `read_line(&mut guess)` 读取用户输入。
- `.trim().parse::<u32>()` 是把命令行文本转数字的标准套路。
- 首次使用 Cargo 依赖 `rand`，版本在 `Cargo.toml` 声明、精确版本在 `.lock` 里记录。
- `match` 优雅处理 失败/成功，避免了 C 语言的崩溃或 C# 的 try-catch 噪音。

**进阶阅读**
- The Rust Book 第 2 章（完整猜数字引导）
- Rust 语言圣经「猜猜看游戏」

---

## ✅ 本章自测

1. `io::stdin().read_line(&mut guess)` 里的 `&mut` 是干什么？（→ 4.2.1 / 第 6 章）
2. 若用户输入 `42\n`，`trim()` 后是什么？`parse()` 后是什么？（→ 4.2.2）
3. 用 `match` 和 `expect` 处理 parse 失败的区别是什么？（→ 4.4）
4. 为什么随机数不放在标准库而要用第三方库？（→ 4.3，开放思考）