// 第33章 样例1：并行归约与分治 fold（算力管够，正确性为王）
use rayon::prelude::*;

fn main() {
    // 1. 传统顺序 fold
    let data: Vec<u64> = (1..=1_000_000u64).collect();
    let sum_serial: u64 = data.iter().sum();
    println!("顺序求和 = {sum_serial}");

    // 2. 并行 reduce：结合律运算（和、积、最大值都能用）
    let sum_par: u64 = data.par_iter().sum();
    let max_par: u64 = data.par_iter().cloned().max().unwrap();
    println!("并行求和 = {sum_par}, 并行最大值 = {max_par}");
    assert_eq!(sum_serial, sum_par, "归约结果必须与顺序一致");
    assert_eq!(max_par, 1_000_000);
    assert_eq!(sum_serial, (1 + 1_000_000) * 1_000_000 / 2);

    // 3. 并行分治 fold：第一阶段并行累计，第二阶段串行合并
    //    示范场景：统计满足条件的元素个数（fold 很适合）
    let cnt = data
        .par_iter()
        .fold(
            || 0usize,
            |acc, &x| {
                if x % 3 == 0 { acc + 1 } else { acc }
            },
        )
        .sum::<usize>();
    println!("能被3整除的个数 = {cnt}");
    assert_eq!(cnt, 1_000_000 / 3); // 333333

    // 4. 分组归约：fold 可以返回任意中间类型
    let (even_sum, odd_sum): (u64, u64) = data
        .par_iter()
        .fold(
            || (0u64, 0u64),
            |(e, o), &x| if x % 2 == 0 { (e + x, o) } else { (e, o + x) },
        )
        .reduce(
            || (0u64, 0u64),
            |a, b| (a.0 + b.0, a.1 + b.1),
        );
    println!("偶数总和={even_sum}, 奇数总和={odd_sum}");
    assert_eq!(even_sum + odd_sum, sum_serial);

    // 冗余校验：用两种并行方式交叉验证
    let sum_via_for = data.par_iter().map(|&x| x).sum::<u64>();
    assert_eq!(sum_via_for, sum_par);

    println!("✅ parallel_fold_reduce 全部断言通过");
}