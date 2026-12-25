//! 样例：trait —— 定义、实现与默认方法（第 13.1 节）
//! 运行：cargo run -p ch13 --bin trait_basics

trait Speak {
    // 必须实现的方法
    fn speak(&self) -> String;
    // 带默认实现的方法
    fn get_language(&self) -> &'static str {
        "English"
    }
}

struct Dog { name: String }
struct Cat { name: String }

impl Speak for Dog {
    fn speak(&self) -> String {
        format!("{}: 汪汪", self.name)
    }
    fn get_language(&self) -> &'static str {
        "Chinese"
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{}: 喵喵", self.name)
    }
}

fn main() {
    let d = Dog { name: String::from("旺财") };
    let c = Cat { name: String::from("咪咪") };

    assert_eq!(d.speak(), "旺财: 汪汪");
    assert_eq!(d.get_language(), "Chinese"); // 覆盖了默认
    assert_eq!(c.speak(), "咪咪: 喵喵");
    assert_eq!(c.get_language(), "English"); // 用了默认实现

    // trait 方法也需要作用域内才可用；这里已定义所以直接可用

    println!("trait_basics 样例运行通过");
}