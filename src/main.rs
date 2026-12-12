use gpui::*;
struct Luma {

}

impl Luma {
    pub fn new () -> Luma {
        Self {

        }
    }
}

impl Render for Luma {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
    }
}

fn main() {
    gpui_platform::application().run(|cx| {
        cx.open_window(

            WindowOptions {

                titlebar: Some(TitlebarOptions {
                    title: Some("Luma".into()),
                    ..Default::default()
                }),

                window_min_size: Some(
                    Size::new(px(512.0), px(512.0)),
                ),

                icon: None,

                app_id: Some("luma".to_string()),

                ..Default::default()
            },

            |window, cx| {

                cx.new(|_| Luma::new())
            }

        ).detach_and_log_err(cx);
    });
}