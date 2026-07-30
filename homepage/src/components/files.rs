use dioxus::prelude::*;

#[component]
pub fn Files() -> Element {
    rsx! {
        "Add this in your file manager"
        dl { class: "select-list",
            dt { "Server" }
            dd { "smb://stefnotch-home.duckdns.org" }
            dt { "Server (on Windows)" }
            dd { "\\\\stefnotch-home.duckdns.org" }
            dt { "Username" }
            dd { "homeserver" }
        }
    }
}
