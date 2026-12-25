# 第 16 章 · 文件系统与 IO

> **本章目标**：掌握 std::fs 的常见文件操作、读写文本、字节流处理、以及命令行参数与环境变量。这会是你第一个完整"工具类"程序的起点。
> 学完你将能：读写文件、遍历目录、处理二进制字节、解析命令行参数。

---

> 📌 **阅读约定**：本章几乎所有片段都用到 `?`，它们默认写在 `fn main() -> std::io::Result<()> { ... }` 或任何返回 `io::Result` 的函数里。直接贴在普通 `fn main()` 里会报 ``the `?` operator can only be used...``。

## 16.1 读文件

### 16.1.1 一次性读成字符串（最简单）

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    let contents = fs::read_to_string("hello.txt")?;
    println!("{contents}");
    Ok(())
}
```

### 16.1.2 一次性读成字节

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    let data = fs::read("image.png")?;   // Vec<u8>；文件不存在则返回 Err 而非 panic
    println!("读到 {} 字节", data.len());
    Ok(())
}
```

### 16.1.3 流式/逐行读（大文件）

```rust
use std::io::{BufRead, BufReader, Write};
use std::fs::File;

let file = File::open("big.txt")?;
let reader = BufReader::new(file);
for line in reader.lines() {
    let line = line?;                     // lines() 返回 io::Result<String>
    println!("{line}");
}
```

| API | 适用 |
|-----|------|
| `fs::read_to_string` | 小文本文件，一次读完 |
| `fs::read` | 小二进制，一次读完 |
| `BufReader + lines` | 大文本，逐行处理省内存 |
| `BufReader + read` | 大二进制，分批读 |

---

## 16.2 写文件

```rust
use std::fs::{self, File};
use std::io::Write;

fn main() -> std::io::Result<()> {   // 用了 ? 就必须返回 Result
// 方式1：一次性写入（覆盖）
fs::write("out.txt", b"hello\n")?;

// 方式2：追加
let mut f = fs::OpenOptions::new()
    .append(true)          // 追加
    .create(true)          // 不存在则创建
    .open("log.txt")?;
f.write_all(b"new line\n")?;

// 方式3：BufWriter 批量写
use std::io::BufWriter;
let file = File::create("result.txt")?;
let mut w = BufWriter::new(file);
writeln!(w, "第 {} 行", 1)?;
w.flush()?;    // 显式 flush（持久化）
Ok(())
}
```

> ⚠️ `fs::write` 默认**截断覆盖**；要追加用 OpenOptions。

---

## 16.3 目录操作

```rust
use std::fs;

fn main() -> std::io::Result<()> {
// 创建目录
fs::create_dir("data")?;                     // 单层
fs::create_dir_all("data/sub/deep")?;        // 多层（推荐）

// 删除
fs::remove_file("temp.txt")?;
fs::remove_dir("data/sub")?;                 // 只能删空目录
fs::remove_dir_all("data")?;                 // 递归删除（小心!）

// 列出目录
for entry in fs::read_dir(".")? {
    let entry = entry?;
    let path = entry.path();
    println!("{}", path.display());
}

// 判断（path 得先有：可来自 read_dir 的 entry.path()，也可自己造）
let path = std::path::Path::new("data/sub");
println!("{} {} {}", path.is_file(), path.is_dir(), path.exists());
Ok(())
}
```

---

## 16.4 路径与元信息

```rust
use std::fs;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let p = Path::new("a/b/c.rs");
    println!("{}", p.file_name().unwrap().to_str().unwrap());   // c.rs
    println!("{}", p.parent().unwrap().display());              // a/b
    println!("{}", p.extension().unwrap().to_str().unwrap());   // rs

    // 拼接（join 是 PathBuf 的方法，Path 会给你一个新的 PathBuf）
    let joined = Path::new("data").join("user.json");
    println!("{}", joined.display());

    // 元数据：文件不存在会返回 Err，所以 ? 要配 io::Result
    match fs::metadata("hello.txt") {
        Ok(md) => println!("大小: {} 字节，是文件: {}", md.len(), md.is_file()),
        Err(e) => println!("hello.txt 读不到（首次跑很正常）: {e}"),
    }
    Ok(())
}
```

> ⚠️ `Path::display()` 用于打印；`OsStr` 是"系统原生字符串"——Windows 底层 API 走 UTF-16、Rust 内部用 WTF-8 承载，所以含非 UTF-8 字符的路径 `to_str()` 会返回 `None`。跨平台代码优先用 `Path`/`PathBuf` 而非 `String`。

---

## 16.5 命令行参数与标准输入输出

### 16.5.1 命令行参数

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("程序名: {}", args[0]);
    for (i, a) in args.iter().enumerate().skip(1) {
        println!("arg{i}: {a}");
    }
}
```

### 16.5.2 更专业的 clap（命令行参数解析库）

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

```rust
use clap::Parser;

#[derive(Parser)]
#[command(version, about = "我的工具", long_about = None)]
struct Args {
    /// 要处理的文件路径
    #[arg(short, long)]
    path: String,

    /// 是否启用 verbose
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let args = Args::parse();
    println!("path={}  verbose={}", args.path, args.verbose);
}
```

### 16.5.3 stdin/stdout

```rust
use std::io::{self, BufRead, BufReader, Write};

let mut input = String::new();
io::stdin().read_line(&mut input)?;          // 读取一行
let value: i32 = input.trim().parse()
    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;   // 解析（第 4 章猜数字见过）
    // ⚠️ 不能直接写 input.trim().parse()? —— ParseIntError 不会自动转成 io::Error

// 从 stdin 迭代行（管道输入）
let stdin = io::stdin();
for line in stdin.lock().lines() {
    let line = line?;
    println!("收到: {line}");
}

let mut lock = io::stdout().lock();
lock.write_all(b"Hello\n")?;
```

---

## 🎯 本章实战 + 验收标准

**任务：文件词频统计命令行工具**

```rust
use std::env;
use std::fs;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("用法: {} <文件名>", args[0]);
        std::process::exit(1);
    }
    let content = fs::read_to_string(&args[1])?;
    let mut freq = std::collections::HashMap::new();
    for w in content.split_whitespace() {
        *freq.entry(w).or_insert(0u32) += 1;
    }
    let mut items: Vec<_> = freq.into_iter().collect();
    items.sort_by(|a, b| b.1.cmp(&a.1));
    for (w, c) in items.iter().take(10) {
        println!("{w}: {c}");
    }
    Ok(())
}
```

**扩展任务**
1. 增加 `--top N` 参数定制输出条数（用 clap）。
2. 支持从 stdin 读入 `cat file | cargo run`。
3. 写到文件而不是打印。

**验收标准**
1. 熟练 `read_to_string` / `fs::write` / `OpenOptions` / `read_dir`。
2. 理解 Path 与 OsStr 的差异。
3. 掌握 `BufReader`/`BufWriter` 用途。
4. 会用 clap 处理复杂命令行。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 忘记 flush | 数据没落盘 | BufWriter 手动 flush 或 drop |
| 追加 vs 覆盖 | 内容被清空 | `OpenOptions::new().append(true).create(true)` |
| Windows 路径 | 反斜杠转义 | 用 Path 拼接而非字符串 |
| 逐行读时对每行的 `Result` 用 unwrap | 遇到非法 UTF-8 行就 panic | `for line in reader.lines() { let line = line?; }` 用 `?` 传播 |
| 删除非空目录 | 报错 | remove_dir_all（谨慎使用） |

---

## 本章小结

- 文件：read_to_string / fs::read / BufReader 逐行；write / OpenOptions / BufWriter。
- 目录：create_dir_all / read_dir / remove_dir_all。
- 路径：Path 的 file_name/parent/extension/join，display() 用于打印。
- 命令行：env::args + clap；stdin/stdout 用 locks 批量处理。

**进阶阅读**
- std::fs 标准库文档
- clap 官方示例

---

## 📁 本章可运行样例索引（temple/ch16）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch16 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `read_file.rs` | 读文件 —— read_to_string / read / BufReader 逐行（第 16.1 节） | `cargo run -p ch16 --bin read_file` |
| `write_file.rs` | 写文件 —— fs::write / OpenOptions 追加 / BufWriter（第 16.2 节） | `cargo run -p ch16 --bin write_file` |
| `dir_ops.rs` | 目录操作 —— create_dir_all / read_dir / remove_dir_all（第 16.3 节） | `cargo run -p ch16 --bin dir_ops` |
| `path_meta.rs` | 路径与元信息 —— Path / metadata（第 16.4 节） | `cargo run -p ch16 --bin path_meta` |
| `file_wordcount.rs` | 实战 —— 文件词频统计命令行工具（第 16 章实战任务） | `cargo run -p ch16 --bin file_wordcount` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`walk()`
- 结构体：—
- 枚举：—
- trait：—


## ✅ 本章自测

1. `fs::write` 是覆盖还是追加？（→16.2）
2. BufWriter 为什么需要 flush？（→16.2 提示：缓冲区）
3. `Path::display()` 与 `to_str()` 区别？（→16.4）
4. clap 的 `#[derive(Parser)]` 里 `#[arg(short, long)]` 干什么？（→16.5.2）