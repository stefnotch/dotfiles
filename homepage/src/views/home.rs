use crate::components::{Cat, Doorbell, Echo, ExpandBox, Wireguard, Files};
use dioxus::prelude::*;

const HOME_ICON: Asset = asset!("/assets/house.svg");

/// The Home page component that will be rendered when the current route is `[Route::Home]`
/// TODO: The house should change if we're not connected with wireguard (aka the backend is unreachable)
#[component]
pub fn Home() -> Element {
    rsx! {
        h1 {
            class: "title",
            img {
                src: HOME_ICON,
                alt: "Home Icon",
                style: "border: 0",
                width: 128,
            }
            span { "Best Homepage!" }
        }
        div {
            ExpandBox { title: "Doorbell 📸", persistence_key: "doorbell", Doorbell {} }

            ExpandBox { title: "VPN 🔒", persistence_key: "vpn", Vpn {} }

            ExpandBox { title: "Files 🗂️", persistence_key: "files", Files {} }

            ExpandBox { title: "Home Network 🔗", persistence_key: "home_network", HomeNetwork {} }

            Cat {}
        }
    }
}

#[component]
pub fn HomeNetwork() -> Element {
    rsx! {
        div { id: "links",
            a { href: "http://192.168.1.1", "📡 Basement Router" }
            a { href: "http://192.168.1.2", "📡 Upstairs Router" }
            a { href: "http://192.168.8.1", "📡 Radio Router" }
        }
    }
}

#[component]
pub fn Vpn() -> Element {
    rsx! {
        div { Wireguard {} }
    }
}
