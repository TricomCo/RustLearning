//! 样例：HashSet 集合 —— 基本操作与四种集合运算（第 10.3 节）
//! 运行：cargo run -p ch10 --bin hashset_ops

use std::collections::HashSet;

fn main() {
    // 基本操作
    let mut set = HashSet::new();
    set.insert("a");
    set.insert("b");
    set.insert("a"); // 重复插入无效
    assert_eq!(set.len(), 2);
    assert!(set.contains("a"));
    set.remove("a");
    assert_eq!(set.len(), 1);

    // 集合运算
    let a: HashSet<i32> = [1, 2, 3].into_iter().collect();
    let b: HashSet<i32> = [2, 3, 4].into_iter().collect();

    let union: HashSet<i32> = a.union(&b).copied().collect(); // 并集
    let inter: HashSet<i32> = a.intersection(&b).copied().collect(); // 交集
    let diff: HashSet<i32> = a.difference(&b).copied().collect(); // 差集
    let sym: HashSet<i32> = a.symmetric_difference(&b).copied().collect(); // 对称差

    assert_eq!(union.len(), 4);
    assert!(union.contains(&1) && union.contains(&4));
    assert_eq!(inter.len(), 2);
    assert!(inter.contains(&2) && inter.contains(&3));
    assert_eq!(diff.len(), 1);
    assert!(diff.contains(&1));
    assert_eq!(sym.len(), 2);
    assert!(sym.contains(&1) && sym.contains(&4));
    assert_eq!(a.len(), 3);
    assert_eq!(b.len(), 3);

    // contains 是 O(1) 哈希查找
    assert!(a.contains(&2));

    println!("hashset_ops 样例运行通过");
}