#[cxx::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cpp/app.h");
        fn run_app() -> i32;
    }
}
