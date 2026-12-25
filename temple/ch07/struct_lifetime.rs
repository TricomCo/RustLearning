//! 样例：结构体中的生命周期字段（第 7.4 节）
//! 运行：cargo run -p ch07 --bin struct_lifetime

struct Excerpt<'a> {
    part: &'a str, // 引用不能比结构体活得短
}

impl<'a> Excerpt<'a> {
    // 规则3：&self 方法，返回值生命周期可省略
    fn part(&self) -> &str {
        self.part
    }
    // 结构体联动的多字段引用
    fn pair(&self, other: &'a str) -> (&str, &'a str) {
        (self.part, other)
    }
}

fn main() {
    let novel = String::from("Call me Ishmael. Someday you'll die anyway.");
    let first_sentence = novel.split('.').next().expect("no sentence");
    let excerpt = Excerpt { part: first_sentence };
    assert_eq!(excerpt.part(), "Call me Ishmael");

    let second = Excerpt { part: "second" };
    let p = second.pair("B");
    assert_eq!(p.0, "second");
    assert_eq!(p.1, "B");

    // 借主必须先于被借数据销毁：Rust 编译器在编译期保证
    // （novel 声明在前，excerpt 随后销毁，栈反序无需手动管理）

    // 反例：结构体没标注则编译报错（见注释）
    // struct Bad { part: &str }  // ERROR[E0106]: missing lifetime specifier

    println!("struct_lifetime 样例运行通过");
}