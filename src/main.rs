use rug::{Complete, Integer};
use std::time::Instant;

/// 定义2x2矩阵类型，使用rug::Integer作为元素
#[derive(Clone)]
struct Matrix2x2 {
    a: Integer,
    b: Integer,
    c: Integer,
    d: Integer,
}

impl Matrix2x2 {
    /// 单位矩阵
    fn identity() -> Self {
        Self {
            a: Integer::from(1),
            b: Integer::from(0),
            c: Integer::from(0),
            d: Integer::from(1),
        }
    }

    /// 斐波那契基础矩阵
    fn fib_base() -> Self {
        Self {
            a: Integer::from(1),
            b: Integer::from(1),
            c: Integer::from(1),
            d: Integer::from(0),
        }
    }

    /// 矩阵乘法
    fn multiply(&self, other: &Matrix2x2) -> Matrix2x2 {
        Matrix2x2 {
            a: (&self.a * &other.a).complete() + (&self.b * &other.c),
            b: (&self.a * &other.b).complete() + (&self.b * &other.d),
            c: (&self.c * &other.a).complete() + (&self.d * &other.c),
            d: (&self.c * &other.b).complete() + (&self.d * &other.d),
        }
    }

    /// 矩阵快速幂
    fn power(&self, n: u64) -> Matrix2x2 {
        let mut result = Matrix2x2::identity();
        let mut base = self.clone();
        let mut exponent = n;

        while exponent > 0 {
            if exponent & 1 == 1 {
                result = result.multiply(&base);
            }
            base = base.multiply(&base);
            exponent /= 2;
        }

        result
    }
}

fn fibonacci(n: u64) -> Integer {
    if n == 0 {
        return Integer::from(0);
    } else if n == 1 {
        return Integer::from(1);
    }

    let matrix = Matrix2x2::fib_base().power(n - 1);
    matrix.a
}

fn main() {
    let n = std::env::args()
        .nth(1)
        .expect("请提供一个正整数作为参数")
        .parse::<u64>()
        .expect("参数必须是一个正整数");
    println!("正在计算斐波那契数列第{}项...", n);

    let start_time = Instant::now();
    let result = fibonacci(n);
    let elapsed = start_time.elapsed();

    println!("计算完成，耗时: {:.2}秒", elapsed.as_secs_f64());

    // 将结果转换为字符串以便获取信息
    let result_str = result.to_string();
    let length = result_str.len();

    println!("斐波那契数列第{}项的结果:", n);
    println!("位数: {}", length);

    // 获取前20位和后20位
    if length > 40 {
        let first_20 = &result_str[0..20];
        let last_20 = &result_str[length - 20..];
        println!("前20位: {}", first_20);
        println!("后20位: {}", last_20);
    } else {
        println!("完整结果: {}", result_str);
    }

    // 将结果保存到文件
    use std::fs::File;
    use std::io::Write;

    let filename = format!("fibonacci_{}.txt", n);
    let mut file = File::create(&filename).expect("无法创建文件");
    file.write_all(result_str.as_bytes()).expect("写入文件失败");

    println!("完整结果已保存到 {}", filename);
}
