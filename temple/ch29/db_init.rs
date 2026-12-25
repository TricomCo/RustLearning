//! 样例：数据层 —— 连接池 + 建表迁移（第 29.3 节）
//! 运行：cargo run -p ch29 --bin db_init
//! 说明：内存库验证 connect/init 幂等；换成 sqlite://inventory.db?mode=rwc 即持久化。

use ch29::db;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 内存库：进程结束即消失，适合自动化验证
    let pool = db::connect("sqlite::memory:").await?;
    db::init(&pool).await?;

    // init 幂等：重复调用安全
    db::init(&pool).await?;

    // 验证三张表存在
    let n_users = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await?;
    let n_products = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM products")
        .fetch_one(&pool)
        .await?;
    let n_sales = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM sales")
        .fetch_one(&pool)
        .await?;
    assert_eq!((n_users, n_products, n_sales), (0, 0, 0));

    println!("db_init 样例运行通过（users/products/sales 三表建表成功且幂等）");
    Ok(())
}