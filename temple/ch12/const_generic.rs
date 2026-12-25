//! 样例：const 泛型 —— 值参与类型（第 12.4 节）
//! 运行：cargo run -p ch12 --bin const_generic

// 打印任意长度数组
fn print_array<const N: usize>(arr: &[i32; N]) {
    println!("长度 {N}: {arr:?}");
}

// 对任意长度 i32 数组求和（const 泛型示例）
fn array_sum<const N: usize>(arr: &[i32; N]) -> i32 {
    arr.iter().sum()
}

// 固定长度向量封装
struct FixedArray<T, const N: usize>([T; N]);

impl<T, const N: usize> FixedArray<T, N> {
    fn len(&self) -> usize {
        N
    }
    fn data(&self) -> &[T] {
        &self.0
    }
}

fn main() {
    print_array(&[1, 2, 3]);
    print_array(&[1, 2, 3, 4, 5]); // 通吃不同长度

    // 数组长度是类型的一部分
    let a: [i32; 3] = [1, 2, 3];
    let _b: [i32; 5] = [1, 2, 3, 4, 5];
    assert_eq!(a.len(), 3);

    let f = FixedArray([1u32, 2, 3]);
    assert_eq!(f.len(), 3);
    assert_eq!(f.data(), &[1, 2, 3]);

    // 泛型返回任意长度数组每项加一
    let add1 = |arr: &[i32; 3]| -> [i32; 3] {
        [arr[0] + 1, arr[1] + 1, arr[2] + 1]
    };
    assert_eq!(add1(&[10, 20, 30]), [11, 21, 31]);

    // const 泛型函数调用
    let _r = array_sum(&[1_i32, 2, 3]);
    assert_eq!(_r, 6);

    println!("const_generic 样例运行通过");
}