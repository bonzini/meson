use hello::{farewell, greet};

fn main() {
    assert_eq!(env!("MESON_TEST_VAR"), "value with spaces");
    println!("{}", greet());
    println!("{}", farewell());
    println!("{}", answer::answer());
    println!("{}", answer::large_answer());
    more::do_something();
}
