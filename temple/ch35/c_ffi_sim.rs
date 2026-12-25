// 第35章 样例2：C ABI 编程（ffi 机制模拟）
// 在真正的论文集成中，链接的动态库是 C/C++（LAPACK/BLAS/OpenMP...），
// 这里演示 FFI 三个必备知识点：
//  1) #[no_mangle] extern "C" fn 导出（等价 C 的 dllexport/dylib exports）
//  2) extern "C" { fn ... } 声明导入
//  3) #[repr(C)] 与 C 结构体内存布局一致
// 全部在本进程内自测，确保可编译、可复制改造成真实 FFI 链接。

/// 等价 C 的 `struct { double x; double y; };`
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CPoint {
    pub x: f64,
    pub y: f64,
}

/// 模拟从 C 侧导出的函数（真实场景来自外部 .so/.dll）
#[unsafe(no_mangle)]
pub extern "C" fn c_norm(p: CPoint) -> f64 {
    (p.x * p.x + p.y * p.y).sqrt()
}

/// 模拟从 C 侧导出的函数（真实场景来自外部 .so/.dll）
#[unsafe(no_mangle)]
pub extern "C" fn c_scale(p: CPoint, k: f64) -> CPoint {
    CPoint {
        x: p.x * k,
        y: p.y * k,
    }
}

fn main() {
    // 1. 通过 extern 声明调用"C 侧"函数（真实场景换成动态库符号）
    let p = CPoint { x: 3.0, y: 4.0 };
    let norm: f64 = c_norm(p);
    println!("C 风格范数 norm({p:?}) = {norm}");
    assert!((norm - 5.0).abs() < 1e-12);

    // 2. 结构体按值传参/返回（C ABI 支持，值语义）
    let scaled = c_scale(p, 2.0);
    println!("C 风格缩放 = {scaled:?}");
    assert_eq!(scaled, CPoint { x: 6.0, y: 8.0 });

    // 3. repr(C) 布局验证：两个 f64 各 8 字节，共 16 字节
    assert_eq!(std::mem::size_of::<CPoint>(), 16);

    // 4. 与 C 字节级互操作：按内存字节写出/读回（等价 C 端 memcpy）
    let mut buffer = [0u8; 16];
    buffer[..8].copy_from_slice(&p.x.to_ne_bytes());
    buffer[8..].copy_from_slice(&p.y.to_ne_bytes());
    let rebuilt: CPoint = unsafe { std::ptr::read(buffer.as_ptr().cast::<CPoint>()) };
    assert_eq!(rebuilt, p);

    // 5. 更多 C 常用函数形态：指针参数（C 里最常见）
    let mut p2 = CPoint { x: 1.0, y: 2.0 };
    unsafe {
        c_normalize_inplace(&mut p2);
    }
    println!("in-place 归一化 = {p2:?}");
    assert!((p2.x * p2.x + p2.y * p2.y - 1.0).abs() < 1e-12);

    println!("✅ c_ffi_sim 全部断言通过");
}

/// 指针式 in-place 修改（等价 C 的 `void normalize(struct CPoint *p)`）
///
/// # Safety
///
/// - `p` 必须要么是空指针，要么指向一个**可写、已初始化、对齐良好**的 `CPoint`；
/// - 调用期间该 `CPoint` 不能有别的别名在用（`&`/`&mut` 同时存在就是 UB）；
/// - 函数内部对空指针直接返回，但**不做**其它有效性校验。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn c_normalize_inplace(p: *mut CPoint) {
    // 裸指针解引用：显式 unsafe 块（Rust 2024 中 `unsafe extern fn` 函数体
    // 不再隐式 unsafe，需逐处标注）
    unsafe {
        if p.is_null() {
            return;
        }
        let norm = (*p).x.hypot((*p).y);
        (*p).x /= norm;
        (*p).y /= norm;
    }
}