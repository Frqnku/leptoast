use std::time::Duration;

use leptos::prelude::*;

use super::structs::Toast;
use crate::components::toaster::Toaster;

#[derive(Clone)]
pub struct ToastContext {
    pub toasts: RwSignal<Vec<Toast>>,
    pub add_toast: Action<Toast, ()>,
    pub remove_toast: Action<u32, ()>,
}

#[component]
pub fn ToastProvider(children: Children) -> impl IntoView {
    let toasts = RwSignal::new(vec![]);

    // ACTION: remove_toast(id)
    let remove_toast = Action::new(move |id: &u32| {
        let id = *id;
        async move {
            let toast = toasts
                .get()
                .iter()
                .find(|toast: &&Toast| toast.id == id)
                .cloned();

            if let Some(toast) = toast {
                set_timeout(
                    move || {
                        toast.visible.set(false);
                    },
                    Duration::from_millis(toast.fade_out_duration_in_ms as u64),
                );
            }
            toasts.update(|t| t.retain(|toast: &Toast| toast.id != id));
        }
    });

    // ACTION: add_toast(toast)
    let add_toast = Action::new(move |toast: &Toast| {
        let toast = toast.clone();

        async move {
            let duration = toast.duration_in_ms;
            let id = toast.id;

            toasts.update(|t| t.push(toast));

            set_timeout(
                move || {
                    remove_toast.dispatch(id);
                },
                Duration::from_millis(duration as u64),
            );
        }
    });

    provide_context(ToastContext {
        toasts,
        add_toast,
        remove_toast,
    });

    view! {
        <>
            {children()}
            <Toaster />
        </>
    }
}
