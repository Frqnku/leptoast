use std::sync::atomic::{AtomicU32, Ordering};

static NEXT_TOAST_ID: AtomicU32 = AtomicU32::new(1);

pub fn generate_toast_id() -> u32 {
    NEXT_TOAST_ID.fetch_add(1, Ordering::Relaxed)
}
