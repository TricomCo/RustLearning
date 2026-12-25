// 第37章 样例1：手写前向自动微分（值+导 二元组）
/// 前向 AD 的二元组结构
#[derive(Clone, Copy, Debug)]
struct Dual {
    v: f64, // 值
    d: f64, // 导数
}

impl Dual {
    fn new(v: f64, d: f64) -> Self {
        Dual { v, d }
    }
    fn var(x: f64) -> Self {
        Dual { v: x, d: 1.0 } // 独立变量, 导=1
    }
    fn const_(x: f64) -> Self {
        Dual { v: x, d: 0.0 }
    }
    fn sin(self) -> Self {
        Dual {
            v: self.v.sin(),
            d: self.v.cos() * self.d,
        }
    }
    fn exp(self) -> Self {
        Dual {
            v: self.v.exp(),
            d: self.v.exp() * self.d,
        }
    }
    fn ln(self) -> Self {
        Dual {
            v: self.v.ln(),
            d: self.d / self.v,
        }
    }
    fn powi(self, n: i32) -> Self {
        let p = self.v.powi(n);
        Dual {
            v: p,
            d: (n as f64) * self.v.powi(n - 1) * self.d,
        }
    }
    fn mul(self, rhs: Dual) -> Self {
        Dual {
            v: self.v * rhs.v,
            d: self.v * rhs.d + self.d * rhs.v, // 乘积法则
        }
    }
    fn add(self, rhs: Dual) -> Self {
        Dual {
            v: self.v + rhs.v,
            d: self.d + rhs.d,
        }
    }
}

/// 目标函数 f(x) = x^3 + sin(x) * exp(x) + ln(x+2)
fn f_dut(x: Dual) -> Dual {
    let term1 = x.powi(3);
    let term2 = x.sin();
    let term3 = x.exp();
    x.add(Dual::const_(2.0)).ln().add(term2.mul(term3)).add(term1)
}

/// 中心差分验证（O(h^2) 精度）
fn central_diff(f: &dyn Fn(f64) -> f64, x: f64, h: f64) -> f64 {
    (f(x + h) - f(x - h)) / (2.0 * h)
}

fn main() {
    // 原始标量函数（与 Dual 版共用公式）
    let f_scalar = |x: f64| {
        let term1 = x.powi(3);
        let term2 = x.sin() * x.exp();
        let term3 = (x + 2.0).ln();
        term1 + term2 + term3
    };

    // AD 求值
    let x0 = 3.0;
    let f_ad = f_dut(Dual::var(x0));
    println!("AD: f(3) = {:.10}, f'(3) = {:.10}", f_ad.v, f_ad.d);

    // 解析导数: 3x^2 + cos(x)e^x + sin(x)e^x + 1/(x+2)
    let df_ana = 3.0 * x0 * x0
        + x0.cos() * x0.exp()
        + x0.sin() * x0.exp()
        + 1.0 / (x0 + 2.0);
    println!("解析: f'(3) = {df_ana:.10}");

    // 中心差分
    let df_num = central_diff(&f_scalar, x0, 1e-6);
    println!("差分: f'(3) = {df_num:.10}");

    // 三者互验
    assert!((f_ad.d - df_ana).abs() < 1e-10);
    assert!((df_num - df_ana).abs() < 1e-5);

    // 附：用 AD 计算每个点的导数，验证标量函数积分意义上的正确性
    // f'(0) 解析 = 0 + 1*1 + 0.5 = 1.5
    let f0 = f_dut(Dual::var(0.0));
    assert!((f0.d - 1.5).abs() < 1e-10);

    // `new` 构造器与 var/const 等价（演示三种种子设置）
    let via_new = Dual::new(3.0, 1.0);
    let via_var = Dual::var(3.0);
    assert!((via_new.v - via_var.v).abs() < 1e-12 && (via_new.d - via_var.d).abs() < 1e-12);

    println!("✅ dual_forward_ad 全部断言通过");
}