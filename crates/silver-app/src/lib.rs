//! Silver mobile and desktop UI built on Rune.
#![forbid(unsafe_code)]

use rune::{App, AppSpec, Color, Cx, El, TextStyle, col, text};

#[derive(Default)]
struct SkeletonState;

fn view(_: &SkeletonState, cx: &mut Cx<SkeletonState>) -> El {
    let [top, right, bottom, left] = cx.safe_area();
    col()
        .w_full()
        .h_full()
        .pt(top + 24.0)
        .pr(right + 20.0)
        .pb(bottom + 24.0)
        .pl(left + 20.0)
        .center()
        .fill(Color::BLACK)
        .child(
            text("SILVER")
                .font(TextStyle::new(24.0, 600.0).tracking(3.0))
                .color(Color::rgb(0.96, 0.965, 0.973)),
        )
}

pub fn start() {
    App::new(AppSpec::new("Silver", (390.0, 844.0), SkeletonState::default, view)).run();
}

rune::android_main!(start);
