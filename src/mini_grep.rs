pub mod minigrep {

    use std::{env, error::Error, fs, process, str};

    struct Config {
        //查询条件
        query: String,
        //搜索文件
        file_path: String,
        //是否忽略大小写
        ignore_case: bool,
    }

    impl Config {
        fn _new(query: &str) -> Config {
            Config {
                query: query.to_string(),
                file_path: String::new(),
                ignore_case: true,
            }
        }
        fn build(args: &[String]) -> Result<Config, &'static str> {
            if args.len() < 3 {
                panic!("请输入相应参数")
            }
            Ok(Config {
                query: args[1].clone(),
                ignore_case: env::var("IGNORE_CASE").is_ok(),
                file_path: args[2].clone(),
            })
        }

        fn find(self, contents: &str) -> Vec<&str> {
            // let mut res = Vec::new();

            // for line in contents.lines() {
            //     //忽略大小写
            //     if self.ignore_case && line.to_lowercase().contains(&(self.query).to_lowercase()) {
            //         res.push(line);
            //     } else if line.to_lowercase().contains(&self.query) {
            //         res.push(line);
            //     }
            // }
            // res
            contents
                .lines()
                .filter(|val| {
                    if self.ignore_case {
                        val.to_lowercase().contains(&(self.query).to_lowercase())
                    } else {
                        val.contains(&self.query)
                    }
                })
                .collect()
        }

        fn process(self) -> Result<(), Box<dyn Error>> {
            let contents = fs::read_to_string(&self.file_path)?;
            // println!("contents:{}", contents);

            let res = self.find(&contents);
            println!("{:?}", res);
            return Ok(());
        }
    }

    pub fn _run() {
        let args: Vec<String> = env::args().collect();

        // let config = Config::new(&args);
        let config = Config::build(&args).unwrap_or_else(|err| {
            println!("Problem parsing arguments: {err}");
            process::exit(1);
        });

        if let Err(e) = config.process() {
            println!("error：{}", e);
            process::exit(1);
        };
        // let closure_slision = |x: &i32| -> &i32 { x };
        // let closure = |x: &'_ i32| -> &'_ i32 { x };

        let closure_slision = fun(|x: &i32| -> &i32 { x });
        assert_eq!(*closure_slision(&45), 45);
    }

    fn fun<T, F: Fn(&T) -> &T>(f: F) -> F {
        f
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn one_result() {
            let query = "duct";

            let contents = "\
Rust:
safe, fast, productive.
Pick three.";
            let cofig = Config::_new(query);
            assert_eq!(vec!["safe, fast, productive."], cofig.find(contents))
        }
    }
}
