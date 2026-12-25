//! 样例：测试私有函数 —— use super::* 白盒测试（第 18.4 节）
//! 运行：cargo run -p ch18 --bin test_private
//! 单测：cargo test -p ch18 --bin test_private
//! 说明：集成测试只能访问 pub API；单元测试与被测代码同文件，可直接测私有函数。

fn double_secret(x: i32) -> i32 {
    x.wrapping_mul(2) // 演示私有实现细节
}

fn main() {
    assert_eq!(double_secret(3), 6);
    println!("test_private 样例运行通过（私有函数 double_secret 的测试见下方测试模块）");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_test_private() {
        assert_eq!(double_secret(3), 6);
    }

    #[test]
    fn private_handles_negative() {
        assert_eq!(double_secret(-2), -4);
    }
}