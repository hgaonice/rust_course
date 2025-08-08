pub mod demo_04_01 {

    #[derive(Debug)]
    struct Foo;

    impl Foo {
        fn mutate_add_share(&mut self) -> &Self {
            &*self
        }

        fn share(&self) {}
    }

    pub fn _run() {
        let mut foo = Foo;
        let _loan = foo.mutate_add_share();
        foo.share();
        // println!("{}", loan);
    }
}
