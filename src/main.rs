use std::path::PathBuf;

use gpui::*;
use gpui_component::{button::*, *};

pub struct Example {
    show_first: bool,
}

impl Example {
    fn new() -> Self {
        Self { show_first: true }
    }
}

impl Render for Example {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let image_path = if self.show_first {
            PathBuf::from("/home/koushikk/Desktop/sigma.jpg")
        } else {
            PathBuf::from("/home/koushikk/Desktop/sigma2.jpg")
        };

        div()
            .v_flex()
            .gap_2()
            .size_full()
            .items_center()
            .justify_center()
            .child(
                img(image_path)
                    .w(px(900.))
                    .h(px(600.))
                    .object_fit(ObjectFit::Cover),
            )
            .child("Hello, World!")
            .child(
                Button::new("ok")
                    .primary()
                    .label("Let's Go!")
                    .on_click(cx.listener(|this, _, _, _| {
                        this.show_first = !this.show_first;
                    })),
            )
    }
}

fn main() {
    let app = Application::new();

    app.run(move |cx| {
        gpui_component::init(cx);

        cx.spawn(async move |cx| {
            cx.open_window(WindowOptions::default(), |window, cx| {
                let view = cx.new(|_| Example::new());
                cx.new(|cx| Root::new(view, window, cx))
            })?;

            Ok::<_, anyhow::Error>(())
        })
        .detach();
    });
}
