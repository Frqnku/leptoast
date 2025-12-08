use leptos::prelude::*;

use crate::core::{structs::ToastType, toaster::ToastContext};

#[component]
pub fn Toaster() -> impl IntoView {
    let ctx = expect_context::<ToastContext>();

    view! {
        <div class="fixed top-4 right-4 flex flex-col gap-2 z-50 pointer-events-none">
            <For
                each=move || ctx.toasts.get()
                key=|toast| toast.id
                children=move |toast| {
                    let visible_class = move || {
                        if toast.visible.get() {
                            "opacity-100 translate-y-0"
                        } else {
                            "opacity-0 -translate-y-2"
                        }
                    };

                    match toast.toast_type {
                        ToastType::Success => view! {
                            <div class=format!("bg-green-500 text-white px-4 py-2 rounded shadow transform transition-all duration-300 ease-in-out pointer-events-auto {} {}", toast.class_name, visible_class()) style=toast.inline_css.to_string()>
                                {toast.message.clone()}
                            </div>
                        },
                        ToastType::Error => view! {
                            <div class=format!("bg-red-500 text-white px-4 py-2 rounded shadow transform transition-all duration-300 ease-in-out pointer-events-auto {} {}", toast.class_name, visible_class()) style=toast.inline_css.to_string()>
                                {toast.message.clone()}
                            </div>
                        },
                        ToastType::Loading => view! {
                            <div class=format!("bg-blue-500 text-white px-4 py-2 rounded shadow transform transition-all duration-300 ease-in-out pointer-events-auto {} {}", toast.class_name, visible_class()) style=toast.inline_css.to_string()>
                                {toast.message.clone()}
                            </div>
                        },
                    }
                }
            />
        </div>
    }
}
