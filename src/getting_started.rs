pub mod base_start {
    use std::env;
    // impl SomeTrait for Srct {}
    // struct Truip(u8, u8, u8);

    #[derive(Debug)]
    #[warn(dead_code)]
    struct Rectangle {
        w: u32,
        h: u32,
    }
    impl Rectangle {
        fn new(x: u32, y: u32) -> Rectangle {
            Rectangle { w: x, h: y }
        }

        fn area(&self) -> u32 {
            self.h * self.w
        }
    }

    /* #[derive(Debug)]
    struct User<'a> {
        name: &'a str,
        email: &'a str,
        age: u8,
    } */

    pub fn penguin_data_pares() {
        let penguin_data = "\
   common name,length (cm)
   Little penguin,33
   Yellow-eyed penguin,65
   Fiordland penguin,60
   Invalid,data
   ";

        let recordes = penguin_data.lines();
        for (i, record) in recordes.enumerate() {
            if i == 0 || record.trim().len() == 0 {
                continue;
            }

            let fields: Vec<_> = record.split(",").map(|data| data.trim()).collect();
            if cfg!(debug_assertions) {
                eprintln!("debug:{:?}->{:?}", record, fields)
            }
            let name = fields[0];
            if let Ok(lenght) = fields[1].parse::<f32>() {
                println!("{},{}cm", name, lenght)
            }
        }
    }
    pub fn base_type() {
        let a: u8 = 20;
        let b = a.wrapping_mul(20);
        println!("{}", b);
        let a: u8 = 255;
        //输出二进制 不足8位补0
        println!("{:08b}", a);

        println!("====================");

        for i in 1..=2 {
            println!("{:08b}", i)
        }

        let x = '中';
        println!("中占用的字符数:{}", size_of_val(&x));

        assert_eq!((), rtn_unit_type());

        println!("====================");

        let r = Rectangle { w: 123, h: 24 };
        println!("{:?}", r);
        dbg!(&r);
        println!("area:{}", Rectangle::new(10, 20).area())
    }

    fn rtn_unit_type() {
        let x = 1;
        let _y = if x % 2 == 1 { "old" } else { "even" };

        let _s: &str = "312312312";
        let mut s: String = String::from("value");
        s.push('h');
        s.push_str("ch");
        println!("{}", s);
        let q: &str = "12313";
        let w: &str = q;
        println!("w:{},q:{}", w, q)
    }

    /*  fn te() {
        /* let mut x = 5;
        let y = &mux x; */

        /*   let mut x = 5;
        let y = &mut x; // 可变引用
        *y += 1; // 修改数据
        println!("x = {}, y = {}", x, y); */
    } */

    pub fn test01() {
        let mut s = String::from("hello");

        let r1 = &s;
        let r2 = &s;
        println!("{} and {}", r1, r2);
        // 新编译器中，r1,r2作用域在这里结束

        let r3 = &mut s;
        println!("{}", r3);
    } // 老编译器中，r1、r2、r3作用域在这里结束
    // 新编译器中，r3作用域在这里结束

    pub fn _run() {
        let args: Vec<String> = env::args().collect();
        println!("args:{:?}", args);

        let fn_name: &str;
        if args.len() > 2 && args[1] == "-fn" {
            fn_name = &args[2];
        } else {
            fn_name = "";
        }

        match fn_name {
            "penguin_data_pares" => {
                penguin_data_pares();
            }
            "base_type" => {
                base_type();
            }
            "test01" => {
                test01();
            }
            /* "point_test" => {
                trait_type::point_test();
            } */
            _ => {
                println!("请输入正确的方法名 -fn fn_name");
            }
        }
    }
}
