use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut clicks = use_signal(|| 0);

    rsx! {
        div {
            style: "cursor: pointer; font-size: 32px",
            onclick: move |_| clicks += 1,
            "You clicked {clicks} times"
        }
    }
}
