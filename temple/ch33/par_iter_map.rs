// 第33章 样例3：par_iter / par_iter_mut / into_par_iter 三剑客
use rayon::prelude::*;

fn main() {
    // ---- par_iter：只读并行处理 ----
    let xs: Vec<i64> = (-100..=100).collect();
    // 并行映射过滤：统计平方 > 2500 且为偶数的数量
    let cnt: usize = xs
        .par_iter()
        .filter(|&&x| x * x > 2500 && x % 2 == 0)
        .count();
    // 人工核对：|x|>50 且偶数，区间[-100,100] 内有 -52..-100 偶数25个，52..100 偶数25个
    println!("满足条件个数 = {cnt}");
    assert_eq!(cnt, 50);

    // 并行 map 转字符串再长度统计
    let lens: usize = (0..1000u32)
        .into_par_iter()
        .map(|x| format!("{x}").len())
        .sum();
    println!("0..1000 的十进制串总长度 = {lens}");
    // 0..1000 实际为 0..=999（不含 1000）：
    // "0" 1 位(1 个) + 1..9 各 1 位(9 个) + 10..99 各 2 位(90 个) + 100..999 各 3 位(900 个)
    assert_eq!(lens, 1 + 1 * 9 + 2 * 90 + 3 * 900);

    // ---- par_iter_mut：原地并行更新 ----
    let mut vecs = vec![1i64, 2, 3, 4, 5];
    vecs.par_iter_mut().for_each(|x| *x *= 10);
    println!("原地 x10 = {vecs:?}");
    assert_eq!(vecs, vec![10, 20, 30, 40, 50]);

    // ---- 并行排序 + 嵌套并行结构 ----
    let mut randomish = vec![3i64, 1, 4, 1, 5, 9, 2, 6, 5];
    randomish.par_sort_unstable();
    println!("par_sort_unstable = {randomish:?}");
    assert_eq!(randomish, vec![1, 1, 2, 3, 4, 5, 5, 6, 9]);

    // ch_div 归约：并行求最大差值（无并行写法对比）
    let speeds = vec![10.0, 5.0, 22.0, 8.0, 19.0];
    let max_speed = speeds.par_iter().cloned().fold(
        || f64::MIN,
        |acc, s| acc.max(s),
    );
    let max = max_speed.reduce(|| f64::MIN, f64::max);
    println!("最大速度 = {max}");
    assert_eq!(max, 22.0);

    println!("✅ par_iter_map 全部断言通过");
}