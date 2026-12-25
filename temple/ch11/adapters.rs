//! 样例：迭代器适配器 —— map/filter/fold/collect（第 11.2 节）
//! 运行：cargo run -p ch11 --bin adapters
//! 说明：演示 fold 手动累积语义，故豁免 unnecessary_fold 建议。

#![allow(clippy::unnecessary_fold)]

use std::collections::HashMap;

fn main() {
    // map：逐个变换
    let doubled: Vec<i32> = [1, 2, 3, 4].iter().map(|x| x * 2).collect();
    assert_eq!(doubled, vec![2, 4, 6, 8]);

    // filter：条件筛选
    let evens: Vec<i32> = [1, 2, 3, 4, 5, 6]
        .iter()
        .filter(|&&x| x % 2 == 0)
        .copied() // filter 得到 &i32，copied 解引用为 i32
        .collect();
    assert_eq!(evens, vec![2, 4, 6]);

    // fold：累积
    let sum = [1_i32, 2, 3, 4].iter().fold(0, |acc, x| acc + x);
    assert_eq!(sum, 10);

    // sum/max/min/count
    let v = [1, 2, 3, 4];
    let total: i32 = v.iter().sum();
    assert_eq!(total, 10);
    assert_eq!(v.iter().max(), Some(&4));
    assert_eq!(v.iter().min(), Some(&1));
    assert_eq!(v.iter().count(), 4);

    // collect 到 HashMap
    let pairs = [("a", 1), ("b", 2)];
    let map: HashMap<&str, i32> = pairs.iter().copied().collect();
    assert_eq!(map.get("a"), Some(&1));

    // take / skip / zip / chain / find / any / all
    let v = [1, 2, 3, 4, 5];
    assert_eq!(v.iter().take(3).copied().collect::<Vec<_>>(), vec![1, 2, 3]);
    assert_eq!(v.iter().skip(2).copied().collect::<Vec<_>>(), vec![3, 4, 5]);

    let zipped: Vec<(i32, &str)> = [1, 2].iter().zip(["一", "二"]).map(|(n, c)| (*n, c)).collect();
    assert_eq!(zipped[0].1, "一");
    assert_eq!(zipped[1].0, 2);

    let enumed: Vec<(usize, &i32)> = v.iter().enumerate().collect();
    assert_eq!(enumed[2], (2, &3));

    assert_eq!(v.iter().find(|&&x| x == 3), Some(&3));
    assert!(v.iter().any(|&x| x > 4));
    assert!(v.iter().all(|&x| x > 0));

    // for 版 vs 迭代器版
    let src = [1, 2, 3, 4, 5, 6];
    let mut for_result = Vec::new();
    for x in &src {
        if x % 2 == 0 {
            for_result.push(x * 2);
        }
    }
    let pipeline: Vec<_> = src.iter().filter(|x| *x % 2 == 0).map(|x| x * 2).collect();
    assert_eq!(for_result, pipeline);
    assert_eq!(pipeline, vec![4, 8, 12]);

    println!("adapters 样例运行通过");
}