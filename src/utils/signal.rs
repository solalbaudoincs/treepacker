use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

static CANCELLED: AtomicBool = AtomicBool::new(false);
static INSTALLED: OnceLock<()> = OnceLock::new();

/// Install a Ctrl-C handler that stops the process immediately.
///
/// This is intentionally "hard stop": it will interrupt long-running solvers
/// (including rayon workers / egobox) without waiting for clean shutdown.
pub fn install_ctrlc_handler() {
    INSTALLED.get_or_init(|| {
        if let Err(err) = ctrlc::set_handler(|| {
            CANCELLED.store(true, Ordering::SeqCst);
            eprintln!("Ctrl-C received: stopping now...");
            std::process::exit(130);
        }) {
            eprintln!("Failed to install Ctrl-C handler: {err}");
        }
    });
}

pub fn is_cancelled() -> bool {
    CANCELLED.load(Ordering::Relaxed)
}
