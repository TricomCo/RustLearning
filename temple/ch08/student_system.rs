//! 样例：实战 —— 学生信息管理系统（结构体 + 枚举 + match，第 8 章实战）
//! 运行：cargo run -p ch08 --bin student_system

#[derive(Debug)]
struct Student {
    id: u32,
    name: String,
    grade: Grade,
}

#[derive(Debug)]
enum Grade {
    A,
    B,
    C,
}

impl Grade {
    // 扩展任务2：level 方法返回等级分
    fn level(&self) -> u8 {
        match self {
            Grade::A => 90,
            Grade::B => 80,
            Grade::C => 70,
        }
    }
}

impl Student {
    // 扩展任务1：关联函数 new
    fn new(id: u32, name: &str, grade: Grade) -> Student {
        Student {
            id,
            name: name.to_string(),
            grade,
        }
    }

    fn comment(&self) -> &'static str {
        match self.grade {
            Grade::A => "优秀!",
            Grade::B => "良好!",
            Grade::C => "加油!",
        }
    }
}

fn find_by_id(students: &[Student], id: u32) -> Option<&Student> {
    students.iter().find(|s| s.id == id)
}

fn main() {
    let students = vec![
        Student::new(1, "小明", Grade::A),
        Student::new(2, "小红", Grade::B),
        Student::new(3, "小刚", Grade::C),
    ];

    for s in &students {
        let msg = match s.grade {
            Grade::A => "优秀!",
            Grade::B => "良好!",
            Grade::C => "加油!",
        };
        assert_eq!(msg, s.comment()); // 两条路径应一致
        let lv = s.grade.level();
        assert!(lv == 90 || lv == 80 || lv == 70); // 演示级联
    }

    // 扩展任务3：Option<&Student> 处理
    match find_by_id(&students, 3) {
        Some(s) => assert_eq!(s.name, "小刚"),
        None => unreachable!(),
    }
    assert!(find_by_id(&students, 99).is_none());
    assert!(find_by_id(&students, 99).is_none()); // 查无此人正常路径

    println!("student_system 样例运行通过");
}