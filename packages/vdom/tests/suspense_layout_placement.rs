//! A suspense boundary below an element keeps its place across repeated suspensions.
//!
//! When the boundary's children start suspending, the fallback is created in their place and the
//! children move to the background. The fallback must take the children's render parent: when the
//! suspension resolves, the children are promoted with the fallback's render parent. Without it
//! they end up parentless, and the next suspension finds no place in the tree and appends its
//! fallback (and later the resolved children) to the root, behind everything else. A router
//! layout (`div { header, main { boundary }, footer }`) shows it as the second page that loads
//! data landing below the footer.
use dioxus_core::prelude::*;
use dioxus_renderer_oracle::RendererOracle;
use dioxus_vdom::{ScopeId, generation};

#[component]
fn Ready() -> Element {
    rsx! { section { "ready" } }
}

#[component]
fn Slow() -> Element {
    let _value = use_resource(|| async move {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        1
    })
    .suspend()?;
    rsx! { article { "loaded" } }
}

/// Switch between `Ready` and `Slow` several times; after every render (fallback and resolved),
/// the renderer must match the raw VirtualDom tree.
fn switch_repeatedly(app: fn() -> Element) {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap()
        .block_on(async {
            let mut dom = VirtualDom::new(app);
            let mut oracle = RendererOracle::new();
            oracle.rebuild(&mut dom);
            oracle.assert_matches_vdom(&dom);
            for _ in 0..4 {
                dom.mark_dirty(ScopeId::APP);
                oracle.render(&mut dom);
                oracle.assert_matches_vdom(&dom);
                tokio::time::timeout(std::time::Duration::from_millis(500), dom.wait_for_work())
                    .await
                    .ok();
                oracle.render(&mut dom);
                oracle.assert_matches_vdom(&dom);
            }
        });
}

#[test]
fn boundary_inside_an_element() {
    fn app() -> Element {
        rsx! {
            div {
                SuspenseBoundary {
                    fallback: |_| rsx! { div { "loading" } },
                    if generation() % 2 == 0 { Ready {} } else { Slow {} }
                }
            }
        }
    }
    switch_repeatedly(app);
}

#[test]
fn boundary_inside_a_layout() {
    #[component]
    fn Loading() -> Element {
        rsx! { div { "loading" } }
    }

    fn app() -> Element {
        rsx! {
            div {
                header { "head" }
                main {
                    div {
                        SuspenseBoundary {
                            fallback: |_| rsx! { Loading {} },
                            if generation() % 2 == 0 { Ready {} } else { Slow {} }
                        }
                    }
                }
                footer { "foot" }
            }
        }
    }
    switch_repeatedly(app);
}

#[test]
fn boundary_with_a_text_fallback() {
    fn app() -> Element {
        rsx! {
            div {
                SuspenseBoundary {
                    fallback: |_| rsx! { "loading" },
                    if generation() % 2 == 0 { section {} } else { Slow {} }
                }
                footer {}
            }
        }
    }
    switch_repeatedly(app);
}
