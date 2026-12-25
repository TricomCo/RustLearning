//! 文件分割模块：通过 #[path] 挂载的独立文件模块（第 17.2 节的 bin 适配）
//! 单个文件可以不写 main，只声明模块函数。

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn sub(a: i32, b: i32) -> i32 {
    a - b
}