//! 集成测试：黑盒访问 ch18 公开 API（第 18.2.2 节）
//! 运行：cargo test -p ch18 --test integration
//! 说明：集成测试编译成独立 crate，私有函数不可见，只能走 pub 接口。

use ch18::count_words;
use ch18::subtract;

#[test]
fn integration_subtract() {
    assert_eq!(subtract(3, 4), -1);
}

#[test]
fn integration_count() {
    let f = count_words("a a b");
    assert_eq!(f.get("a"), Some(&2));
    assert_eq!(f.get("missing"), None);
}