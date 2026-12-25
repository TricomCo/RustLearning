//! 样例：为什么 dyn 必须用 Box/& 包 —— 动态大小类型（第 14.2 节）
//! 运行：cargo run -p ch14 --bin dyn_box_why

use std::mem::size_of;

trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat;

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("汪汪")
    }
}
impl Speak for Cat {
    fn speak(&self) -> String {
        String::from("喵喵")
    }
}

fn main() {
    // 具体类型：Sized，可以直接放栈上
    assert_eq!(size_of::<Dog>(), 0);
    assert_eq!(size_of::<Cat>(), 0);

    // 引用/胖指针，无法直接拥有 dyn（Sized 检查）
    let d = Dog;
    let r: &dyn Speak = &d;
    assert_eq!(r.speak(), "汪汪");

    // Box 把动态大小放到堆上
    let b: Box<dyn Speak> = Box::new(Cat);
    assert_eq!(b.speak(), "喵喵");

    // &dyn Speak 是"胖指针"：数据指针 + vtable 指针（此处仅为教学，引用无法直接取 size）
    // 结构上等价于 (ptr, vtable)

    // 如果把 Box<dyn Speak> 存进 Vec 就是"异构集合"
    let zoo: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat)];
    assert_eq!(zoo[0].speak(), "汪汪");
    assert_eq!(zoo[1].speak(), "喵喵");

    println!("dyn_box_why 样例运行通过");
}