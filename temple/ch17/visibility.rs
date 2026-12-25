//! 样例：可见性层级 —— pub / pub(crate) / pub(super) / 私有（第 17.2.4 节）
//! 运行：cargo run -p ch17 --bin visibility
//! 说明：单一样例演示三种可见性组合，最终都能通过 pub 入口暴露。
//! 注意：bin crate 内 pub(crate) 与 pub 效果一致，但语法仍然正确，可用于教学。

pub(crate) fn crate_level() -> String {
    String::from("crate-level")
}

mod helpers {
    // 仅对父模块（根）及更低可见
    pub(super) fn super_visible() -> i32 {
        7
    }
    fn private_helper() -> i32 {
        super_visible() * 10
    }
    // 模块内可在内部用私有函数
    pub(in crate::helpers) fn internal() -> i32 {
        private_helper()
    }
    pub fn public_entry() -> i32 {
        internal()
    }
}

fn main() {
    // 根是 helpers 的父模块，pub(super) 可见
    assert_eq!(helpers::super_visible(), 7);
    // 通过 public_entry 触达内部链路
    assert_eq!(helpers::public_entry(), 70);
    // pub(crate)：本 crate 内任何模块可见
    assert_eq!(crate_level(), "crate-level");

    println!("visibility 样例运行通过");
}