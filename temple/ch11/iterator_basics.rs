//! 样例：Iterator 迭代器 —— 惰性求值与三种获取方式（第 11.1 节）
//! 运行：cargo run -p ch11 --bin iterator_basics
//! 说明：教学上需要以 Vec 演示 iter 语义，故豁免 useless_vec 建议。

#![allow(clippy::useless_vec)]

fn main() {
    // 惰性：构建迭代器不产生计算，next() 才逐个取
    let v = vec![1, 2, 3];
    let mut iter = v.iter();
    assert_eq!(iter.next(), Some(&1));
    assert_eq!(iter.next(), Some(&2));
    assert_eq!(iter.next(), Some(&3));
    assert_eq!(iter.next(), None); // 耗尽

    // iter(): 只借用不可变
    let total: i32 = v.iter().sum();
    assert_eq!(total, 6);
    assert_eq!(v.len(), 3); // 容器仍可用

    // iter_mut(): 可变借用
    let mut w = vec![1, 2, 3];
    for x in w.iter_mut() {
        *x *= 10;
    }
    assert_eq!(w, vec![10, 20, 30]);

    // into_iter(): 消费容器
    let s = String::from("ab");
    let collected: Vec<char> = s.chars().collect();
    assert_eq!(collected, vec!['a', 'b']);

    // 实现自己的迭代器：从 1 数到 n
    struct CountUp {
        cur: i32,
        end: i32,
    }
    impl Iterator for CountUp {
        type Item = i32;
        fn next(&mut self) -> Option<i32> {
            if self.cur < self.end {
                let r = self.cur;
                self.cur += 1;
                Some(r)
            } else {
                None
            }
        }
    }
    let c = CountUp { cur: 1, end: 4 };
    assert_eq!(c.collect::<Vec<_>>(), vec![1, 2, 3]);

    println!("iterator_basics 样例运行通过");
}