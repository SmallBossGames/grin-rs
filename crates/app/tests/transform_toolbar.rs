//! End-to-end tests of the transform tool bar (JFX `TransformToolBar`).
mod common;

use gpui_kit::{AppContext, Entity, TestAppContext, size, test::TestWindowExt as _};
use grin_app::{dialogs::localize, state::CanvasState};
use grin_domain::{
    canvas::{CartesianSpace, ConcatenationAxis, ConcatenationFunction, Direction},
    models::{Color, LineType},
    transforms::Transformer,
};

fn setup(
    cx: &mut TestAppContext,
) -> (
    gpui_kit::WindowHandle<gpui_kit::base::Root>,
    Entity<grin_app::GrinView>,
    Entity<CanvasState>,
) {
    cx.update(gpui_kit::init);
    cx.update(grin_app::menus::init_menus);
    let (handle, view) = common::open_window(
        cx,
        size(gpui_kit::px(800.0), gpui_kit::px(600.0)),
        |window, cx| cx.new(|cx| grin_app::GrinView::new(window, cx)),
    );
    let state = cx.update_entity(&view, |v, _| v.canvas_state().clone());
    cx.update_entity(&state, |s, _| {
        s.model.cartesian_spaces.push(CartesianSpace::new(
            "space",
            vec![ConcatenationFunction::new(
                "function",
                vec![0.0, 1.0],
                vec![0.0, 1.0],
                Color::BLACK,
                4.0,
                LineType::Polynom,
                false,
            )],
            vec![],
            ConcatenationAxis::new("x", Direction::Bottom),
            ConcatenationAxis::new("y", Direction::Left),
        ));
    });
    (handle, view, state)
}

#[gpui_kit::test]
fn mirror_button_toggles_the_last_mirror(cx: &mut TestAppContext) {
    let (handle, view, state) = setup(cx);
    // The tool bar tab shows the transform buttons.
    cx.update_entity(&view, |v, _| v.toolbar_tab = 3);
    cx.update_entity(&state, |s, _| s.selected_functions = vec![(0, 0)]);

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("transform-mirror-x", cx);
    })
    .unwrap();
    cx.read_entity(&state, |s, _| {
        match s.model.cartesian_spaces[0].functions[0]
            .transformers()
            .last()
        {
            Some(Transformer::Mirror(mirror)) => {
                assert!(mirror.mirror_x);
                assert!(!mirror.mirror_y);
            }
            other => panic!("expected a mirror transformer, got {other:?}"),
        }
    });

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("transform-mirror-x", cx);
    })
    .unwrap();
    cx.read_entity(&state, |s, _| {
        match s.model.cartesian_spaces[0].functions[0]
            .transformers()
            .last()
        {
            Some(Transformer::Mirror(mirror)) => assert!(!mirror.mirror_x),
            other => panic!("expected a mirror transformer, got {other:?}"),
        }
    });
}

#[gpui_kit::test]
fn localize_fits_the_axes_to_the_drawn_pixels(cx: &mut TestAppContext) {
    let (handle, _view, state) = setup(cx);
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            localize::open_picker(state.clone(), window, cx)
        })
        .unwrap();
    // Without a selection the picker refuses, as the original does.
    let refused = cx
        .update_window(handle.into(), |_, _, cx| {
            localize::submit_picker(&form, &state, cx)
        })
        .unwrap();
    assert!(refused.is_err());

    // The pixels land in the submitting frame: the render pipeline owns
    // `pixels_to_draw` and would overwrite an earlier seed.
    cx.update_window(handle.into(), |_, _, cx| {
        form.update(cx, |f, _| f.selected = Some(0));
        state.update(cx, |s, _| {
            s.model.cartesian_spaces[0].functions[0].pixels_to_draw =
                Some((vec![0.0, 10.0], vec![5.0, 5.0]));
        });
        localize::submit_picker(&form, &state, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&state, |s, _| {
        let space = &s.model.cartesian_spaces[0];
        assert!(
            space.x_axis.scale_properties.min_value < space.x_axis.scale_properties.max_value,
            "the x scale spans the drawn pixels"
        );
        assert_eq!(
            space.y_axis.scale_properties.min_value, space.y_axis.scale_properties.max_value,
            "the constant y collapses to one unit"
        );
    });
}
