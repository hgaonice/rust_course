pub mod trait_type {
    use std::env;
    use std::ops::Add;

    #[derive(Debug)]
    struct Point<T: Add<T, Output = T>> {
        x: T,
        y: T,
    }
    impl<T: Add<T, Output = T>> Add for Point<T> {
        type Output = Point<T>;
        fn add(self, p: Point<T>) -> Point<T> {
            Point {
                x: self.x + p.x,
                y: self.y + p.y,
            }
        }
    }

    fn add<T: Add<T, Output = T>>(a: T, b: T) -> T {
        a + b
    }

    pub fn point_test() {
        let p1 = Point { x: 1u8, y: 2u8 };
        let p2 = Point { x: 3u8, y: 4u8 };
        println!("{:?}", add(p1, p2))
    }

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
            "point_test" => {
                point_test();
            }
            _ => {
                println!("请输入正确的方法名 -fn fn_name");
            }
        }
    }
}
