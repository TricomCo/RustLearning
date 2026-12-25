//! 样例：整数溢出 —— 编译期拦截 vs 运行期 debug panic / release 回绕（第 2.2.3 节）
//! 运行：cargo run -p ch02 --bin overflow
//! 注意：`let x: u8 = 255; x + 1` 在编译期就被 deny(arithmetic_overflow) 拦下，
//! 根本编不过；只有"运行期才知道的值"才会走到 debug panic / release 回绕。
//! 本样例因此用标准库显式 API（永不 panic）演示四种策略，
//! 同时在末尾用跨函数调用演示真正的运行期溢出。

fn main() {
    let x: u8 = 255;

    // 策略1: wrapping —— 二进制补码回绕（= release 默认行为）
    assert_eq!(x.wrapping_add(1), 0);

    // 策略2: saturating —— 饱和到上限/下限，不溢出
    assert_eq!(x.saturating_add(1), u8::MAX);
    assert_eq!(0u8.saturating_sub(1), 0);

    // 策略3: overflowing —— 返回 (值, 是否溢出)
    let (val, flag) = x.overflowing_add(1);
    assert_eq!(val, 0);
    assert!(flag);

    // 有符号表情理同理
    assert_eq!(i8::MIN.wrapping_sub(1), i8::MAX);
    assert_eq!(i8::MAX.saturating_add(1), i8::MAX);

    // checked —— 返回 Option，优雅处理（None 时不 panic，交给调用方决定）
    assert_eq!(x.checked_add(1), None);
    let safe = x.checked_add(1).unwrap_or(0);
    assert_eq!(safe, 0);

    // 会 panic 的写法在编译期就被拦了，连注释掉都不必：
    //   let crash: u8 = x + 1;  // ❌ deny(arithmetic_overflow)：编译错误，与 debug/release 无关

    // 真正的"运行期溢出"：值由函数入参传进来，编译器算不出来
    fn bump(v: u8) -> u8 {
        v + 1
    }
    let ok = if cfg!(debug_assertions) {
        // debug 下越界加法会 panic：捕获它，证明"是 panic 而不是回绕"
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {})); // 静音，避免测试输出被 panic 长文污染
        let panicked = std::panic::catch_unwind(|| bump(255)).is_err();
        std::panic::set_hook(prev);
        panicked
    } else {
        // release 下同一个调用回绕成 0
        bump(255) == 0
    };
    assert!(
        ok,
        "预期 debug 下 panic、release 下回绕为 0（当前 debug_assertions = {}）",
        cfg!(debug_assertions)
    );

    println!("overflow 样例运行通过（溢出策略见 2.2.3 节三层表格）");
}