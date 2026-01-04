```rust
// 定义一个简单的Rust函数，计算两个数的和
fn sum(a: i32, b: i32) -> i32 {
    // 返回两个数的和
    a + b
}

// 主函数
fn main() {
      // 定义两个整数
    let x = 5;
      let y = 10;

    // 调用sum函数并打印结果
    println!("The sum of {} and {} is {}", x, y, sum(x, y));

    // 循环打印1到10的数字
    for i in 1..=10 {
              println!("{}", i);
    }

    // 判断变量x的值，根据值打印不同的信息
    if x > y {
              println!("x is greater than y");
    } else if x < y {
              println!("y is greater than x");
    } else {
              println!("x and y are equal");
    }

    // 定义一个数组并初始化
    let arr = [1, 2, 3, 4, 5];

    // 使用for循环遍历数组并打印每个元素
    for &item in arr.iter() {
              println!("{}", item);
    }

    // 使用match语句匹配不同的模式
    let number = 3;
      match number {
                1 => println!("One"),
                2 => println!("Two"),
                3 => println!("Three"),
                _ => println!("Not one, two, or three"),
      }

    // 使用闭包来过滤数组中的偶数
    let evens: Vec<i32> = arr.iter().filter(|&x| x % 2 == 0).collect();
      println!("Even numbers: {:?}", evens);

    // 使用宏来简化代码
    macro_rules! print_array {
              ($arr:expr) => {
                            for item in $arr.iter() {
                                              println!("{}", item);
                            }
              };
      }

    // 使用上面定义的宏来打印数组
    print_array!(arr);
}
```
