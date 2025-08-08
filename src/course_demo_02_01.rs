pub mod demo_02_01 {
    use std::{
        fs::File,
        io::{self, Read},
    };

    pub fn _run() {
        let _rs = _read_file("hello.txt");
        let info = match _rs {
            Ok(s) => s,
            Err(_) => {
                println!("An unknown error occurred");
                String::from("")
            }
        };
        println!("{:?}", info);
    }

    fn _read_file(file_name: &str) -> Result<String, io::Error> {
        let _file = match File::open(file_name) {
            Ok(file) => file,
            Err(err) => return Err(err),
        };

        let mut file = File::open(file_name)?;
        let mut s = String::new();
        file.read_to_string(&mut s)?;
        Ok(s)
    }
    fn _first(arr: &[i32]) -> Option<&i32> {
        let v = arr.get(10)?;
        Some(v)
    }

    fn _last_char_of_first_line(s: &str) -> Option<char> {
        s.lines().next()?.chars().last()
    }
}
