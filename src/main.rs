use rust_course::course_demo_02_01::demo_02_01;
use rust_course::course_demo_04_01::demo_04_01;
use rust_course::getting_started::base_start;
use rust_course::mini_grep::minigrep;
use rust_course::trait_type::trait_type;

fn main() {
    let model: &str = "minigrep";
    if model == "base_start" {
        base_start::_run();
    } else if model == "trait_type" {
        trait_type::_run();
    } else if model == "demo_02_01" {
        demo_02_01::_run();
    } else if model == "minigrep" {
        minigrep::_run();
    } else if model == "demo_04_01" {
        demo_04_01::_run();
    }
}
