// 第37章 样例2：多元梯度 与 Jacobian 的自动微分
use nalgebra::{DMatrix, DVector};
use std::collections::HashMap;

/// 用 DVector 包裹的 Dual 数，演示多元前向 AD
/// x = (x0, x1, ..., xn-1) 每个分量一个种子 {位置: 导数值}
#[derive(Clone, Debug)]
struct MDual {
    v: f64,
    seed: HashMap<usize, f64>, // 只放非零项（稀疏种子）
}

impl MDual {
    fn var(i: usize, x: f64) -> Self {
        let mut m = HashMap::new();
        m.insert(i, 1.0);
        MDual { v: x, seed: m }
    }
    fn const_(x: f64) -> Self {
        MDual { v: x, seed: HashMap::new() }
    }
    fn add(self, rhs: MDual) -> Self {
        let mut seed = self.seed;
        for (k, v) in rhs.seed {
            *seed.entry(k).or_insert(0.0) += v;
        }
        MDual { v: self.v + rhs.v, seed }
    }
    fn mul(self, rhs: MDual) -> Self {
        let mut seed = HashMap::new();
        for (k, v) in self.seed {
            *seed.entry(k).or_insert(0.0) += v * rhs.v;
        }
        for (k, v) in rhs.seed {
            *seed.entry(k).or_insert(0.0) += self.v * v;
        }
        MDual { v: self.v * rhs.v, seed }
    }
    fn gradient(&self) -> Vec<f64> {
        let max = self.seed.keys().map(|&k| k).max().unwrap_or(0) + 1;
        (0..max).map(|k| *self.seed.get(&k).unwrap_or(&0.0)).collect()
    }
}

fn main() {
    // ---- 1. 多元标量函数 f = x0^2 + 3*x0*x1 + x1^2 ----
    // 解析梯度: d/dx0 = 2x0 + 3x1, d/dx1 = 3x0 + 2x1
    let x0 = MDual::var(0, 1.0);
    let x1 = MDual::var(1, 2.0);
    let a = x0.clone().mul(x0.clone());
    let b = x0.clone().mul(x1.clone()).mul(MDual::const_(3.0));
    let c = x1.clone().mul(x1.clone());
    let f = a.add(b).add(c);
    println!("f(1,2) = {}", f.v);
    assert!((f.v - (1.0 + 6.0 + 4.0)).abs() < 1e-12);

    let g = f.gradient();
    println!("梯度 = {g:?}");
    assert!((g[0] - (2.0 * 1.0 + 3.0 * 2.0)).abs() < 1e-12); // 8
    assert!((g[1] - (3.0 * 1.0 + 2.0 * 2.0)).abs() < 1e-12); // 7

    // ---- 2. 2x2 方程组的 Jacobian：每列分别 seed ----
    // F(x) = [sin(x0)+x1 ; x0*x1+cos(x1)]
    // 解析 J = [[cos(x0), 1], [x1, x0 - sin(x1)]]
    let fx = |d0: MDual, d1: MDual| -> (MDual, MDual) {
        let f0 = d0.clone().sinax().add(d1.clone());
        let f1 = d0.mul(d1.clone()).add(d1.cosax());
        (f0, f1)
    };
    let at0 = 0.5;
    let at1 = 1.5;
    let (f0_v, f1_v) = fx(MDual::var(0, at0), MDual::var(1, at1));
    let j0 = f0_v.gradient(); // 对 x0、x1 的偏导
    let j1 = f1_v.gradient();

    println!("J 第一行 = {j0:?}");
    println!("J 第二行 = {j1:?}");

    // 解析核对
    let cos0 = at0.cos();
    let sin1 = at1.sin();
    assert!((j0[0] - cos0).abs() < 1e-12);
    assert!((j0[1] - 1.0).abs() < 1e-12);
    assert!((j1[0] - at1).abs() < 1e-12);
    assert!((j1[1] - (at0 - sin1)).abs() < 1e-12);

    // 拼成 DMatrix 展示
    let jm = DMatrix::from_row_slice(2, 2, &[j0[0], j0[1], j1[0], j1[1]]);
    println!("Jacobian = {jm}");

    // ---- 3. 向量函数 Jacobian 使用场景：牛顿法 ----
    // 只需换掉手写 Jacobian 即可，这里演示残差函数本身可求导
    let f_vec = |x: &DVector<f64>| -> DVector<f64> {
        DVector::from_vec(vec![
            x[0] * x[0] + x[1] - 3.0,
            x[0] - x[1] * x[1] + 2.0,
        ])
    };
    let p = DVector::from_vec(vec![1.0, 1.0]);
    let r = f_vec(&p);
    println!("F(1,1) = {r}");
    assert_eq!(r[0], -1.0);
    assert_eq!(r[1], 2.0);

    println!("✅ ad_gradient_jacobian 全部断言通过");
}

// 挂在 MDual 上的 sin 便捷方法
impl MDual {
    fn sinax(self) -> Self {
        MDual {
            v: self.v.sin(),
            seed: self
                .seed
                .into_iter()
                .map(|(k, d)| (k, self.v.cos() * d))
                .collect(),
        }
    }
    fn cosax(self) -> Self {
        MDual {
            v: self.v.cos(),
            seed: self
                .seed
                .into_iter()
                .map(|(k, d)| (k, -self.v.sin() * d))
                .collect(),
        }
    }
}