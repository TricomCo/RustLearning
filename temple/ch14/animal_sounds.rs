//! 样例：实战 —— 动物声音模拟器（多态版，第 14 章实战任务）
//! 运行：cargo run -p ch14 --bin animal_sounds

trait Voice {
    fn speak(&self) -> String;
}

#[derive(Clone)]
struct Dog { name: String }
impl Voice for Dog {
    fn speak(&self) -> String {
        format!("{}汪汪", self.name)
    }
}
#[derive(Clone)]
struct Cat { name: String }
impl Voice for Cat {
    fn speak(&self) -> String {
        format!("{}喵喵", self.name)
    }
}
// 扩展任务 1：加一种 Bird，异构列表仍可编译
#[derive(Clone)]
struct Bird { name: String }
impl Voice for Bird {
    fn speak(&self) -> String {
        format!("{}叽叽", self.name)
    }
}

fn make_voice(kind: &str) -> Box<dyn Voice> {
    match kind {
        "dog" => Box::new(Dog { name: String::from("旺财") }),
        "cat" => Box::new(Cat { name: String::from("咪咪") }),
        _ => Box::new(Bird { name: String::from("喳喳") }),
    }
}

fn main() {
    // 异构列表
    let animals: Vec<Box<dyn Voice>> = vec![
        Box::new(Dog { name: String::from("旺财") }),
        Box::new(Cat { name: String::from("咪咪") }),
        Box::new(Bird { name: String::from("喳喳") }),
    ];
    let sounds: Vec<String> = animals.iter().map(|a| a.speak()).collect();
    assert_eq!(sounds[0], "旺财汪汪");
    assert_eq!(sounds[1], "咪咪喵喵");
    assert_eq!(sounds[2], "喳喳叽叽");

    // 工厂函数异构返回
    assert_eq!(make_voice("dog").speak(), "旺财汪汪");
    assert_eq!(make_voice("cat").speak(), "咪咪喵喵");
    assert_eq!(make_voice("bird").speak(), "喳喳叽叽");

    println!("animal_sounds 样例运行通过");
}