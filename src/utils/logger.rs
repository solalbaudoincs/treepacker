pub struct Logger;

impl Logger {
    pub fn init() {
        // Init logic if needed (e.g. setting up env logger or filters)
    }
}

/// Macro to get the current function name
#[macro_export]
macro_rules! current_function {
    () => {{
        fn f() {}
        fn type_name_of<T>(_: T) -> &'static str {
            std::any::type_name::<T>()
        }
        let name = type_name_of(f);
        // Find the end of the function name (remove "::f")
        match name.rfind("::") {
            Some(pos) => &name[..pos],
            None => name,
        }
    }};
}

#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {{
        // Use full path for macro usage
        let fn_name = $crate::current_function!();
        let file = file!();
        let line = line!();
        println!("[INFO] [{}:{}:{}] {}", file, line, fn_name, format!($($arg)*));
    }};
}

#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => {{
        use $crate::utils::logger::Logger;
        // Use full path for macro usage
        let fn_name = $crate::current_function!();
        let file = file!();
        let line = line!();
        println!("[DEBUG] [{}:{}:{}] {}", file, line, fn_name, format!($($arg)*));
    }};
}

#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {{
        use $crate::utils::logger::Logger;
        // Use full path for macro usage
        let fn_name = $crate::current_function!();
        let file = file!();
        let line = line!();
        eprintln!("[ERROR] [{}:{}:{}] {}", file, line, fn_name, format!($($arg)*));
    }};
}
