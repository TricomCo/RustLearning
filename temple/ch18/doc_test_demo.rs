//! 样例：文档测试 —— 例子即测试（第 18.3 节）
//! 运行：cargo run -p ch18 --bin doc_test_demo（仅演示调用）
//! 文档测试验证：cargo test -p ch18 --doc
//! 说明：真正的文档测试挂在 lib.rs 的 `subtract` / `count_words` 文档注释 `# 示例` 代码块中，
//!       `cargo test` 会编译并执行它们，保证文档示例与真实代码永远同步。

fn main() {
    let n = ch18::subtract(10, 4);
    assert_eq!(n, 6);
    println!("doc_test_demo 样例运行通过（提示：cargo test -p ch18 --doc 将自动执行文档中的代码块）");
}