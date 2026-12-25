//! 样例：通用数组切片 &[T]（第 9.4 节）
//! 运行：cargo run -p ch09 --bin slice_demo

fn sum(s: &[i32]) -> i32 {
    s.iter().sum()
}

fn main() {
    let arr = [1, 2, 3, 4, 5];
    let slice: &[i32] = &arr[1..3]; // [2, 3]
    assert_eq!(slice, &[2, 3]);

    // 切片是借用视图，不拥有数据
    assert_eq!(arr[0], 1); // 原数组仍可用

    // 传 &Vec 自动转 &[i32]
    let v = vec![10, 20, 30];
    assert_eq!(sum(&v), 60);
    // 数组全切片
    assert_eq!(sum(&arr[..]), 15);
    // 部分切片
    assert_eq!(sum(&arr[1..=3]), 9);

    // 切片自带长度：越界被拦截
    assert_eq!(slice.len(), 2);
    // println!("{{:?}}", &arr[3..10]); // ❌ panic: range end index out of range

    // String 切片也是 &str
    let s = String::from("abcdef");
    let sub: &str = &s[1..4]; // "bcd"
    assert_eq!(sub, "bcd");

    println!("slice_demo 样例运行通过");
}